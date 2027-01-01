//! One original purchasable cedar bench, with a compact persistent location.
use super::{Action, Pickup, SIZE, TILE, World};
pub const BENCH_COST: u64 = 200;
pub const LANTERN_WOOD: u16 = 3;
pub const LANTERN_STONE: u16 = 1;
use super::crafting::Craft;
impl World {
    pub fn lantern_lit(&self) -> bool {
        self.lantern_lit
    }
    /// 0 unavailable, 1 switched on, 2 switched off.
    pub fn toggle_lantern(&mut self) -> u32 {
        if self.context_hint() != 53 {
            return 0;
        }
        self.lantern_lit = !self.lantern_lit;
        if self.lantern_lit { 1 } else { 2 }
    }
    pub fn lantern_location(&self) -> u16 {
        self.lantern_location
    }
    pub fn lantern_at(&self, x: i32, z: i32) -> bool {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return false;
        }
        self.lantern_location == (z * SIZE + x) as u16 + 2
    }
    pub(super) fn facing_lantern(&self) -> bool {
        self.lantern_at(
            (self.x + self.facing.0 * 750).div_euclid(TILE),
            (self.z + self.facing.1 * 750).div_euclid(TILE),
        )
    }
    fn lantern_plan(&self) -> Result<super::pockets::Pockets, Craft> {
        if self.lantern_location != 0 {
            return Err(Craft::AlreadyOwned);
        }
        if self.interact() != Action::House {
            return Err(Craft::NotAtWorkbench);
        }
        if self.pockets.wood() < LANTERN_WOOD || self.pockets.stones() < LANTERN_STONE {
            return Err(Craft::MissingMaterials);
        }
        self.pockets
            .lantern_proposal(LANTERN_WOOD, LANTERN_STONE)
            .ok_or(Craft::PocketsFull)
    }
    pub fn lantern_preview(&self) -> Craft {
        self.lantern_plan().err().unwrap_or(Craft::Built)
    }
    pub fn craft_lantern(&mut self) -> Craft {
        match self.lantern_plan() {
            Ok(p) => {
                self.pockets = p;
                self.lantern_location = 1;
                Craft::Built
            }
            Err(e) => e,
        }
    }
    pub fn place_lantern(&mut self) -> u32 {
        if self.lantern_location != 1 || self.room.is_some() {
            return 2;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if (x, z) == (13, 14) || !self.benchable_tile(x, z) {
            return 3;
        }
        self.lantern_location = (z * SIZE + x) as u16 + 2;
        if !self.passable(self.x, self.z) {
            self.lantern_location = 1;
            return 3;
        }
        self.pockets.take_lantern();
        1
    }
    pub(super) fn pick_up_lantern(&mut self) -> Option<Pickup> {
        if !self.facing_lantern() {
            return None;
        }
        if !self.pockets.store_lantern() {
            return Some(Pickup::Full);
        }
        self.lantern_location = 1;
        self.lantern_lit = false;
        Some(Pickup::CollectedLantern)
    }

    /// 0 not owned, 1 in pockets, 2..=1025 placed at a tile.
    pub fn bench_location(&self) -> u16 {
        self.bench_location
    }
    /// Rest is transient; the safe standing anchor remains the saved position.
    pub fn bench_resting(&self) -> bool {
        self.bench_resting
    }
    pub fn bench_front(&self) -> (i32, i32) {
        [(0, 1), (-1, 0), (0, -1), (1, 0)][usize::from(self.bench_orientation)]
    }
    pub fn stand_bench(&mut self) -> bool {
        let was = self.bench_resting;
        self.bench_resting = false;
        was
    }
    pub(super) fn try_sit_bench(&mut self) {
        if self.active_tool() != 0 || self.path_mode || !self.facing_bench() {
            return;
        }
        let (fx, fz) = self.bench_front();
        if self.facing == (-fx, -fz) {
            self.bench_resting = true;
        }
    }
    pub fn bench_orientation(&self) -> u8 {
        self.bench_orientation
    }
    pub fn rotate_bench(&mut self) -> bool {
        if self.context_hint() != 42 {
            return false;
        }
        self.bench_orientation = (self.bench_orientation + 1) % 4;
        true
    }
    pub fn bench_at(&self, x: i32, z: i32) -> bool {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return false;
        }
        self.bench_location == (z * SIZE + x) as u16 + 2
    }
    pub fn buy_bench(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.bench_location != 0 {
            return 3;
        }
        if self.balance() < BENCH_COST {
            return 4;
        }
        if !self.pockets.store_bench() {
            return 5;
        }
        self.bench_location = 1;
        1
    }
    pub(super) fn benchable_tile(&self, x: i32, z: i32) -> bool {
        self.pathable_tile(x, z) && !self.path_at(x, z)
    }
    pub(super) fn facing_bench(&self) -> bool {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        self.bench_at(x, z)
    }
    pub(super) fn pick_up_bench(&mut self) -> Option<Pickup> {
        if !self.facing_bench() {
            return None;
        }
        if !self.pockets.store_bench() {
            return Some(Pickup::Full);
        }
        self.bench_location = 1;
        Some(Pickup::CollectedBench)
    }
    pub fn place_bench(&mut self) -> u32 {
        if self.bench_location != 1 || self.room.is_some() {
            return 2;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if (x, z) == (13, 14) || !self.benchable_tile(x, z) {
            return 3;
        }
        self.bench_location = (z * SIZE + x) as u16 + 2;
        if !self.passable(self.x, self.z) {
            self.bench_location = 1;
            return 3;
        }
        self.pockets.take_bench();
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::pockets::Item;
    #[test]
    fn purchase_and_placement_are_atomic_and_preserved() {
        let mut w = World::new(42);
        assert_eq!(w.buy_bench(), 2);
        assert_eq!(w.place_bench(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_bench(), 4);
        w.sold_shells = 5;
        w.shells_gathered = 5;
        assert!(w.pockets.insert_shells(200));
        assert_eq!(w.buy_bench(), 5);
        for _ in 0..200 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.buy_bench(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.buy_bench(), 3);
        assert_eq!(w.pockets.slot(0), Some((Item::Bench, 1)));
        assert_eq!(w.pockets.slot(1), None);
        assert!(!w.pockets.store_bench());
        assert!(!w.pockets.insert(Item::Bench, 1));
        assert!(w.enter_cottage());
        assert_eq!(w.place_bench(), 2);
        assert!(w.leave_cottage());
        assert_eq!(w.place_bench(), 3);
        assert_eq!(World::load(&w.save()).unwrap(), w);
        w.x = 16100;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.place_bench(), 3);
        assert_eq!(w.bench_location(), 1);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.place_bench(), 1);
        assert!(w.bench_at(16, 15));
        assert!(!w.bench_at(-1, 15));
        assert!(!w.bench_at(16, 32));
        assert!(!w.passable(16500, 15500));
        assert_eq!(w.pockets.slot(0), None);
        assert_eq!(World::load(&w.save()).unwrap(), w);
    }
    #[test]
    fn bench_can_be_picked_up_and_relocated_without_repeat_fee() {
        let mut w = World::new(42);
        w.sold_shells = 5;
        w.shells_gathered = 5;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_bench(), 1);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(w.place_bench(), 1);
        assert_eq!(w.context_hint(), 42);
        assert!(w.pockets.insert_shells(200));
        let before = w.clone();
        assert_eq!(w.pickup(), Pickup::Full);
        assert_eq!(w, before);
        for _ in 0..200 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.pickup(), Pickup::CollectedBench);
        assert_eq!(w.bench_location(), 1);
        assert_eq!(w.balance(), 0);
        w.x = 13500;
        w.z = 15250;
        w.facing = (0, -1);
        let before = w.clone();
        assert_eq!(w.place_bench(), 3);
        assert_eq!(w, before);
        w.x = 13500;
        w.z = 14250;
        assert!(w.enter_cottage());
        assert!(w.leave_cottage());
        assert!(w.passable(16500, 15500));
        assert_eq!(World::load(&w.save()).unwrap(), w);
        w.x = 16500;
        w.z = 15500;
        w.facing = (1, 0);
        let next = (15 * SIZE + 17) as u16 + 2;
        assert_eq!(w.place_bench(), 1);
        assert_eq!(w.bench_location(), next);
        assert_eq!(w.balance(), 0);
    }
    #[test]
    fn bench_rotation_wraps_and_persists_through_pickup() {
        let mut w = World::new(42);
        assert!(!w.rotate_bench());
        w.bench_location = (15 * SIZE + 16) as u16 + 2;
        w.sold_shells = 5;
        w.shells_gathered = 5;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        for rotation in [1, 2, 3, 0, 1] {
            assert!(w.rotate_bench());
            assert_eq!(w.bench_orientation(), rotation);
        }
        assert_eq!(World::load(&w.save()).unwrap(), w);
        assert_eq!(w.pickup(), Pickup::CollectedBench);
        assert!(!w.rotate_bench());
        assert_eq!(World::load(&w.save()).unwrap(), w);
        assert_eq!(w.place_bench(), 1);
        assert_eq!(w.bench_orientation(), 1);
        assert_eq!(w.balance(), 0);
    }
    #[test]
    fn walk_into_front_of_bench_sits_and_fresh_movement_stands() {
        let mut w = World::new(42);
        w.sold_shells = 5;
        w.shells_gathered = 5;
        w.bench_location = (15 * SIZE + 16) as u16 + 2;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert!(!w.stand_bench());
        w.try_sit_bench();
        assert!(w.bench_resting());
        assert_eq!(w.context_hint(), 43);
        assert_eq!(w.pickup(), Pickup::Nothing);
        let anchor = (w.x, w.z);
        w.step(0, -100, false);
        assert_eq!((w.x, w.z), anchor);
        w.step(0, 0, false);
        assert!(w.bench_resting());
        assert!(!World::load(&w.save()).unwrap().bench_resting());
        assert!(w.stand_bench());
        assert!(!w.bench_resting());
        w.try_sit_bench();
        w.step(0, 100, false);
        assert!(!w.bench_resting());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        for _ in 0..20 {
            w.step(0, -100, false);
        }
        assert!(w.bench_resting());
        w.stand_bench();
        w.path_mode = true;
        w.try_sit_bench();
        assert!(!w.bench_resting());
        w.path_mode = false;
        w.rod_equipped = true;
        w.try_sit_bench();
        assert!(!w.bench_resting());
        w.rod_equipped = false;
        w.facing = (0, 1);
        w.try_sit_bench();
        assert!(!w.bench_resting());
        w.bench_orientation = 2;
        w.facing = (0, -1);
        w.try_sit_bench();
        assert!(!w.bench_resting());
        w.x = 16500;
        w.z = 14250;
        w.facing = (0, 1);
        w.try_sit_bench();
        assert!(w.bench_resting());
    }
}
#[cfg(test)]
mod lantern_tests {
    use super::*;
    use crate::pockets::Item;
    #[test]
    fn crafted_lantern_is_atomic_and_relocatable() {
        assert_eq!(World::new(42).craft_lantern(), Craft::NotAtWorkbench);
        let mut w = crate::wood::tests::with_axe();
        assert_eq!(w.lantern_preview(), Craft::MissingMaterials);
        assert!(w.pockets.insert(Item::Wood, 4));
        w.wood_gathered = 4;
        assert_eq!(w.craft_lantern(), Craft::MissingMaterials);
        assert!(w.pockets.insert(Item::Stone, 2));
        w.stones_gathered += 2;
        assert!(w.pockets.insert_shells(160));
        assert_eq!(w.craft_lantern(), Craft::PocketsFull);
        for _ in 0..160 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.lantern_preview(), Craft::Built);
        assert_eq!(w.craft_lantern(), Craft::Built);
        assert_eq!(w.craft_lantern(), Craft::AlreadyOwned);
        assert_eq!(w.pockets.wood(), 1);
        assert_eq!(w.pockets.stones(), 1);
        assert_eq!(w.pockets.slot(4), Some((Item::Lantern, 1)));
        assert_eq!(w.pockets.slot(0), Some((Item::Shovel, 1)));
        assert!(!w.pockets.store_lantern());
        assert_eq!(w.pockets.total(), 5);
        assert!(!w.pockets.insert(Item::Lantern, 1));
        assert_eq!(World::load(&w.save()).unwrap(), w);
        assert!(w.enter_cottage());
        assert_eq!(w.place_lantern(), 2);
        assert!(w.leave_cottage());
        assert_eq!(w.place_lantern(), 3);
        w.x = 13500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.place_lantern(), 3);
        w.x = 16100;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.place_lantern(), 3);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.place_lantern(), 1);
        assert!(w.lantern_at(16, 15));
        assert!(!w.lantern_at(-1, 15));
        assert!(!w.lantern_at(16, 32));
        assert_eq!(w.context_hint(), 53);
        assert!(!w.lantern_lit());
        assert_eq!(w.toggle_lantern(), 1);
        assert!(w.lantern_lit());
        assert_eq!(World::load(&w.save()).unwrap(), w);
        assert_eq!(w.toggle_lantern(), 2);
        assert_eq!(w.toggle_lantern(), 1);

        assert_eq!(w.place_lantern(), 2);
        assert_eq!(World::load(&w.save()).unwrap(), w);
        assert!(w.pockets.insert_shells(160));
        assert_eq!(w.pickup(), Pickup::Full);
        for _ in 0..160 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.pickup(), Pickup::CollectedLantern);
        assert!(!w.lantern_lit());
        assert_eq!(w.toggle_lantern(), 0);
        assert_eq!(w.pockets.slot(4), Some((Item::Lantern, 1)));
        assert_eq!(World::load(&w.save()).unwrap(), w);
    }
}
