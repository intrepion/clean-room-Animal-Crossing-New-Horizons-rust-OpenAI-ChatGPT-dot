//! One original craftable starter tool and a bounded recipe transaction.
use super::World;
pub const ROD_COST: u16 = 5;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Craft {
    Built,
    AlreadyOwned,
    MissingMaterials,
    NotAtWorkbench,
}
impl World {
    pub fn has_rod(&self) -> bool {
        self.pockets.has_rod()
    }
    /// A cottage workbench can make a simple twig fishing rod once.
    pub fn craft_rod(&mut self) -> Craft {
        if self.has_rod() {
            return Craft::AlreadyOwned;
        }
        if self.interact() != super::Action::House {
            return Craft::NotAtWorkbench;
        }
        if self.pockets.twigs() < ROD_COST {
            return Craft::MissingMaterials;
        }
        self.pockets.consume_twigs_for_rod(ROD_COST);
        Craft::Built
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feature, TILE};
    #[test]
    fn craft_recipe_transaction() {
        let mut w = World::new(42);
        assert_eq!(w.craft_rod(), Craft::NotAtWorkbench);
        // Adjacent to the cottage, facing its door.
        w.x = 13 * TILE + 500;
        w.z = 14 * TILE + 250;
        w.facing = (0, -1);
        assert_eq!(w.interact(), crate::Action::House);
        assert_eq!(w.craft_rod(), Craft::MissingMaterials);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            assert_eq!(w.cell(x, z).feature, Feature::Twig);
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), crate::Pickup::CollectedTwig);
        }
        w.x = 13 * TILE + 500;
        w.z = 14 * TILE + 250;
        w.facing = (0, -1);
        assert_eq!(w.craft_rod(), Craft::Built);
        assert!(w.has_rod());
        assert_eq!(w.pockets.twigs(), 0);
        assert_eq!(w.craft_rod(), Craft::AlreadyOwned);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
}
