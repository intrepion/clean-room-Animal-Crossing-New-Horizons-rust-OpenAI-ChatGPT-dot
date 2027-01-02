//! Original weekly Tideglass Trail, a gentle walk around four island shores.
use super::{
    TILE, World,
    calendar::{CivilTime, day_ordinal},
};
/// Coordinates are on the fixed sand ring for every island seed. No collision is added.
pub const OPEN_MINUTE: u32 = 300;
pub const CLOSE_MINUTE: u32 = 1320;
pub const STATIONS: [(i32, i32); 4] = [(15, 2), (29, 15), (16, 29), (2, 16)];
pub const STATION_NAMES: [&str; 4] = [
    "North tidepool",
    "East sunrise shore",
    "South driftbank",
    "West shell cove",
];
pub fn station_name(code: u32) -> Option<&'static str> {
    STATION_NAMES.get(code.checked_sub(1)? as usize).copied()
}
pub fn is_trail_day(day: u32) -> bool {
    day != 0 && CivilTime::valid_day_key(day) && (day_ordinal(day) + 1) % 7 == 6
}
impl World {
    /// The event uses local Saturday, 05:00-22:00, on the adopted island day.
    pub fn trail_open_day(&self, time: CivilTime) -> Option<u32> {
        let day = self.daily_key;
        (is_trail_day(day)
            && time.gameplay_day() == day
            && (OPEN_MINUTE..CLOSE_MINUTE).contains(&time.minute_of_day()))
        .then_some(day)
    }
    /// Standing on a station, not merely pointing at it, counts as being there.
    pub fn trail_station(&self) -> u32 {
        if self.room().is_some() {
            return 0;
        }
        let tile = (self.x.div_euclid(TILE), self.z.div_euclid(TILE));
        STATIONS
            .iter()
            .position(|&p| p == tile)
            .map_or(0, |i| i as u32 + 1)
    }
}
/// Original seasonal tideglass colors, independent of the wallpaper palette.
pub const KEEPSAKE_COLORS: [u32; 4] = [0xA4D6E5, 0xE7A2A0, 0xEBC465, 0xA67BBA];
pub(super) const RECORD_BYTES: usize = 10;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ledger {
    day: u32,
    visits: u8,
    badges: u8,
    completed: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrailReview {
    pub open_day: u32,
    pub station: u32,
    pub visits: u32,
    pub badges: u32,
    pub completed: u32,
}
fn season_bit(day: u32) -> u8 {
    let month = day / 100 % 100;
    1 << (match month {
        3..=5 => 1,
        6..=8 => 2,
        9..=11 => 3,
        _ => 0,
    })
}
impl World {
    pub fn trail_badges(&self) -> u32 {
        u32::from(self.trail.badges)
    }
    pub fn trail_review(&self, time: CivilTime) -> TrailReview {
        let open_day = self.trail_open_day(time).unwrap_or(0);
        TrailReview {
            open_day,
            station: self.trail_station(),
            visits: if open_day != 0 && open_day == self.trail.day {
                u32::from(self.trail.visits)
            } else {
                0
            },
            badges: self.trail_badges(),
            completed: self.trail.completed,
        }
    }
    /// 0 closed, 1 stamped, 2 completed, 3 already stamped, 4 stale/wrong station.
    /// Each Saturday is independent. Four seasonal keepsakes, no coins or items.
    pub fn stamp_trail(&mut self, time: CivilTime, day: u32, station: u32) -> u32 {
        let review = self.trail_review(time);
        if review.open_day == 0 {
            return 0;
        }
        if day != review.open_day || station == 0 || station != review.station {
            return 4;
        }
        let bit = 1u8 << (station - 1);
        if self.trail.day != day {
            self.trail.day = day;
            self.trail.visits = 0;
        }
        if self.trail.visits & bit != 0 {
            return 3;
        }
        self.trail.visits |= bit;
        if self.trail.visits == 15 {
            self.trail.badges |= season_bit(day);
            self.trail.completed += 1;
            2
        } else {
            1
        }
    }
    pub(super) fn encode_trail(&self) -> [u8; RECORD_BYTES] {
        let mut bytes = [0u8; RECORD_BYTES];
        bytes[..4].copy_from_slice(&self.trail.day.to_le_bytes());
        bytes[4] = self.trail.visits;
        bytes[5] = self.trail.badges;
        bytes[6..].copy_from_slice(&self.trail.completed.to_le_bytes());
        bytes
    }
    pub(super) fn decode_trail(&mut self, bytes: [u8; RECORD_BYTES]) -> bool {
        let record = Ledger {
            day: u32::from_le_bytes(bytes[..4].try_into().unwrap()),
            visits: bytes[4],
            badges: bytes[5],
            completed: u32::from_le_bytes(bytes[6..].try_into().unwrap()),
        };
        if record.day == 0 {
            return record == Ledger::default();
        }
        if !is_trail_day(record.day)
            || record.day > self.daily_key
            || !(1..=15).contains(&record.visits)
            || record.badges > 15
        {
            return false;
        }
        let complete = record.visits == 15;
        let possible = (day_ordinal(record.day) + 2) / 7 - u32::from(!complete);
        if record.completed > possible
            || record.badges.count_ones() > record.completed
            || (record.completed == 0) != (record.badges == 0)
        {
            return false;
        }
        if complete && (record.completed == 0 || record.badges & season_bit(record.day) == 0) {
            return false;
        }
        self.trail = record;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ground;
    #[test]
    fn trail_is_reviewed_atomic_weekly_and_unlocks_seasonal_keepsakes() {
        let mut w = World::new(42);
        let time = |month, day| CivilTime::new(2027, month, day, 12, 0).unwrap();
        let first = time(1, 2);
        assert_eq!(w.stamp_trail(first, 20270102, 1), 0);
        w.refresh_day(first);
        let before = w.save_hex();
        assert_eq!(w.stamp_trail(first, 20270101, 1), 4);
        assert_eq!(w.stamp_trail(first, 20270102, 0), 4);
        assert_eq!(w.stamp_trail(first, 20270102, 1), 4);
        assert_eq!(w.save_hex(), before);
        let coins = w.balance();
        let pockets = w.pockets;
        for (month, day, expected_badges, completed) in [
            (1, 2, 1, 1),
            (4, 3, 3, 2),
            (7, 3, 7, 3),
            (10, 2, 15, 4),
            (10, 9, 15, 5),
        ] {
            let t = time(month, day);
            w.refresh_day(t);
            let key = t.date_key();
            assert_eq!(w.trail_review(t).visits, 0);
            for (i, (x, z)) in STATIONS.into_iter().enumerate() {
                w.x = x * TILE + 500;
                w.z = z * TILE + 500;
                let station = i as u32 + 1;
                assert_eq!(w.stamp_trail(t, key, station), if i == 3 { 2 } else { 1 });
                assert_eq!(w.stamp_trail(t, key, station), 3);
                assert_eq!(w.trail_review(t).visits, (1 << (i + 1)) - 1);
                assert_eq!(World::load(&w.save()).unwrap(), w);
            }
            let review = w.trail_review(t);
            assert_eq!(review.badges, expected_badges);
            assert_eq!(review.completed, completed);
        }
        assert_eq!(w.balance(), coins);
        assert_eq!(w.pockets, pockets);
        let sunday = time(10, 10);
        w.refresh_day(sunday);
        assert_eq!(w.stamp_trail(sunday, 20271009, 4), 0);
        assert!(!w.refresh_day(first));
        assert_eq!(w.stamp_trail(first, 20270102, 4), 0);
        assert_eq!(w.trail_review(first).badges, 15);
        // A partial walk expires with the week, but completed keepsakes stay.
        let next = time(10, 16);
        w.refresh_day(next);
        let (x, z) = STATIONS[3];
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        assert_eq!(w.stamp_trail(next, 20271016, 4), 1);
        assert_eq!(World::load(&w.save()).unwrap(), w);
        let next = time(10, 23);
        w.refresh_day(next);
        assert_eq!(w.trail_review(next).visits, 0);
        assert_eq!(w.trail_review(next).completed, 5);
    }
    #[test]
    fn trail_snapshot_rejects_malformed_ledger_and_impossible_badges() {
        let mut w = World::new(42);
        w.refresh_day(CivilTime::new(2027, 10, 2, 12, 0).unwrap());
        let pack = |day: u32, visits: u8, badges: u8, completed: u32| {
            let mut a = [0u8; 10];
            a[..4].copy_from_slice(&day.to_le_bytes());
            a[4] = visits;
            a[5] = badges;
            a[6..].copy_from_slice(&completed.to_le_bytes());
            a
        };
        assert!(w.decode_trail(pack(0, 0, 0, 0)));
        for invalid in [
            pack(0, 1, 0, 0),
            pack(20271003, 1, 0, 0),
            pack(20271009, 1, 0, 0),
            pack(20271002, 0, 0, 0),
            pack(20271002, 16, 0, 0),
            pack(20271002, 1, 16, 1),
            pack(20271002, 1, 1, u32::MAX),
            pack(20271002, 1, 3, 1),
            pack(20271002, 1, 0, 1),
            pack(20271002, 15, 0, 0),
            pack(20271002, 15, 1, 1),
        ] {
            assert!(!w.decode_trail(invalid));
        }
        assert!(w.decode_trail(pack(20271002, 1, 0, 0)));
        assert!(w.decode_trail(pack(20271002, 15, 8, 1)));
    }
    #[test]
    fn trail_is_saturday_only_on_adopted_day_and_stations_are_seed_independent() {
        assert!(!is_trail_day(0));
        assert!(!is_trail_day(20270230));
        assert!(is_trail_day(20270102));
        assert!(!is_trail_day(20270103));
        let mut w = World::new(42);
        let t = |d, h, m| CivilTime::new(2027, 1, d, h, m).unwrap();
        assert_eq!(w.trail_open_day(t(2, 5, 0)), None);
        w.refresh_day(t(2, 4, 59));
        assert_eq!(w.trail_open_day(t(2, 4, 59)), None);
        w.refresh_day(t(2, 5, 0));
        assert_eq!(w.trail_open_day(t(2, 5, 0)), Some(20270102));
        assert_eq!(w.trail_open_day(t(2, 21, 59)), Some(20270102));
        assert_eq!(w.trail_open_day(t(2, 22, 0)), None);
        assert_eq!(w.trail_open_day(t(3, 4, 59)), None);
        assert_eq!(w.trail_open_day(t(1, 12, 0)), None);
        w.refresh_day(t(3, 5, 0));
        assert_eq!(w.trail_open_day(t(2, 12, 0)), None);
        for seed in [0, 42, u32::MAX] {
            let mut w = World::new(seed);
            assert_eq!(w.trail_station(), 0);
            for (i, (x, z)) in STATIONS.into_iter().enumerate() {
                assert_eq!(w.cell(x, z).ground, Ground::Sand);
                w.x = x * TILE + 500;
                w.z = z * TILE + 500;
                assert!(w.passable(w.x, w.z));
                assert_eq!(w.trail_station(), i as u32 + 1);
                assert!(station_name(i as u32 + 1).unwrap().len() > 5);
            }
        }
        assert_eq!(station_name(0), None);
        assert_eq!(station_name(5), None);
        let w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw37-expanded-cottage.hex").trim(),
        )
        .unwrap();
        assert!(w.room().is_some());
        assert_eq!(w.trail_station(), 0);
    }
}
