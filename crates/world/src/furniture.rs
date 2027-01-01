//! One original purchasable cedar bench, with a compact persistent location.
use super::{Action, SIZE, TILE, World};
pub const BENCH_COST: u64 = 200;
impl World {
    /// 0 not owned, 1 in pockets, 2..=1025 placed at a tile.
    pub fn bench_location(&self) -> u16 {
        self.bench_location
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
    pub fn place_bench(&mut self) -> u32 {
        if self.bench_location != 1 || self.room.is_some() {
            return 2;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if !self.benchable_tile(x, z) {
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
}
