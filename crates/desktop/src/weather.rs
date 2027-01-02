//! Native read-only outlook panel, computed by the same Rust simulation.
use driftwillow_world::{World, calendar::CivilTime, weather::ForecastSlot};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherPanel {
    current: u32,
    slots: [Option<ForecastSlot>; 2],
}
const NAMES: [&str; 4] = ["CLEAR", "CLOUDY", "RAIN", "SNOW"];
impl WeatherPanel {
    pub fn new(w: &World, t: CivilTime) -> Self {
        Self {
            current: w.weather(t) as u32,
            slots: w.weather_outlook(t),
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "ISLAND WEATHER - F6 OR ESC CLOSE".into(),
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
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
            WeatherPanel::new(&w, last).lines()[3..],
            ["NO FURTHER DATE", "NO FURTHER DATE"]
        );
        assert_eq!(w.save_hex(), before);
    }
}
