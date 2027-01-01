//! One original craftable starter tool and a bounded recipe transaction.
use super::World;
pub const ROD_COST: u16 = 5;
pub const CAN_COST: u16 = 3;
pub const SHOVEL_COST: u16 = 4;
pub const NET_COST: u16 = 5;
pub const AXE_TWIG_COST: u16 = 3;
pub const AXE_STONE_COST: u16 = 2;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Craft {
    Built,
    AlreadyOwned,
    MissingMaterials,
    NotAtWorkbench,
    PocketsFull,
}
impl Craft {
    /// Shared stable feedback for all platforms and ABI adapters.
    pub const fn code(self) -> u32 {
        match self {
            Self::Built => 1,
            Self::AlreadyOwned => 2,
            Self::MissingMaterials => 3,
            Self::NotAtWorkbench => 4,
            Self::PocketsFull => 5,
        }
    }
}
impl World {
    pub fn has_rod(&self) -> bool {
        self.pockets.has_rod()
    }
    /// A cottage workbench can make a simple twig fishing rod once.
    pub fn rod_preview(&self) -> Craft {
        if self.has_rod() {
            return Craft::AlreadyOwned;
        }
        if self.interact() != super::Action::House {
            return Craft::NotAtWorkbench;
        }
        if self.pockets.twigs() < ROD_COST {
            return Craft::MissingMaterials;
        }
        if self.pockets.rod_proposal(ROD_COST).is_none() {
            return Craft::PocketsFull;
        }
        Craft::Built
    }
    pub fn craft_rod(&mut self) -> Craft {
        let status = self.rod_preview();
        if status == Craft::Built {
            let built = self.pockets.consume_twigs_for_rod(ROD_COST);
            debug_assert!(built);
        }
        status
    }
    fn can_plan(&self) -> Result<super::pockets::Pockets, Craft> {
        if self.pockets.has_can() {
            return Err(Craft::AlreadyOwned);
        }
        if self.interact() != super::Action::House {
            return Err(Craft::NotAtWorkbench);
        }
        if self.pockets.twigs() < CAN_COST {
            return Err(Craft::MissingMaterials);
        }
        self.pockets
            .tool_proposal(super::pockets::Item::WateringCan, CAN_COST)
            .ok_or(Craft::PocketsFull)
    }
    pub fn can_preview(&self) -> Craft {
        self.can_plan().err().unwrap_or(Craft::Built)
    }
    pub fn craft_can(&mut self) -> Craft {
        match self.can_plan() {
            Ok(proposed) => {
                self.pockets = proposed;
                Craft::Built
            }
            Err(status) => status,
        }
    }
    pub fn has_shovel(&self) -> bool {
        self.pockets.has_shovel()
    }
    fn shovel_plan(&self) -> Result<super::pockets::Pockets, Craft> {
        if self.has_shovel() {
            return Err(Craft::AlreadyOwned);
        }
        if self.interact() != super::Action::House {
            return Err(Craft::NotAtWorkbench);
        }
        if self.pockets.twigs() < SHOVEL_COST {
            return Err(Craft::MissingMaterials);
        }
        self.pockets
            .tool_proposal(super::pockets::Item::Shovel, SHOVEL_COST)
            .ok_or(Craft::PocketsFull)
    }
    pub fn shovel_preview(&self) -> Craft {
        self.shovel_plan().err().unwrap_or(Craft::Built)
    }
    pub fn craft_shovel(&mut self) -> Craft {
        match self.shovel_plan() {
            Ok(proposed) => {
                self.pockets = proposed;
                Craft::Built
            }
            Err(status) => status,
        }
    }
    pub fn has_net(&self) -> bool {
        self.pockets.has_net()
    }
    fn net_plan(&self) -> Result<super::pockets::Pockets, Craft> {
        if self.has_net() {
            return Err(Craft::AlreadyOwned);
        }
        if self.interact() != super::Action::House {
            return Err(Craft::NotAtWorkbench);
        }
        if self.pockets.twigs() < NET_COST {
            return Err(Craft::MissingMaterials);
        }
        self.pockets
            .tool_proposal(super::pockets::Item::Net, NET_COST)
            .ok_or(Craft::PocketsFull)
    }
    pub fn net_preview(&self) -> Craft {
        self.net_plan().err().unwrap_or(Craft::Built)
    }
    pub fn craft_net(&mut self) -> Craft {
        match self.net_plan() {
            Ok(p) => {
                self.pockets = p;
                Craft::Built
            }
            Err(s) => s,
        }
    }
    pub fn has_axe(&self) -> bool {
        self.pockets.has_axe()
    }
    pub fn axe_preview(&self) -> Craft {
        if self.has_axe() {
            return Craft::AlreadyOwned;
        }
        if self.interact() != super::Action::House {
            return Craft::NotAtWorkbench;
        }
        if self.pockets.twigs() < AXE_TWIG_COST || self.pockets.stones() < AXE_STONE_COST {
            return Craft::MissingMaterials;
        }
        if self
            .pockets
            .axe_proposal(AXE_TWIG_COST, AXE_STONE_COST)
            .is_none()
        {
            return Craft::PocketsFull;
        }
        Craft::Built
    }
    pub fn craft_axe(&mut self) -> Craft {
        let status = self.axe_preview();
        if status == Craft::Built {
            self.pockets = self
                .pockets
                .axe_proposal(AXE_TWIG_COST, AXE_STONE_COST)
                .expect("validated recipe");
        }
        status
    }
    /// Stable control codes: 0 hands, 1 rod, 2 watering can, 3 shovel, 4 net.
    pub fn active_tool(&self) -> u32 {
        if self.equipped() {
            1
        } else if self.can_equipped() {
            2
        } else if self.shovel_equipped() {
            3
        } else if self.net_equipped() {
            4
        } else if self.axe_equipped() {
            5
        } else {
            0
        }
    }
    /// Cycle through owned tools (including empty hands), with wraparound.
    /// An indoor or neutral request never changes the current equipment.
    pub fn cycle_tool(&mut self, direction: i32) -> u32 {
        let current = self.active_tool();
        if direction == 0 || self.room().is_some() {
            return current;
        }
        let available = [
            true,
            self.has_rod(),
            self.has_can(),
            self.has_shovel(),
            self.has_net(),
            self.has_axe(),
        ];
        let mut next = current as i32;
        for _ in 0..6 {
            next = (next + direction.signum()).rem_euclid(6);
            if available[next as usize] {
                break;
            }
        }
        self.stand_bench();
        self.path_mode = false;
        self.rod_equipped = next == 1;
        self.can_equipped = next == 2;
        self.shovel_equipped = next == 3;
        self.net_equipped = next == 4;
        self.axe_equipped = next == 5;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        next as u32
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

    #[test]
    fn full_workbench_recipe_preview_and_atomic_result() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.pockets.insert_shells(190);
        w.pockets.insert(crate::pockets::Item::Twig, 6);
        let before = w.clone();
        assert_eq!(w.rod_preview(), Craft::PocketsFull);
        assert_eq!(w.craft_rod(), Craft::PocketsFull);
        assert_eq!(w, before);
    }

    #[test]
    fn can_recipe_requires_location_materials_and_destination_slot() {
        let mut w = World::new(42);
        assert_eq!(w.craft_can(), Craft::NotAtWorkbench);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.can_preview(), Craft::MissingMaterials);
        w.pockets.insert_shells(190);
        w.pockets.insert(crate::pockets::Item::Twig, 4);
        assert_eq!(w.craft_can(), Craft::PocketsFull);
        assert_eq!(w.pockets.twigs(), 4);
        for _ in 0..10 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.can_preview(), Craft::Built);
        assert_eq!(w.craft_can(), Craft::Built);
        assert_eq!(w.pockets.twigs(), 1);
        assert_eq!(w.craft_can(), Craft::AlreadyOwned);
    }

    #[test]
    fn net_recipe_is_atomic_and_cycles() {
        let mut w = World::new(42);
        assert_eq!(w.craft_net(), Craft::NotAtWorkbench);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.net_preview(), Craft::MissingMaterials);
        w.pockets.insert_shells(190);
        w.pockets.insert(crate::pockets::Item::Twig, 6);
        let before = w.clone();
        assert_eq!(w.craft_net(), Craft::PocketsFull);
        assert_eq!(w, before);
        for _ in 0..10 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.net_preview(), Craft::Built);
        assert_eq!(w.craft_net(), Craft::Built);
        assert_eq!(w.craft_net(), Craft::AlreadyOwned);
        assert_eq!(w.cycle_tool(-1), 4);
        assert_eq!(w.active_tool(), 4);
        assert_eq!(w.cycle_tool(1), 0);
    }
    #[test]
    fn shovel_recipe_and_capacity_are_atomic() {
        let mut w = World::new(42);
        assert_eq!(w.craft_shovel(), Craft::NotAtWorkbench);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.shovel_preview(), Craft::MissingMaterials);
        w.pockets.insert_shells(190);
        w.pockets.insert(crate::pockets::Item::Twig, 5);
        let before = w.clone();
        assert_eq!(w.craft_shovel(), Craft::PocketsFull);
        assert_eq!(w, before);
        for _ in 0..10 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.shovel_preview(), Craft::Built);
        assert_eq!(w.craft_shovel(), Craft::Built);
        assert_eq!(w.craft_shovel(), Craft::AlreadyOwned);
        assert_eq!(w.cycle_tool(-1), 3);
        assert_eq!(w.active_tool(), 3);
        assert_eq!(w.cycle_tool(1), 0);
    }
    #[test]
    fn tool_cycle_skips_missing_items_wraps_and_cancels_cast() {
        let mut w = World::new(42);
        assert_eq!(w.cycle_tool(1), 0);
        assert_eq!(w.cycle_tool(0), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.pockets.insert(crate::pockets::Item::Twig, 8);
        w.craft_can();
        assert_eq!(w.cycle_tool(1), 2);
        assert_eq!(w.cycle_tool(1), 0);
        w.craft_rod();
        assert_eq!(w.cycle_tool(1), 1);
        w.fishing = crate::fishing::Fishing::Waiting {
            x: 0,
            z: 0,
            bite: 10,
            species: crate::pockets::Item::Fish,
        };
        assert_eq!(w.cycle_tool(1), 2);
        assert_eq!(w.fishing(), crate::fishing::Fishing::Idle);
        assert_eq!(w.cycle_tool(1), 0);
        assert_eq!(w.cycle_tool(-1), 2);
        assert_eq!(w.cycle_tool(-1), 1);
        assert_eq!(w.cycle_tool(-1), 0);
        assert!(w.enter_cottage());
        assert_eq!(w.cycle_tool(1), 0);
    }
}
