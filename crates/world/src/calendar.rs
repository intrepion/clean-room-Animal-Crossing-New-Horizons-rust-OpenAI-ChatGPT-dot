//! Local civil time supplied by the platform, never queried by deterministic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Phase {
    Night = 0,
    Dawn = 1,
    Day = 2,
    Dusk = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Season {
    Winter = 0,
    Spring = 1,
    Summer = 2,
    Autumn = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilTime {
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
}
impl CivilTime {
    pub fn new(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || hour >= 24 || minute >= 60 {
            return None;
        }
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if !(1..=days).contains(&day) {
            return None;
        }
        Some(Self {
            year,
            month,
            day,
            hour,
            minute,
        })
    }
    pub fn default_epoch() -> Self {
        Self {
            year: 2000,
            month: 1,
            day: 1,
            hour: 12,
            minute: 0,
        }
    }
    pub fn date_key(self) -> u32 {
        self.year * 10000 + self.month * 100 + self.day
    }
    pub fn minute_of_day(self) -> u32 {
        self.hour * 60 + self.minute
    }
    pub fn phase(self) -> Phase {
        match self.hour {
            5..=7 => Phase::Dawn,
            8..=17 => Phase::Day,
            18..=20 => Phase::Dusk,
            _ => Phase::Night,
        }
    }
    pub fn season(self) -> Season {
        match self.month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validated_calendar_and_phases() {
        for invalid in [
            (0, 1, 1, 0, 0),
            (10000, 1, 1, 0, 0),
            (2000, 0, 1, 0, 0),
            (2000, 13, 1, 0, 0),
            (2000, 1, 1, 24, 0),
            (2000, 1, 1, 0, 60),
            (1900, 2, 29, 0, 0),
            (2001, 2, 29, 0, 0),
            (2000, 4, 31, 0, 0),
            (2000, 1, 0, 0, 0),
        ] {
            assert_eq!(
                CivilTime::new(invalid.0, invalid.1, invalid.2, invalid.3, invalid.4),
                None
            );
        }
        assert!(CivilTime::new(2000, 2, 29, 0, 0).is_some());
        assert!(CivilTime::new(2024, 2, 29, 0, 0).is_some());
        assert_eq!(CivilTime::default_epoch().date_key(), 20000101);
        for (month, hour, phase, season) in [
            (1, 4, Phase::Night, Season::Winter),
            (4, 5, Phase::Dawn, Season::Spring),
            (7, 8, Phase::Day, Season::Summer),
            (10, 18, Phase::Dusk, Season::Autumn),
            (12, 21, Phase::Night, Season::Winter),
        ] {
            let t = CivilTime::new(2027, month, 1, hour, 17).unwrap();
            assert_eq!(t.phase(), phase);
            assert_eq!(t.season(), season);
            assert_eq!(t.minute_of_day(), hour * 60 + 17);
        }
    }
}
