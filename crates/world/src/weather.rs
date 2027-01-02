//! Original, reproducible island weather; not a real-world weather service.
use super::{
    World,
    calendar::{CivilTime, Season},
    mix,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Weather {
    Clear = 0,
    Cloudy = 1,
    Rain = 2,
    Snow = 3,
}
pub fn forecast(seed: u32, time: CivilTime) -> Weather {
    let interval = time.minute_of_day() / 180;
    let roll =
        mix(seed ^ time.date_key().wrapping_mul(0x9e3779b9) ^ interval.wrapping_mul(0x85ebca6b))
            % 100;
    match roll {
        0..=54 => Weather::Clear,
        55..=79 => Weather::Cloudy,
        _ if time.season() == Season::Winter => Weather::Snow,
        _ => Weather::Rain,
    }
}
/// Forecast for two upcoming intervals; never advances the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForecastSlot {
    pub day: u32,
    pub minute: u32,
    pub weather: Weather,
}
pub fn outlook(seed: u32, time: CivilTime) -> [Option<ForecastSlot>; 2] {
    let mut next = time.next_weather_interval();
    std::array::from_fn(|_| {
        let t = next?;
        next = t.next_weather_interval();
        Some(ForecastSlot {
            day: t.date_key(),
            minute: t.minute_of_day(),
            weather: forecast(seed, t),
        })
    })
}
impl World {
    pub fn weather_outlook(&self, time: CivilTime) -> [Option<ForecastSlot>; 2] {
        outlook(self.seed, time)
    }
    pub fn weather(&self, time: CivilTime) -> Weather {
        forecast(self.seed, time)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outlook_matches_actual_future_conditions_without_mutating_the_island() {
        let w = World::new(42);
        let before = w.save();
        for (year, month, day) in [
            (2027, 7, 2),
            (2027, 11, 30),
            (2027, 2, 28),
            (2028, 2, 28),
            (2027, 12, 31),
        ] {
            for hour in 0..24 {
                let t = CivilTime::new(year, month, day, hour, 59).unwrap();
                let mut future = t;
                for slot in w.weather_outlook(t) {
                    future = future.next_weather_interval().unwrap();
                    assert_eq!(
                        slot,
                        Some(ForecastSlot {
                            day: future.date_key(),
                            minute: future.minute_of_day(),
                            weather: w.weather(future)
                        })
                    );
                }
            }
        }
        let t = CivilTime::new(9999, 12, 31, 20, 59).unwrap();
        assert!(w.weather_outlook(t)[0].is_some());
        assert_eq!(w.weather_outlook(t)[1], None);
        let t = CivilTime::new(9999, 12, 31, 23, 59).unwrap();
        assert_eq!(w.weather_outlook(t), [None, None]);
        assert_eq!(w.save(), before);
    }
    #[test]
    fn deterministic_and_all_conditions() {
        let mut found = [false; 4];
        for month in [1, 7] {
            for day in 1..=28 {
                for hour in (0..24).step_by(3) {
                    let a = CivilTime::new(2027, month, day, hour, 0).unwrap();
                    let b = CivilTime::new(2027, month, day, hour + 2, 59).unwrap();
                    let w = World::new(42);
                    let x = w.weather(a);
                    assert_eq!(x, w.weather(b));
                    found[x as usize] = true;
                    if month == 1 {
                        assert_ne!(x, Weather::Rain);
                    } else {
                        assert_ne!(x, Weather::Snow);
                    }
                }
            }
        }
        assert!(found.into_iter().all(|v| v));
    }
}
