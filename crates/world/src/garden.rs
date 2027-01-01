//! Four starter flower plots; the civil day, not simulation ticks, governs flowering.
use super::{Feature, Ground, SIZE, TILE, World};
pub const MAX_CUSTOM_BEDS: usize = 16;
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
    pub fn custom_garden_stage(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.custom_garden[(z * SIZE + x) as usize]
    }
    pub fn custom_bed_count(&self) -> u32 {
        self.flowers_planted.saturating_sub(self.beds_removed)
    }
    pub(super) fn facing_custom_bed(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        (self.custom_garden_stage(x, z) != 0).then_some((z * SIZE + x) as usize)
    }
    pub(super) fn remove_custom_bed(&mut self) -> u32 {
        let Some(i) = self.facing_custom_bed() else {
            return 3;
        };
        if self.custom_garden[i] != Plot::Empty as u8 {
            return 9;
        }
        self.custom_garden[i] = 0;
        self.beds_removed += 1;
        8
    }
    pub fn flowers_planted(&self) -> u32 {
        self.flowers_planted
    }
    pub(super) fn custom_bed_tile(&self, x: i32, z: i32) -> bool {
        let c = self.base_cell(x, z);
        c.ground == Ground::Grass
            && c.feature == Feature::Empty
            && (x, z) != (13, 14)
            && !matches!((x, z), (14, 16) | (18, 16) | (16, 14) | (16, 18) | (15, 15))
            && self.orchard_stage(x, z) == 0
            && self.custom_garden_stage(x, z) == 0
    }
    /// A harvested dawnbell establishes a reusable garden bed on a facing hole.
    pub fn flower_plant_preview(&self) -> u32 {
        if self.room().is_some() || self.daily_key == 0 {
            return 2;
        }
        let Some(i) = self.dig_index() else {
            return 2;
        };
        if !self.holes[i] {
            return 2;
        }
        if self.pockets.flowers() == 0 {
            return 3;
        }
        if self.custom_bed_count() >= MAX_CUSTOM_BEDS as u32 || self.flowers_planted == u32::MAX {
            return 4;
        }
        if !self.custom_bed_tile(i as i32 % SIZE, i as i32 / SIZE)
            || u64::from(self.sold_flowers)
                + u64::from(self.gifted_flowers)
                + u64::from(self.flowers_planted)
                >= u64::from(self.flowers_gathered)
        {
            return 5;
        }
        1
    }
    pub fn plant_flower(&mut self) -> u32 {
        let status = self.flower_plant_preview();
        if status == 1 {
            let i = self.dig_index().expect("validated garden target");
            self.pockets.remove_flower();
            self.holes[i] = false;
            self.custom_garden[i] = Plot::Sprout as u8;
            self.flowers_planted += 1;
        }
        status
    }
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
        self.stand_bench();
        self.can_equipped = !self.can_equipped;
        self.path_mode = false;
        self.rod_equipped = false;
        self.shovel_equipped = false;
        self.net_equipped = false;
        self.axe_equipped = false;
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
        if self.garden_at(x, z) == 0 {
            return 0;
        }
        let mut count = 0;
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            if self.garden_at(x + dx, z + dz) == Plot::Sprout as u32 {
                self.set_plot(x + dx, z + dz, Plot::Watered);
                count += 1;
            }
        }
        count
    }
    pub fn garden_at(&self, x: i32, z: i32) -> u32 {
        plot_index(x, z).map_or_else(
            || u32::from(self.custom_garden_stage(x, z)),
            |i| self.garden[i] as u32,
        )
    }
    fn set_plot(&mut self, x: i32, z: i32, stage: Plot) {
        if let Some(i) = plot_index(x, z) {
            self.garden[i] = stage;
        } else {
            self.custom_garden[(z * SIZE + x) as usize] = stage as u8;
        }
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
        let Some(plot) = Plot::decode(self.garden_at(x, z) as u8) else {
            return 0;
        };
        match plot {
            Plot::Empty => {
                self.set_plot(x, z, Plot::Sprout);
                1
            }
            Plot::Sprout => {
                self.set_plot(x, z, Plot::Watered);
                2
            }
            Plot::Watered => 3,
            Plot::Bloom => 4,
        }
    }
    pub(super) fn harvest_bloom(&mut self) -> Option<crate::Pickup> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if self.garden_at(x, z) != Plot::Bloom as u32 {
            return None;
        }
        if self.flowers_gathered == u32::MAX
            || !self.pockets.insert(crate::pockets::Item::DawnBell, 1)
        {
            return Some(crate::Pickup::Full);
        }
        self.set_plot(x, z, Plot::Empty);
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
        for plot in &mut self.custom_garden {
            if *plot == Plot::Sprout as u8 {
                *plot = Plot::Watered as u8;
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
        for plot in &mut self.custom_garden {
            if *plot == Plot::Watered as u8 {
                *plot = Plot::Bloom as u8;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Feature, calendar::CivilTime};
    #[test]
    fn shovel_removes_empty_custom_bed_but_not_living_flowers() {
        let mut w = World::new(42);
        assert_eq!(w.remove_custom_bed(), 3);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.toggle_shovel();
        w.dig_action();
        w.toggle_shovel();
        w.flowers_gathered = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.plant_flower(), 1);
        assert_eq!(w.custom_bed_count(), 1);
        w.toggle_shovel();
        assert_eq!(w.dig_preview(), 9);
        assert_eq!(w.dig_action(), 9);
        assert_eq!(w.context_hint(), 37);
        assert_eq!(w.remove_custom_bed(), 9);
        w.toggle_shovel();
        w.tend_garden();
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        w.pickup();
        w.toggle_shovel();
        assert_eq!(w.dig_preview(), 8);
        assert_eq!(w.context_hint(), 36);
        assert_eq!(w.dig_action(), 8);
        assert!(!w.hole_at(16, 15));
        assert_eq!(w.custom_bed_count(), 0);
        assert_eq!(w.flowers_planted(), 1);
        assert_eq!(World::load(&w.save()).unwrap().custom_bed_count(), 0);
        assert_eq!(w.dig_action(), 1);
        w.flowers_planted = u32::MAX;
        w.beds_removed = u32::MAX;
        assert_eq!(w.flower_plant_preview(), 4);
    }
    #[test]
    fn custom_bed_uses_one_flower_and_becomes_reusable() {
        let mut w = World::new(42);
        assert_eq!(w.flower_plant_preview(), 2);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.toggle_shovel();
        assert_eq!(w.dig_action(), 1);
        w.toggle_shovel();
        assert_eq!(w.plant_flower(), 3);
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.plant_flower(), 5);
        w.flowers_gathered = 1;
        w.flowers_planted = 16;
        assert_eq!(w.plant_flower(), 4);
        w.flowers_planted = 0;
        assert_eq!(w.plant_flower(), 1);
        assert_eq!(w.flowers_planted(), 1);
        assert_eq!(w.garden_at(16, 15), 2);
        assert_eq!(w.cell(16, 15).feature, Feature::Garden);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.garden_at(16, 15), 4);
        assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
        assert_eq!(w.garden_at(16, 15), 1);
        assert_eq!(w.pockets.flowers(), 1);
        assert_eq!(w.tend_garden(), 1);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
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
    #[test]
    fn custom_bed_validation_and_rain_or_can_water() {
        let mut w = World::new(42);
        assert_eq!(w.custom_garden_stage(-1, 0), 0);
        assert_eq!(w.custom_garden_stage(0, -1), 0);
        assert!(!w.custom_bed_tile(0, 0));
        assert!(!w.custom_bed_tile(13, 13));
        assert!(!w.custom_bed_tile(13, 14));
        w.harvested[(16 * SIZE + 14) as usize] = true;
        assert!(!w.custom_bed_tile(14, 16));
        w.orchard[(15 * SIZE + 16) as usize] = 1;
        assert!(!w.custom_bed_tile(16, 15));
        assert!(!w.plantable_tile(16, 15));
        w.orchard[(15 * SIZE + 16) as usize] = 0;
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        assert!(!w.custom_bed_tile(16, 15));
        assert!(!w.plantable_tile(16, 15));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 6, 4, 5, 0).unwrap());
        assert!(w.enter_cottage());
        assert_eq!(w.flower_plant_preview(), 2);
        w.room = None;
        assert_eq!(w.flower_plant_preview(), 2);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(w.flower_plant_preview(), 2);
        w.custom_garden[(15 * SIZE + 16) as usize] = 0;
        assert_eq!(w.flower_plant_preview(), 2);
        w.x = 14500;
        w.z = 15250;
        w.facing = (0, 1);
        w.holes[(16 * SIZE + 14) as usize] = true;
        w.flowers_gathered = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.flower_plant_preview(), 5);
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        // Watering a custom bed uses the same cross-shaped neighborhood.
        w.can_equipped = true;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.water_zone(), 1);
        assert_eq!(w.garden_at(16, 15), 3);
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        let t = (0..24)
            .step_by(3)
            .map(|h| CivilTime::new(2027, 6, 4, h, 0).unwrap())
            .find(|&t| {
                t.gameplay_day() == w.daily_key && w.weather(t) == crate::weather::Weather::Rain
            })
            .unwrap();
        assert_eq!(w.rain_water(t), 1);
    }
}
