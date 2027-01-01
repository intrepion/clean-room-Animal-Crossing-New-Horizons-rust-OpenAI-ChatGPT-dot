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
impl World {
    pub fn weather(&self, time: CivilTime) -> Weather {
        forecast(self.seed, time)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
