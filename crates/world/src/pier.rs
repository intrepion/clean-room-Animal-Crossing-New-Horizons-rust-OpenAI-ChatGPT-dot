//! Original compact island infrastructure: a fixed two-tile Northlight pier.
use super::{Action, World};
pub const NORTHLIGHT_COST: u64 = 240;
pub const NORTHLIGHT_TILES: [(i32, i32); 2] = [(15, 0), (16, 0)];
impl World {
    pub fn north_pier(&self) -> bool {
        self.north_pier
    }
    pub fn pier_at(&self, x: i32, z: i32) -> bool {
        self.north_pier && NORTHLIGHT_TILES.contains(&(x, z))
    }
    /// 1 ready, 2 not at the counter, 3 already built, 4 insufficient coins.
    pub fn pier_preview(&self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.north_pier {
            return 3;
        }
        if self.balance() < NORTHLIGHT_COST {
            return 4;
        }
        1
    }
    pub fn build_pier(&mut self) -> u32 {
        let review = self.pier_preview();
        if review == 1 {
            self.north_pier = true;
        }
        review
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feature, Ground, Pickup, calendar::CivilTime, economy::Sale};
    #[test]
    fn northlight_pier_requires_earned_coins_and_is_walkable_without_creating_shells() {
        let mut w = World::new(42);
        assert_eq!(w.build_pier(), 2);
        assert!(!w.pier_at(15, 0));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.build_pier(), 4);
        w.refresh_day(CivilTime::new(2027, 1, 1, 12, 0).unwrap());
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == Feature::Shell && w.balance() < NORTHLIGHT_COST {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), Pickup::Collected);
                    w.x = 13500;
                    w.z = 14250;
                    w.facing = (0, -1);
                    assert_eq!(w.sell_shell(), Sale::Sold);
                }
            }
        }
        let before = w.save_hex();
        let cash = w.balance();
        assert_eq!(w.pier_preview(), 1);
        assert_eq!(w.save_hex(), before);
        assert_eq!(w.build_pier(), 1);
        assert_eq!(w.balance(), cash - NORTHLIGHT_COST);
        assert_eq!(w.build_pier(), 3);
        for (x, z) in NORTHLIGHT_TILES {
            assert_eq!(w.cell(x, z).ground, Ground::Pier);
            assert_eq!(w.cell(x, z).feature, Feature::Empty);
            assert!(w.passable(x * 1000 + 500, z * 1000 + 500));
        }
        assert!(!w.pier_at(14, 0));
        assert!(!w.passable(14500, 500));
        w.x = 15500;
        w.z = 1500;
        w.facing = (0, -1);
        for _ in 0..10 {
            w.step(0, -100, true);
        }
        assert_eq!((w.x, w.z), (15500, 500));
        assert_eq!(w.pickup(), Pickup::Nothing);
        assert!(w.shore_target().is_some());
        assert_eq!(World::load(&w.save()).unwrap(), w);
        for _ in 0..10 {
            w.step(0, 100, true);
        }
        assert_eq!(w.z, 1500);
        w.refresh_day(CivilTime::new(2027, 1, 2, 12, 0).unwrap());
        assert!(w.north_pier());
        assert_eq!(w.cell(15, 0).feature, Feature::Empty);
    }
}
