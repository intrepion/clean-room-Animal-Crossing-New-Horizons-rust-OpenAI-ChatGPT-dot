//! Original sunpear trees. A dropped fruit and its regrowth countdown are independent.
use super::{Feature, Pickup, SIZE, World, pockets::Item};
pub const FRUIT_REGROW_DAYS: u8 = 3;
pub const MAX_TRANSPLANT_CHARGES: u32 = 3;
impl World {
    pub(super) fn fruit_disposed(&self) -> u64 {
        u64::from(self.sold_fruit)
            + u64::from(self.gifted_fruit)
            + u64::from(self.fruit_planted)
            + u64::from(self.fruit_eaten)
    }
    /// A sunpear snack gives one landscaping charge, not a timed hunger mechanic.
    pub fn transplant_charges(&self) -> u32 {
        self.fruit_eaten.saturating_sub(self.mature_transplants)
    }
    pub fn fruit_eaten(&self) -> u32 {
        self.fruit_eaten
    }
    /// 1 eaten, 2 none retained, 3 enough charges already, 4 invalid ledger.
    pub fn eat_sunpear(&mut self) -> u32 {
        if self.pockets.fruit() == 0 {
            return 2;
        }
        if self.transplant_charges() >= MAX_TRANSPLANT_CHARGES {
            return 3;
        }
        if self.fruit_disposed() >= u64::from(self.fruit_gathered) {
            return 4;
        }
        self.pockets.remove_fruit();
        self.fruit_eaten += 1;
        1
    }

    pub fn fruit_gathered(&self) -> u32 {
        self.fruit_gathered
    }
    pub fn fruit_tree(&self, x: i32, z: i32) -> bool {
        self.cell(x, z).feature == Feature::Tree
            && (self.orchard_stage(x, z) == 4
                || (x * 3 + z * 7 + (self.seed % 11) as i32).rem_euclid(4) == 1)
    }
    /// 0 non-fruit tree, 1 ripe, 2 growing, 3 dropped fruit waiting for collection.
    pub fn fruit_status(&self, x: i32, z: i32) -> u32 {
        if !self.fruit_tree(x, z) {
            return 0;
        }
        let state = self.fruit_states[(z * SIZE + x) as usize];
        if state & 4 != 0 {
            3
        } else if state & 3 == 0 {
            1
        } else {
            2
        }
    }
    pub(super) fn shake_fruit(&mut self, i: usize) -> Option<u32> {
        let x = i as i32 % SIZE;
        let z = i as i32 / SIZE;
        match self.fruit_status(x, z) {
            1 => {
                self.fruit_states[i] = 4 | FRUIT_REGROW_DAYS;
                Some(5)
            }
            3 => Some(6),
            _ => None,
        }
    }
    pub(super) fn collect_tree_fruit(&mut self) -> Option<Pickup> {
        let i = self.tree_target()?;
        if self.fruit_states[i] & 4 == 0 {
            return None;
        }
        if self.fruit_gathered == u32::MAX || !self.pockets.insert(Item::Sunpear, 1) {
            return Some(Pickup::Full);
        }
        self.fruit_gathered += 1;
        self.fruit_states[i] &= 3;
        Some(Pickup::CollectedFruit)
    }
    pub(super) fn advance_fruit(&mut self, days: u32) {
        for state in &mut self.fruit_states {
            *state = (*state & 4) | (*state & 3).saturating_sub(days.min(3) as u8);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TILE, calendar::CivilTime};
    #[test]
    fn sunpears_regrow_after_three_days_and_dropped_fruit_survives() {
        let mut w = World::new(42);
        let (x, z) = (1..SIZE - 1)
            .flat_map(|x| (1..SIZE - 1).map(move |z| (x, z)))
            .find(|&(x, z)| w.fruit_tree(x, z) && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        assert_eq!(w.fruit_status(-1, 0), 0);
        assert_eq!(w.fruit_status(x, z), 1);
        w.refresh_day(CivilTime::new(2027, 1, 30, 5, 0).unwrap());
        assert_eq!(w.collect_tree_fruit(), None);
        assert_eq!(w.shake_tree(), 5);
        assert_eq!(w.shake_tree(), 6);
        assert_eq!(w.fruit_status(x, z), 3);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.pockets.insert_shells(200);
        assert_eq!(w.pickup(), Pickup::Full);
        w.pockets = Default::default();
        w.fruit_gathered = u32::MAX;
        assert_eq!(w.pickup(), Pickup::Full);
        w.fruit_gathered = 0;
        w.refresh_day(CivilTime::new(2027, 2, 1, 5, 0).unwrap());
        assert_eq!(w.fruit_status(x, z), 3);
        assert_eq!(w.pickup(), Pickup::CollectedFruit);
        assert_eq!(w.pockets.fruit(), 1);
        assert_eq!(w.fruit_status(x, z), 2);
        w.refresh_day(CivilTime::new(2027, 1, 31, 5, 0).unwrap());
        assert_eq!(w.fruit_status(x, z), 2);
        assert_eq!(w.shake_tree(), 1);
        assert_eq!(w.fruit_status(x, z), 2);
        w.refresh_day(CivilTime::new(2027, 2, 2, 5, 0).unwrap());
        assert_eq!(w.fruit_status(x, z), 1);
        assert_eq!(w.shake_tree(), 5);
        assert_eq!(w.pickup(), Pickup::CollectedFruit);
        assert_eq!(w.pockets.fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }
}
