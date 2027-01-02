//! Native read-only outlook panel, computed by the same Rust simulation.
use driftwillow_world::{World, calendar::CivilTime, events::EventWindow, weather::ForecastSlot};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherPanel {
    current: u32,
    slots: [Option<ForecastSlot>; 2],
    events: [Option<EventWindow>; 2],
}
const NAMES: [&str; 4] = ["CLEAR", "CLOUDY", "RAIN", "SNOW"];
impl WeatherPanel {
    pub fn new(w: &World, t: CivilTime) -> Self {
        Self {
            current: w.weather(t) as u32,
            slots: w.weather_outlook(t),
            events: w.island_event_calendar(t),
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "ISLAND OUTLOOK - F6 OR ESC CLOSE".into(),
            format!("CURRENT {}", NAMES[self.current as usize]),
            "UPCOMING THREE-HOUR PERIODS".into(),
        ];
        for slot in self.slots {
            lines.push(slot.map_or_else(
                || "NO FURTHER DATE".into(),
                |s| {
                    format!(
                        "{:04}-{:02}-{:02} {:02}:00  {}",
                        s.day / 10000,
                        s.day / 100 % 100,
                        s.day % 100,
                        s.minute / 60,
                        NAMES[s.weather as usize]
                    )
                },
            ));
        }
        lines.push("UPCOMING ISLAND EVENTS".into());
        for (name, event) in ["TIDEGLASS TRAIL", "NORTHLIGHT CATCH DAY"]
            .into_iter()
            .zip(self.events)
        {
            lines.push(name.into());
            lines.push(event.map_or_else(
                || "NO FURTHER DATE".into(),
                |e| {
                    format!(
                        "{:04}-{:02}-{:02} {:02}:00-{:02}:00",
                        e.date / 10000,
                        e.date / 100 % 100,
                        e.date % 100,
                        e.opens / 60,
                        e.closes / 60
                    )
                },
            ));
            if let Some(e) = event {
                if e.open_now {
                    lines.push("OPEN NOW".into());
                } else if !e.unlocked {
                    lines.push("BUILD NORTHLIGHT PIER FIRST".into());
                }
            }
        }
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outlook_calendar_shows_real_event_windows_and_locked_pier() {
        let mut w = World::new(42);
        let now = CivilTime::new(2027, 1, 2, 5, 0).unwrap();
        w.refresh_day(now);
        let before = w.save();
        let lines = WeatherPanel::new(&w, now).lines();
        assert!(lines.contains(&"2027-01-02 05:00-22:00".into()));
        assert!(lines.contains(&"OPEN NOW".into()));
        assert!(lines.contains(&"2027-01-17 08:00-17:00".into()));
        assert!(lines.contains(&"BUILD NORTHLIGHT PIER FIRST".into()));
        assert_eq!(w.save(), before);
        let w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let event = WeatherPanel::new(&w, CivilTime::new(2027, 1, 17, 12, 0).unwrap()).lines();
        assert!(event.contains(&"OPEN NOW".into()));
        assert!(!event.contains(&"BUILD NORTHLIGHT PIER FIRST".into()));
        assert_eq!(
            WeatherPanel::new(&w, CivilTime::new(9999, 12, 31, 23, 59).unwrap())
                .lines()
                .iter()
                .filter(|s| s.as_str() == "NO FURTHER DATE")
                .count(),
            4
        );
    }
    #[test]
    fn panel_uses_exact_future_weather_and_truncates() {
        let w = World::new(42);
        let before = w.save_hex();
        let t = CivilTime::new(2027, 11, 30, 23, 59).unwrap();
        let p = WeatherPanel::new(&w, t);
        let lines = p.lines();
        let future = t.next_weather_interval().unwrap();
        assert_eq!(
            lines[3],
            format!("2027-12-01 00:00  {}", NAMES[w.weather(future) as usize])
        );
        assert!(lines[4].starts_with("2027-12-01 03:00"));
        let last = CivilTime::new(9999, 12, 31, 23, 59).unwrap();
        assert_eq!(
            WeatherPanel::new(&w, last).lines()[3..5],
            ["NO FURTHER DATE", "NO FURTHER DATE"]
        );
        assert_eq!(w.save_hex(), before);
    }
}
