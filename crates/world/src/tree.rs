//! Renewable branches from ordinary trees, with an explicit drop/collection split.
use super::{Action, Pickup, SIZE, TILE, World, pockets::Item};
impl World {
    pub(super) fn tree_target(&self) -> Option<usize> {
        if self.interact() != Action::Tree {
            return None;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        Some((z * SIZE + x) as usize)
    }
    pub fn tree_drop(&self, x: i32, z: i32) -> u32 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        u32::from(self.tree_drops[(z * SIZE + x) as usize])
    }
    /// 0=not facing tree, 1=branch dropped, 2=branch waiting, 3=already gathered,
    /// 4=tool equipped or island day not initialized.
    pub fn shake_tree(&mut self) -> u32 {
        if self.equipped()
            || self.can_equipped()
            || self.shovel_equipped()
            || self.net_equipped()
            || self.daily_key == 0
        {
            return 4;
        }
        let Some(i) = self.tree_target() else {
            return 0;
        };
        if let Some(result) = self.shake_fruit(i) {
            return result;
        }
        match self.tree_drops[i] {
            0 => {
                self.tree_drops[i] = 1;
                1
            }
            1 => 2,
            _ => 3,
        }
    }
    pub(super) fn collect_tree_branch(&mut self) -> Option<Pickup> {
        let i = self.tree_target()?;
        if self.tree_drops[i] != 1 {
            return None;
        }
        if self.tree_twigs_gathered == u32::MAX || !self.pockets.insert(Item::Twig, 1) {
            return Some(Pickup::Full);
        }
        self.tree_twigs_gathered += 1;
        self.tree_drops[i] = 2;
        Some(Pickup::CollectedTwig)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feature, calendar::CivilTime};
    fn at_tree() -> World {
        let mut w = World::new(42);
        assert_eq!(w.cell(14, 3).feature, Feature::Tree);
        assert!(w.passable(14500, 2750));
        w.x = 14500;
        w.z = 2750;
        w.facing = (0, 1);
        w
    }
    #[test]
    fn branches_are_renewable_once_each_forward_day() {
        let mut w = at_tree();
        let i = w.tree_target().unwrap();
        let (x, z) = ((i as i32) % SIZE, (i as i32) / SIZE);
        assert_eq!(w.tree_drop(-1, z), 0);
        assert_eq!(w.tree_drop(x, SIZE), 0);
        assert_eq!(w.shake_tree(), 4);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.collect_tree_branch(), None);
        assert_eq!(w.shake_tree(), 1);
        assert_eq!(w.tree_drop(x, z), 1);
        assert_eq!(w.shake_tree(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert!(w.pockets.insert_shells(200));
        assert_eq!(w.pickup(), Pickup::Full);
        w.pockets = Default::default();
        w.tree_twigs_gathered = u32::MAX;
        assert_eq!(w.pickup(), Pickup::Full);
        w.tree_twigs_gathered = 0;
        assert_eq!(w.pickup(), Pickup::CollectedTwig);
        assert_eq!(w.tree_drop(x, z), 2);
        assert_eq!(w.shake_tree(), 3);
        assert_eq!(w.pockets.twigs(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.shake_tree(), 3);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.tree_drop(x, z), 0);
        assert_eq!(w.shake_tree(), 1);
        w.rod_equipped = true;
        assert_eq!(w.shake_tree(), 4);
        w.rod_equipped = false;
        w.can_equipped = true;
        assert_eq!(w.shake_tree(), 4);
        w.can_equipped = false;
        w.shovel_equipped = true;
        assert_eq!(w.shake_tree(), 4);
        w.shovel_equipped = false;
        w.net_equipped = true;
        assert_eq!(w.shake_tree(), 4);
        w.net_equipped = false;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, 1);
        assert_eq!(w.shake_tree(), 0);
    }
}
