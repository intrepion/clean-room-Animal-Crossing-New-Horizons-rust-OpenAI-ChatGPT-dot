//! Original weekly Tideglass Trail, a gentle walk around four island shores.
use super::{
    TILE, World,
    calendar::{CivilTime, day_ordinal},
};
/// Coordinates are on the fixed sand ring for every island seed. No collision is added.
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
            && (300..1320).contains(&time.minute_of_day()))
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ground;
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
