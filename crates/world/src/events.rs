//! Read-only original island event planner. The actual events retain authority over participation.
use super::{World, calendar::CivilTime, catch_day, trail};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventWindow {
    pub date: u32,
    pub opens: u32,
    pub closes: u32,
    pub open_now: bool,
    pub unlocked: bool,
}
fn next_window(
    time: CivilTime,
    adopted: u32,
    closes: u32,
    is_event: fn(u32) -> bool,
) -> Option<u32> {
    let key = time.date_key().max(adopted);
    let mut day = CivilTime::new(key / 10000, key / 100 % 100, key % 100, 0, 0)?;
    // Third Sundays can be five weeks apart. Include today plus all 35 following dates.
    for _ in 0..36 {
        let date = day.date_key();
        if is_event(date) && (date != time.date_key() || time.minute_of_day() < closes) {
            return Some(date);
        }
        day = day.next_civil_date()?;
    }
    None
}
impl World {
    /// Stable order: Tideglass Trail, then Northlight Catch Day. No mutation, allocation, or backfill.
    pub fn island_event_calendar(&self, time: CivilTime) -> [Option<EventWindow>; 2] {
        let trail = next_window(
            time,
            self.daily_key,
            trail::CLOSE_MINUTE,
            trail::is_trail_day,
        )
        .map(|date| EventWindow {
            date,
            opens: trail::OPEN_MINUTE,
            closes: trail::CLOSE_MINUTE,
            open_now: self.trail_open_day(time) == Some(date),
            unlocked: true,
        });
        let catch = next_window(
            time,
            self.daily_key,
            catch_day::CLOSE_MINUTE,
            catch_day::is_catch_day,
        )
        .map(|date| EventWindow {
            date,
            opens: catch_day::OPEN_MINUTE,
            closes: catch_day::CLOSE_MINUTE,
            open_now: self.catch_day_open(time) == date,
            unlocked: self.north_pier(),
        });
        [trail, catch]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn t(y: u32, m: u32, d: u32, h: u32, min: u32) -> CivilTime {
        CivilTime::new(y, m, d, h, min).unwrap()
    }
    #[test]
    fn scheduled_windows_match_the_real_rules_and_do_not_mutate_world() {
        let mut w = World::new(42);
        let before = w.save();
        let rows = w.island_event_calendar(t(2027, 1, 2, 4, 59));
        assert_eq!(
            rows,
            [
                Some(EventWindow {
                    date: 20270102,
                    opens: 300,
                    closes: 1320,
                    open_now: false,
                    unlocked: true
                }),
                Some(EventWindow {
                    date: 20270117,
                    opens: 480,
                    closes: 1020,
                    open_now: false,
                    unlocked: false
                })
            ]
        );
        assert_eq!(w.save(), before);
        let now = t(2027, 1, 2, 5, 0);
        w.refresh_day(now);
        assert!(w.island_event_calendar(now)[0].unwrap().open_now);
        assert_eq!(
            w.island_event_calendar(t(2027, 1, 2, 22, 0))[0]
                .unwrap()
                .date,
            20270109
        );
        assert_eq!(
            w.island_event_calendar(t(2027, 1, 17, 16, 59))[1]
                .unwrap()
                .date,
            20270117
        );
        assert_eq!(
            w.island_event_calendar(t(2027, 1, 17, 17, 0))[1]
                .unwrap()
                .date,
            20270221
        );
        let mut pier =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let time = t(2027, 1, 17, 12, 0);
        pier.refresh_day(time);
        let before = pier.save();
        let row = pier.island_event_calendar(time)[1].unwrap();
        assert!(row.unlocked);
        assert!(row.open_now);
        assert_eq!(pier.save(), before);
        assert!(
            !pier.island_event_calendar(t(2027, 1, 17, 7, 59))[1]
                .unwrap()
                .open_now
        );
    }
    #[test]
    fn calendar_handles_leap_year_rollover_clock_rollback_and_end_of_time() {
        let mut w = World::new(42);
        let after = t(2028, 2, 29, 5, 0);
        w.refresh_day(after);
        let rolled = w.island_event_calendar(t(2027, 1, 1, 12, 0));
        assert_eq!(rolled.map(|row| row.unwrap().date), [20280304, 20280319]);
        assert!(rolled.iter().all(|row| !row.unwrap().open_now));
        assert_eq!(
            w.island_event_calendar(t(2028, 12, 31, 23, 59))
                .map(|r| r.unwrap().date),
            [20290106, 20290121]
        );
        assert_eq!(
            w.island_event_calendar(t(9999, 12, 31, 23, 59)),
            [None, None]
        );
        // Defensive bounds for the private search helper, even if an event predicate never matches.
        assert_eq!(next_window(t(2027, 1, 1, 0, 0), 0, 2, |_| false), None);
        assert_eq!(
            next_window(t(2027, 1, 1, 0, 0), 20270231, 2, |_| false),
            None
        );
    }
    #[test]
    fn sampled_gregorian_leap_and_century_years_stay_in_sync_at_every_window_boundary() {
        let mut w = World::new(42);
        for y in [2000, 2027, 2028, 2099, 2100, 2400] {
            for m in 1..=12 {
                for d in 1..=31 {
                    for (h, min) in [
                        (0, 0),
                        (4, 59),
                        (5, 0),
                        (7, 59),
                        (8, 0),
                        (16, 59),
                        (17, 0),
                        (21, 59),
                        (22, 0),
                    ] {
                        let Some(time) = CivilTime::new(y, m, d, h, min) else {
                            continue;
                        };
                        w.refresh_day(time);
                        let rows = w.island_event_calendar(time);
                        let trail = rows[0].unwrap();
                        let catch = rows[1].unwrap();
                        assert!(trail::is_trail_day(trail.date));
                        assert!(catch_day::is_catch_day(catch.date));
                        assert!(trail.date >= time.date_key());
                        assert!(catch.date >= time.date_key());
                        assert_eq!(trail.open_now, w.trail_open_day(time).is_some());
                        assert!(!catch.open_now);
                        assert!(!catch.unlocked);
                    }
                }
            }
        }
    }
}
