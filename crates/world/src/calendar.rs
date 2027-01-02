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
    /// Start of the following three-hour civil-time weather interval.
    /// Returns None when the calendar would exceed the representable year.
    pub fn next_weather_interval(self) -> Option<Self> {
        let next = (self.hour / 3 + 1) * 3;
        if next < 24 {
            return Self::new(self.year, self.month, self.day, next, 0);
        }
        self.next_civil_date()
    }
    /// Midnight of the next Gregorian date, or None beyond year 9999.
    pub fn next_civil_date(self) -> Option<Self> {
        if let Some(t) = Self::new(self.year, self.month, self.day + 1, 0, 0) {
            return Some(t);
        }
        if self.month < 12 {
            Self::new(self.year, self.month + 1, 1, 0, 0)
        } else {
            Self::new(self.year + 1, 1, 1, 0, 0)
        }
    }
    /// The gameplay day turns over at 05:00 local civil time, not midnight.
    /// Date key zero denotes the epoch's unrepresentable previous date.
    pub fn gameplay_day(self) -> u32 {
        if self.hour >= 5 {
            return self.date_key();
        }
        if self.day > 1 {
            return self.date_key() - 1;
        }
        let (year, month) = if self.month > 1 {
            (self.year, self.month - 1)
        } else {
            (self.year - 1, 12)
        };
        if year == 0 {
            return 0;
        }
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let d = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        year * 10000 + month * 100 + d
    }
    pub fn valid_day_key(key: u32) -> bool {
        key == 0 || Self::new(key / 10000, (key / 100) % 100, key % 100, 5, 0).is_some()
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
/// Ordinal for a nonzero, validated civil date key. Gregorian leap years are
/// handled without iterating over days, even across very long offline intervals.
pub(super) fn day_ordinal(key: u32) -> u32 {
    let year = key / 10000;
    let prior = year - 1;
    let month = key / 100 % 100;
    let day = key % 100;
    let before = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][(month - 1) as usize];
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    prior * 365 + prior / 4 - prior / 100 + prior / 400 + before + day - 1
        + u32::from(month > 2 && leap)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weather_intervals_cross_civil_midnight_and_calendar_boundaries() {
        for hour in 0..21 {
            for minute in [0, 59] {
                let t = CivilTime::new(2027, 7, 3, hour, minute).unwrap();
                let next = t.next_weather_interval().unwrap();
                assert_eq!(next.date_key(), t.date_key());
                assert_eq!(next.minute_of_day(), (hour / 3 + 1) * 180);
            }
        }
        for (y, m, d, expected) in [
            (2027, 7, 3, 20270704),
            (2024, 2, 28, 20240229),
            (2024, 2, 29, 20240301),
            (2027, 2, 28, 20270301),
            (2027, 4, 30, 20270501),
            (2027, 12, 31, 20280101),
        ] {
            for hour in 21..24 {
                let next = CivilTime::new(y, m, d, hour, 59)
                    .unwrap()
                    .next_weather_interval()
                    .unwrap();
                assert_eq!((next.date_key(), next.minute_of_day()), (expected, 0));
            }
        }
        assert_eq!(
            CivilTime::new(9999, 12, 31, 23, 59)
                .unwrap()
                .next_weather_interval(),
            None
        );
    }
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
    #[test]
    fn gameplay_day_boundary_and_rollbacks() {
        for (y, m, d, h, want) in [
            (2027, 1, 1, 4, 20261231),
            (2027, 1, 1, 5, 20270101),
            (2027, 1, 2, 4, 20270101),
            (2024, 3, 1, 4, 20240229),
            (2027, 3, 1, 4, 20270228),
            (2027, 5, 1, 4, 20270430),
            (1, 1, 1, 4, 0),
            (2000, 3, 1, 4, 20000229),
            (1900, 3, 1, 4, 19000228),
        ] {
            assert_eq!(CivilTime::new(y, m, d, h, 59).unwrap().gameplay_day(), want);
        }
        assert!(CivilTime::valid_day_key(0));
        assert!(CivilTime::valid_day_key(20270101));
        assert!(!CivilTime::valid_day_key(20270230));
    }

    #[test]
    fn ordinals_cross_month_year_and_leap_boundaries() {
        assert_eq!(day_ordinal(20240301) - day_ordinal(20240228), 2);
        assert_eq!(day_ordinal(19000301) - day_ordinal(19000228), 1);
        assert_eq!(day_ordinal(20000301) - day_ordinal(20000228), 2);
        assert_eq!(day_ordinal(20280101) - day_ordinal(20271231), 1);
    }
}
