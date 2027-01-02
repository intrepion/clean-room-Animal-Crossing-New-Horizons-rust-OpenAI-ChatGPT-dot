//! A bounded read-only field schedule. An open window is not a guarantee that
//! a particular beach, tree, or dig site currently contains a specimen.
use super::{
    World, calendar::CivilTime, fishing::fish_species, insects::moth_season, pockets::Item,
};
/// Original six collection entries in stable exhibit bit order.
pub const SPECIMEN_NAMES: [&str; 6] = [
    "Silverfin",
    "Moonstripe",
    "Fossil",
    "Cedarwing",
    "Amber lantern moth",
    "Copperwake",
];
pub const SPECIMEN_WINDOWS: [&str; 6] = [
    "05:00-18:00, except summer dawn",
    "18:00-05:00, year-round",
    "Any adopted island day",
    "Any adopted island day, year-round",
    "April-October, adopted island day",
    "June-August, 05:00-08:00",
];
/// Bounded static field-guide labels shared by all clients.
pub fn field_guide_text(index: u32, part: u32) -> Option<&'static str> {
    match part {
        0 => SPECIMEN_NAMES.get(index as usize).copied(),
        1 => SPECIMEN_WINDOWS.get(index as usize).copied(),
        _ => None,
    }
}
impl World {
    pub fn wildlife_window_mask(&self, time: CivilTime) -> u32 {
        let fish = match fish_species(time) {
            Item::Moonstripe => 2,
            Item::Copperwake => 32,
            _ => 1,
        };
        let day = self.daily_key;
        let land = if day == 0 {
            0
        } else {
            4 | 8 | if moth_season(day) { 16 } else { 0 }
        };
        fish | land
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_guide_text_is_bounded_and_complete() {
        for index in 0..6 {
            for part in 0..2 {
                let text = field_guide_text(index, part).unwrap();
                assert!(text.is_ascii());
                assert!(text.len() <= 64);
            }
        }
        assert_eq!(field_guide_text(6, 0), None);
        assert_eq!(field_guide_text(6, 1), None);
        assert_eq!(field_guide_text(0, 2), None);
    }
    #[test]
    fn schedule_matches_every_month_and_hour_and_adopted_day_boundary() {
        let mut world = World::new(42);
        assert_eq!(world.wildlife_window_mask(CivilTime::default_epoch()), 1);
        for month in 1..=12 {
            for hour in 0..24 {
                for minute in [0, 59] {
                    let t = CivilTime::new(2027, month, 2, hour, minute).unwrap();
                    world.refresh_day(t);
                    let mask = world.wildlife_window_mask(t);
                    let fish = if !(5..18).contains(&hour) {
                        2
                    } else if (6..=8).contains(&month) && hour < 8 {
                        32
                    } else {
                        1
                    };
                    assert_eq!(mask & 35, fish);
                    assert_eq!(mask & 12, 12);
                    assert_eq!(mask & 16, if (4..=10).contains(&month) { 16 } else { 0 });
                }
            }
        }
        let t = CivilTime::new(2027, 4, 1, 4, 59).unwrap();
        let mut world = World::new(42);
        world.refresh_day(t);
        assert_eq!(world.wildlife_window_mask(t) & 16, 0);
        let t = CivilTime::new(2027, 4, 1, 5, 0).unwrap();
        world.refresh_day(t);
        assert_eq!(world.wildlife_window_mask(t) & 16, 16);
        let backwards = CivilTime::new(2027, 3, 31, 23, 59).unwrap();
        assert!(!world.refresh_day(backwards));
        assert_eq!(world.wildlife_window_mask(backwards) & 16, 16);
        let t = CivilTime::new(2027, 11, 1, 5, 0).unwrap();
        world.refresh_day(t);
        assert_eq!(world.wildlife_window_mask(t) & 16, 0);
    }
}
