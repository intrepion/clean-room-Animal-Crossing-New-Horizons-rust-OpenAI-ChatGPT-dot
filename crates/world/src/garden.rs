//! Four starter flower plots; the civil day, not simulation ticks, governs flowering.
use super::{TILE, World};
pub const PLOTS: [(i32, i32); 4] = [(15, 17), (14, 17), (17, 17), (17, 18)];
pub fn plot_index(x: i32, z: i32) -> Option<usize> {
    PLOTS.iter().position(|&(px, pz)| px == x && pz == z)
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Plot {
    #[default]
    Empty = 1,
    Sprout = 2,
    Watered = 3,
    Bloom = 4,
}
impl Plot {
    pub(super) fn decode(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Empty),
            2 => Some(Self::Sprout),
            3 => Some(Self::Watered),
            4 => Some(Self::Bloom),
            _ => None,
        }
    }
}
impl World {
    pub fn flowers_gathered(&self) -> u32 {
        self.flowers_gathered
    }
    pub fn has_can(&self) -> bool {
        self.pockets.has_can()
    }
    pub fn can_equipped(&self) -> bool {
        self.can_equipped
    }
    pub fn toggle_can(&mut self) -> u32 {
        if self.room.is_some() || !self.has_can() {
            return 0;
        }
        self.can_equipped = !self.can_equipped;
        self.rod_equipped = false;
        self.shovel_equipped = false;
        self.net_equipped = false;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.can_equipped { 1 } else { 2 }
    }
    /// Water a target plot and its immediately adjacent beds, never remotely.
    pub fn water_zone(&mut self) -> u32 {
        if !self.can_equipped || self.daily_key == 0 {
            return 0;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if plot_index(x, z).is_none() {
            return 0;
        }
        let mut count = 0;
        for (i, &(px, pz)) in PLOTS.iter().enumerate() {
            if (px - x).abs() + (pz - z).abs() <= 1 && self.garden[i] == Plot::Sprout {
                self.garden[i] = Plot::Watered;
                count += 1;
            }
        }
        count
    }
    pub fn garden_at(&self, x: i32, z: i32) -> u32 {
        plot_index(x, z).map_or(0, |i| self.garden[i] as u32)
    }
    /// 0=not facing a plot, 1=planted, 2=watered, 3=already watered, 4=bloom, 5=unavailable.
    pub fn tend_garden(&mut self) -> u32 {
        if self.room.is_some()
            || self.equipped()
            || self.shovel_equipped()
            || self.net_equipped()
            || self.daily_key == 0
        {
            return 5;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        let Some(i) = plot_index(x, z) else {
            return 0;
        };
        match self.garden[i] {
            Plot::Empty => {
                self.garden[i] = Plot::Sprout;
                1
            }
            Plot::Sprout => {
                self.garden[i] = Plot::Watered;
                2
            }
            Plot::Watered => 3,
            Plot::Bloom => 4,
        }
    }
    pub(super) fn harvest_bloom(&mut self) -> Option<crate::Pickup> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        let i = plot_index(x, z)?;
        if self.garden[i] != Plot::Bloom {
            return None;
        }
        if self.flowers_gathered == u32::MAX
            || !self.pockets.insert(crate::pockets::Item::DawnBell, 1)
        {
            return Some(crate::Pickup::Full);
        }
        self.garden[i] = Plot::Empty;
        self.flowers_gathered += 1;
        Some(crate::Pickup::CollectedFlower)
    }
    /// Observed rain waters all unwatered sprouts on the current island day.
    /// Old clock observations cannot change the current day's garden.
    pub fn rain_water(&mut self, time: crate::calendar::CivilTime) -> u32 {
        if self.daily_key == 0
            || time.gameplay_day() != self.daily_key
            || self.weather(time) != crate::weather::Weather::Rain
        {
            return 0;
        }
        let mut count = 0;
        for plot in &mut self.garden {
            if *plot == Plot::Sprout {
                *plot = Plot::Watered;
                count += 1;
            }
        }
        count
    }
    pub(super) fn advance_garden(&mut self) {
        for plot in &mut self.garden {
            if *plot == Plot::Watered {
                *plot = Plot::Bloom;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Feature, calendar::CivilTime};
    #[test]
    fn flowers_only_bloom_on_forward_watered_day() {
        let mut w = World::new(42);
        assert_eq!(w.tend_garden(), 5);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.garden_at(0, 0), 0);
        assert_eq!(w.tend_garden(), 0);
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        assert_eq!(w.cell(15, 17).feature, Feature::Garden);
        assert_eq!(w.interact(), Action::Garden);
        assert_eq!(w.garden_at(15, 17), 1);
        assert_eq!(w.tend_garden(), 1);
        assert_eq!(w.garden_at(15, 17), 2);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.garden_at(15, 17), 2);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(w.tend_garden(), 3);
        assert_eq!(w.garden_at(15, 17), 3);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.garden_at(15, 17), 3);
        w.refresh_day(CivilTime::new(2027, 1, 3, 5, 0).unwrap());
        assert_eq!(w.tend_garden(), 4);
        assert_eq!(w.garden_at(15, 17), 4);
        assert_eq!(w.garden_at(14, 17), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.rod_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.rod_equipped = false;
        w.shovel_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.shovel_equipped = false;
        w.net_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.net_equipped = false;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.tend_garden(), 5);
    }

    #[test]
    fn harvesting_is_atomic_and_requires_bloom() {
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        assert_eq!(w.harvest_bloom(), None);
        w.tend_garden();
        w.tend_garden();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert!(w.pockets.insert_shells(200));
        assert_eq!(w.pickup(), crate::Pickup::Full);
        assert_eq!(w.garden_at(15, 17), 4);
        w.pockets = crate::pockets::Pockets::default();
        w.flowers_gathered = u32::MAX;
        assert_eq!(w.pickup(), crate::Pickup::Full);
        w.flowers_gathered = 0;
        assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
        assert_eq!(w.garden_at(15, 17), 1);
        assert_eq!(w.pockets.flowers(), 1);
        assert_eq!(w.harvest_bloom(), None);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }

    #[test]
    fn observed_rain_waters_all_sprouts_without_skipping_day() {
        let mut w = World::new(42);
        let wet = crate::calendar::CivilTime::new(2027, 6, 2, 6, 0).unwrap();
        let dry = crate::calendar::CivilTime::new(2027, 6, 2, 12, 0).unwrap();
        let old = crate::calendar::CivilTime::new(2027, 6, 1, 4, 0).unwrap();
        assert_eq!(w.rain_water(wet), 0);
        w.refresh_day(wet);
        w.garden = [Plot::Sprout, Plot::Empty, Plot::Sprout, Plot::Bloom];
        assert_eq!(w.rain_water(dry), 0);
        assert_eq!(w.rain_water(old), 0);
        assert_eq!(w.rain_water(wet), 2);
        assert_eq!(w.rain_water(wet), 0);
        assert_eq!(
            w.garden,
            [Plot::Watered, Plot::Empty, Plot::Watered, Plot::Bloom]
        );
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 6, 3, 5, 0).unwrap());
        assert_eq!(
            w.garden,
            [Plot::Bloom, Plot::Empty, Plot::Bloom, Plot::Bloom]
        );
    }

    #[test]
    fn watering_tool_targets_adjacent_sprouts_and_is_mutually_exclusive() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_can(), 0);
        assert_eq!(w.water_zone(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.pockets.insert(crate::pockets::Item::Twig, 8);
        w.craft_can();
        w.craft_rod();
        assert_eq!(w.toggle_can(), 1);
        assert_eq!(w.water_zone(), 0);
        assert!(!w.enter_cottage());
        assert_eq!(w.toggle_rod(), 1);
        assert!(!w.can_equipped());
        assert_eq!(w.toggle_can(), 1);
        assert!(!w.equipped());
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.water_zone(), 0);
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        w.garden = [Plot::Sprout, Plot::Sprout, Plot::Sprout, Plot::Empty];
        assert_eq!(w.water_zone(), 2);
        assert_eq!(
            w.garden,
            [Plot::Watered, Plot::Watered, Plot::Sprout, Plot::Empty]
        );
        assert_eq!(w.water_zone(), 0);
        assert_eq!(w.toggle_can(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.toggle_can(), 0);
    }
}
