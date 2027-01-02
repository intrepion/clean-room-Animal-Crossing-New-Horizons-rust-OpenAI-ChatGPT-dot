//! Player-planted sunpears occupy genuine island tiles, growing over three
//! forward civil days. Compact sorted save entries bound new trees to 32.
use super::{Feature, Ground, SIZE, World};
pub const MAX_ORCHARD_TREES: usize = 32;
impl World {
    pub fn orchard_stage(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.orchard[(z * SIZE + x) as usize]
    }
    pub fn potted_stage(&self) -> u8 {
        self.pockets.potted_stage()
    }
    pub(super) fn sapling_target(&self) -> Option<usize> {
        if self.interact() != super::Action::Sapling {
            return None;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(super::TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(super::TILE);
        Some((z * SIZE + x) as usize)
    }
    pub(super) fn lift_sapling(&mut self) -> u32 {
        let Some(i) = self.sapling_target() else {
            return 3;
        };
        if !self.pockets.store_sapling(self.orchard[i]) {
            return 7;
        }
        self.orchard[i] = 0;
        self.holes[i] = true;
        6
    }
    /// Only original player-planted adult trees can be moved. Never discard drops or reset
    /// a harvested tree into a fresh source: it must first have fully rested.
    pub(super) fn mature_transplant_preview(&self) -> Option<u32> {
        let i = self.tree_target()?;
        if self.orchard[i] != 4 {
            return None;
        }
        Some(if self.transplant_charges() == 0 {
            14
        } else if self.fruit_states[i] != 0 || self.tree_drops[i] != 0 || self.wood_states[i] != 0 {
            15
        } else {
            13
        })
    }
    pub(super) fn lift_mature_tree(&mut self) -> u32 {
        let i = self.tree_target().expect("reviewed grown tree");
        if !self.pockets.store_sapling(4) {
            return 7;
        }
        self.mature_transplants += 1;
        self.orchard[i] = 0;
        self.holes[i] = true;
        13
    }
    pub fn replant_sapling(&mut self) -> u32 {
        if self.room().is_some() || self.daily_key == 0 {
            return 2;
        }
        let Some(i) = self.dig_index() else {
            return 2;
        };
        if !self.holes[i] {
            return 2;
        }
        if self.potted_stage() == 0 {
            return 3;
        }
        if !self.plantable_tile(i as i32 % SIZE, i as i32 / SIZE) {
            return 5;
        }
        self.orchard[i] = self.pockets.take_sapling();
        // An adult fruit tree needs to settle after transplantation; no added fruit.
        if self.orchard[i] == 4 {
            self.fruit_states[i] = super::fruit::FRUIT_REGROW_DAYS;
        }
        self.holes[i] = false;
        1
    }
    pub fn fruit_planted(&self) -> u32 {
        self.fruit_planted
    }
    pub(super) fn plantable_tile(&self, x: i32, z: i32) -> bool {
        let c = self.base_cell(x, z);
        if c.ground != Ground::Grass
            || c.feature != Feature::Empty
            || (x, z) == (13, 14)
            || matches!((x, z), (14, 16) | (18, 16) | (16, 14) | (16, 18) | (15, 15))
            || self.orchard_stage(x, z) != 0
            || self.custom_garden_stage(x, z) != 0
        {
            return false;
        }
        for nz in z - 1..=z + 1 {
            for nx in x - 1..=x + 1 {
                if matches!(self.cell(nx, nz).feature, Feature::Tree | Feature::Sapling) {
                    return false;
                }
            }
        }
        true
    }
    /// 1 ready, 2 no facing hole, 3 no fruit, 4 orchard cap, 5 spacing/ledger invalid.
    pub fn plant_preview(&self) -> u32 {
        if self.room().is_some() || self.daily_key == 0 {
            return 2;
        }
        let Some(i) = self.dig_index() else {
            return 2;
        };
        if !self.holes[i] {
            return 2;
        }
        if self.pockets.fruit() == 0 {
            return 3;
        }
        if self.fruit_planted >= MAX_ORCHARD_TREES as u32 {
            return 4;
        }
        if !self.plantable_tile(i as i32 % SIZE, i as i32 / SIZE)
            || self.fruit_disposed() >= u64::from(self.fruit_gathered)
        {
            return 5;
        }
        1
    }
    pub fn plant_fruit(&mut self) -> u32 {
        let status = self.plant_preview();
        if status == 1 {
            let i = self.dig_index().expect("validated facing hole");
            self.pockets.remove_fruit();
            self.holes[i] = false;
            self.orchard[i] = 1;
            self.fruit_planted += 1;
        }
        status
    }
    pub(super) fn advance_orchard(&mut self, days: u32) {
        for stage in &mut self.orchard {
            if *stage != 0 {
                *stage = (*stage + days.min(3) as u8).min(4);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calendar::CivilTime, crafting::Craft, pockets::Item};
    fn day(d: u32) -> CivilTime {
        CivilTime::new(2027, 1, d, 5, 0).unwrap()
    }
    fn prepared() -> World {
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_shovel(), Craft::Built);
        w.refresh_day(day(1));
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.toggle_shovel();
        assert_eq!(w.dig_action(), 1);
        w.toggle_shovel();
        w
    }
    #[test]
    fn mature_relocation_does_not_offer_removal_of_natural_trees() {
        let mut w = World::new(42);
        let (x, z) = (1..SIZE - 1)
            .flat_map(|x| (1..SIZE - 1).map(move |z| (x, z)))
            .find(|&(x, z)| {
                w.cell(x, z).feature == Feature::Tree && w.passable(x * 1000 + 500, z * 1000 - 250)
            })
            .unwrap();
        w.x = x * 1000 + 500;
        w.z = z * 1000 - 250;
        w.facing = (0, 1);
        assert!(w.tree_target().is_some());
        assert_eq!(w.mature_transplant_preview(), None);
    }
    #[test]
    fn adult_tree_relocation_costs_one_snack_and_conserves_the_planted_tree() {
        let mut w = prepared();
        assert_eq!(w.eat_sunpear(), 2);
        assert!(w.pockets.insert(Item::Sunpear, 5));
        w.fruit_gathered = 5;
        assert_eq!(w.plant_fruit(), 1);
        w.refresh_day(day(4));
        assert_eq!(w.orchard_stage(16, 15), 4);
        w.toggle_shovel();
        assert_eq!(w.context_hint(), 55);
        assert_eq!(w.dig_action(), 14);
        for _ in 0..3 {
            assert_eq!(w.eat_sunpear(), 1);
        }
        assert_eq!(w.eat_sunpear(), 3);
        assert_eq!(w.transplant_charges(), 3);
        assert_eq!(w.fruit_eaten(), 3);
        let i = (15 * SIZE + 16) as usize;
        for material in 0..3 {
            match material {
                0 => w.fruit_states[i] = 3,
                1 => w.tree_drops[i] = 1,
                _ => w.wood_states[i] = 1,
            }
            assert_eq!(w.context_hint(), 56);
            assert_eq!(w.dig_action(), 15);
            assert_eq!(w.transplant_charges(), 3);
            w.fruit_states[i] = 0;
            w.tree_drops[i] = 0;
            w.wood_states[i] = 0;
        }
        assert_eq!(w.context_hint(), 54);
        w.pockets.insert_shells(180);
        let before = w.clone();
        assert_eq!(w.dig_action(), 7);
        assert_eq!(w, before);
        // Clear the test-only surplus before canonical conservation checks.
        for _ in 0..180 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.dig_action(), 13);
        assert_eq!(w.potted_stage(), 4);
        assert_eq!(w.transplant_charges(), 2);
        assert_eq!(w.orchard_stage(16, 15), 0);
        assert_eq!(w.fruit_planted(), 1);
        let save = w.save();
        let mut w = World::load(&save).unwrap();
        assert_eq!(w.save(), save);
        assert_eq!(w.potted_stage(), 4);
        assert_eq!(w.transplant_charges(), 2);
        w.facing = (1, 0);
        assert_eq!(w.toggle_shovel(), 1);
        assert_eq!(w.dig_action(), 1);
        assert_eq!(w.replant_sapling(), 1);
        assert_eq!(w.orchard_stage(17, 16), 4);
        assert_eq!(w.fruit_status(17, 16), 2);
        assert_eq!(w.fruit_planted(), 1);
        assert_eq!(w.transplant_charges(), 2);
        assert_eq!(World::load(&w.save()).unwrap().save(), w.save());
        w.fruit_gathered = 0;
        assert_eq!(w.eat_sunpear(), 4);
    }
    #[test]
    fn shovel_moves_a_sapling_without_consuming_another_fruit() {
        let mut blank = World::new(42);
        assert_eq!(blank.replant_sapling(), 2);
        assert_eq!(blank.lift_sapling(), 3);
        let mut w = prepared();
        assert_eq!(w.replant_sapling(), 3);
        w.x = 13500;
        w.z = 14250;
        assert_eq!(w.replant_sapling(), 2);
        assert!(w.enter_cottage());
        assert_eq!(w.replant_sapling(), 2);
        w.room = None;
        w.x = 16500;
        w.z = 16500;
        w.pockets.insert(Item::Sunpear, 1);
        w.fruit_gathered = 1;
        w.plant_fruit();
        w.refresh_day(day(2));
        assert_eq!(w.orchard_stage(16, 15), 2);
        w.toggle_shovel();
        assert_eq!(w.context_hint(), 35);
        w.pockets.insert_shells(190);
        let before = w.clone();
        assert_eq!(w.dig_action(), 7);
        assert_eq!(w, before);
        for _ in 0..190 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.dig_action(), 6);
        assert_eq!(w.potted_stage(), 2);
        assert!(w.hole_at(16, 15));
        assert_eq!(w.fruit_planted(), 1);
        let restored = World::load(&w.save()).unwrap();
        assert_eq!(restored.potted_stage(), 2);
        assert_eq!(restored.fruit_planted(), 1);
        w.refresh_day(day(3));
        assert_eq!(w.potted_stage(), 2);
        assert_eq!(w.replant_sapling(), 2);
        w.x = 16500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.dig_action(), 1);
        assert_eq!(w.replant_sapling(), 5);
        w.x = 16500;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.dig_action(), 1);
        assert_eq!(w.replant_sapling(), 1);
        assert_eq!(w.orchard_stage(17, 16), 2);
        assert_eq!(w.potted_stage(), 0);
        assert_eq!(w.fruit_planted(), 1);
        w.refresh_day(day(5));
        assert_eq!(w.orchard_stage(17, 16), 4);
    }
    #[test]
    fn plant_grow_harvest_and_restore() {
        let w = World::new(42);
        assert_eq!(w.plant_preview(), 2);
        let mut w = prepared();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.plant_preview(), 2);
        w.x = 16500;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.plant_preview(), 2);
        w.facing = (0, -1);
        assert_eq!(w.plant_fruit(), 3);
        w.pockets.insert(Item::Sunpear, 1);
        assert_eq!(w.plant_fruit(), 5);
        w.fruit_gathered = 1;
        w.x = 16500;
        w.z = 15250;
        w.toggle_shovel();
        assert_eq!(w.dig_action(), 1);
        w.toggle_shovel();
        assert_eq!(w.plant_preview(), 5);
        w.x = 16500;
        w.z = 16500;
        w.fruit_planted = 32;
        assert_eq!(w.plant_fruit(), 4);
        w.fruit_planted = 0;
        assert_eq!(w.plant_preview(), 1);
        assert_eq!(w.plant_fruit(), 1);
        assert_eq!(w.fruit_planted(), 1);
        assert_eq!(w.pockets.fruit(), 0);
        assert_eq!(w.orchard_stage(16, 15), 1);
        assert_eq!(w.orchard_stage(-1, 15), 0);
        assert_eq!(w.orchard_stage(16, -1), 0);
        assert_eq!(w.context_hint(), 34);
        assert_eq!(w.cell(16, 15).feature, Feature::Sapling);
        assert!(!w.passable(16500, 15500));
        assert!(!w.hole_at(16, 15));
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(day(2));
        assert_eq!(w.orchard_stage(16, 15), 2);
        w.refresh_day(day(3));
        assert_eq!(w.orchard_stage(16, 15), 3);
        w.refresh_day(day(2));
        assert_eq!(w.orchard_stage(16, 15), 3);
        w.refresh_day(day(4));
        assert_eq!(w.orchard_stage(16, 15), 4);
        assert_eq!(w.cell(16, 15).feature, Feature::Tree);
        assert_eq!(w.fruit_status(16, 15), 1);
        assert_eq!(w.shake_tree(), 5);
        assert_eq!(w.pickup(), crate::Pickup::CollectedFruit);
        assert_eq!(w.pockets.fruit(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert!(!w.plantable_tile(17, 15));
        assert!(!w.plantable_tile(16, 15));
        assert!(!w.plantable_tile(13, 13));
        assert!(!w.plantable_tile(13, 14));
        assert!(!w.plantable_tile(14, 16));
        assert!(!w.plantable_tile(0, 0));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(w.plant_preview(), 2);
    }
}
