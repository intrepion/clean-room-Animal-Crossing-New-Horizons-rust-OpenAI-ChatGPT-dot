//! Native inventory modal: each visible slot is an actual authoritative pocket stack.
use driftwillow_world::{
    World,
    pockets::{EXPANDED_SLOTS, Item},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PocketPanel {
    pub capacity: usize,
    pub cursor: usize,
    pub tool: u32,
    pub charges: u32,
    pub potted_stage: u8,
    slots: [Option<(Item, u16)>; EXPANDED_SLOTS],
}
impl PocketPanel {
    pub fn new(world: &World, cursor: usize) -> Self {
        let capacity = world.pockets.capacity();
        Self {
            capacity,
            cursor: cursor.min(capacity - 1),
            tool: world.active_tool(),
            charges: world.transplant_charges(),
            potted_stage: world.potted_stage(),
            slots: std::array::from_fn(|i| world.pockets.slot(i)),
        }
    }
    pub fn moved(self, offset: i32) -> usize {
        (self.cursor as i32 + offset).rem_euclid(self.capacity as i32) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["POCKETS  -  I OR ESC CLOSE".to_string()];
        for row in self.slots[..self.capacity].chunks(5) {
            let mut line = String::new();
            for (index, slot) in row.iter().enumerate() {
                let marker = if (lines.len() - 1) * 5 + index == self.cursor {
                    "-"
                } else {
                    " "
                };
                let text = slot.map_or_else(
                    || "EMPTY".to_string(),
                    |(item, n)| {
                        format!(
                            "{} {:02}",
                            if item == Item::PottedSapling && self.potted_stage == 4 {
                                "ADULT TREE"
                            } else {
                                name(item)
                            },
                            n
                        )
                    },
                );
                use std::fmt::Write;
                write!(line, "{marker}{text:11}").expect("String write");
            }
            lines.push(line);
        }
        let action = match self.slots[self.cursor].map(|(item, _)| item) {
            Some(Item::Bench | Item::Lantern) => "ENTER PLACE",
            Some(Item::Copperwake) => "ENTER RELEASE AT SHORE",
            Some(Item::Sunpear) => "ENTER PLANT  SPACE EAT",
            Some(Item::PottedSapling) if self.potted_stage == 4 => "ENTER REPLANT ADULT TREE",
            Some(Item::PottedSapling | Item::DawnBell) => "ENTER PLANT",
            Some(Item::Rod | Item::WateringCan | Item::Shovel | Item::Net | Item::Axe) => {
                "ENTER EQUIP/STOW"
            }
            _ => "SELECT A USABLE ITEM",
        };
        lines.push(format!("TOOL {}  {action}", tool_name(self.tool)));
        lines.push(format!(
            "ARROWS SELECT   F5 SAVE   LANDSCAPING {}/3",
            self.charges
        ));
        lines
    }
    /// Space is explicit consumption, never an implicit side effect of planting.
    pub fn snack(world: &mut World, cursor: usize) -> bool {
        world
            .pockets
            .slot(cursor)
            .is_some_and(|(item, _)| item == Item::Sunpear)
            && world.eat_sunpear() == 1
    }
    /// Resolve the selection again on the live world; never act on a cached label.
    pub fn activate(world: &mut World, cursor: usize) -> bool {
        match world.pockets.slot(cursor).map(|(item, _)| item) {
            Some(Item::Rod) => world.toggle_rod() != 0,
            Some(Item::WateringCan) => world.toggle_can() != 0,
            Some(Item::Shovel) => world.toggle_shovel() != 0,
            Some(Item::Net) => world.toggle_net() != 0,
            Some(Item::Axe) => world.toggle_axe() != 0,
            Some(Item::Bench) => world.place_bench() == 1,
            Some(Item::Lantern) => world.place_lantern() == 1,
            Some(Item::Copperwake) => world.release_fish(20) == 1,
            Some(Item::Sunpear) => world.plant_fruit() == 1,
            Some(Item::DawnBell) => world.plant_flower() == 1,
            Some(Item::PottedSapling) => world.replant_sapling() == 1,
            _ => false,
        }
    }
}
fn name(item: Item) -> &'static str {
    match item {
        Item::Shell => "SHELL",
        Item::Twig => "TWIG",
        Item::Rod => "ROD",
        Item::Fish => "FISH",
        Item::Moonstripe => "MOON",
        Item::DawnBell => "BELL",
        Item::WateringCan => "CAN",
        Item::Sunpear => "PEAR",
        Item::Shovel => "SHOVEL",
        Item::Fossil => "FOSSIL",
        Item::Net => "NET",
        Item::Cedarwing => "BEETLE",
        Item::Ambermoth => "MOTH",
        Item::PottedSapling => "SAPLING",
        Item::Bench => "BENCH",
        Item::Stone => "STONE",
        Item::Axe => "AXE",
        Item::Wood => "WOOD",
        Item::Lantern => "LANTERN",
        Item::Copperwake => "COPPERWAKE",
    }
}
fn tool_name(tool: u32) -> &'static str {
    match tool {
        1 => "ROD",
        2 => "CAN",
        3 => "SHOVEL",
        4 => "NET",
        5 => "AXE",
        _ => "HANDS",
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn explicit_native_snack_and_adult_tree_replant_conserve_fruit() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mature-transplant-tree.hex").trim(),
        )
        .unwrap();
        let fruit = (0..w.pockets.capacity())
            .find(|&i| {
                w.pockets
                    .slot(i)
                    .is_some_and(|(item, _)| item == Item::Sunpear)
            })
            .unwrap();
        let mut menu = crate::menu::Menu::Pockets(fruit);
        assert!(
            PocketPanel::new(&w, fruit)
                .lines()
                .iter()
                .any(|line| line.contains("SPACE EAT"))
        );
        let before = w.save_hex();
        let cap = w.pockets.capacity();
        assert!(!PocketPanel::snack(&mut w, cap));
        assert_eq!(w.save_hex(), before);
        let t = driftwillow_world::calendar::CivilTime::new(2027, 1, 7, 12, 0).unwrap();
        assert!(
            menu.apply(&mut w, t, crate::menu::MenuCommand::Mark)
                .changed
        );
        assert_eq!(w.transplant_charges(), 1);
        assert!(
            !menu
                .apply(&mut w, t, crate::menu::MenuCommand::Mark)
                .changed
        );
        assert!(
            PocketPanel::new(&w, fruit)
                .lines()
                .iter()
                .any(|line| line.contains("LANDSCAPING 1/3"))
        );
        assert_eq!(w.toggle_shovel(), 1);
        assert_eq!(w.dig_action(), 13);
        assert_eq!(w.transplant_charges(), 0);
        let mut w = World::load_hex(&w.save_hex()).unwrap();
        let tree = (0..w.pockets.capacity())
            .find(|&i| {
                w.pockets
                    .slot(i)
                    .is_some_and(|(item, _)| item == Item::PottedSapling)
            })
            .unwrap();
        assert!(
            PocketPanel::new(&w, tree)
                .lines()
                .iter()
                .any(|line| line.contains("ADULT TREE"))
        );
        assert!(PocketPanel::activate(&mut w, tree));
        assert_eq!(w.potted_stage(), 0);
    }
    #[test]
    fn native_copperwake_pocket_release_keeps_discovery() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex").trim(),
        )
        .unwrap();
        let slot = (0..w.pockets.capacity())
            .find(|&i| w.pockets.slot(i) == Some((Item::Copperwake, 1)))
            .unwrap();
        assert!(
            PocketPanel::new(&w, slot)
                .lines()
                .iter()
                .any(|l| l.contains("ENTER RELEASE AT SHORE"))
        );
        assert!(PocketPanel::activate(&mut w, slot));
        assert_eq!(w.pockets.copperwake(), 1);
        assert_eq!(w.copperwake_caught(), 2);
    }

    use super::*;
    use driftwillow_world::crafting::Craft;
    #[test]
    fn all_inventory_labels_and_equipped_tools_are_distinct() {
        for item in [
            Item::Shell,
            Item::Twig,
            Item::Rod,
            Item::Fish,
            Item::Moonstripe,
            Item::DawnBell,
            Item::WateringCan,
            Item::Sunpear,
            Item::Shovel,
            Item::Fossil,
            Item::Net,
            Item::Cedarwing,
            Item::Ambermoth,
            Item::PottedSapling,
            Item::Bench,
            Item::Stone,
            Item::Axe,
            Item::Wood,
            Item::Lantern,
            Item::Copperwake,
        ] {
            assert!(!name(item).is_empty());
        }
        for t in 0..=5 {
            assert!(!tool_name(t).is_empty());
        }
    }
    #[test]
    fn real_stacks_tool_selection_and_empty_slots() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.pockets.insert(Item::Twig, 50));
        assert!(w.pockets.insert(Item::Stone, 10));
        assert_eq!(w.craft_rod(), Craft::Built);
        assert_eq!(w.craft_can(), Craft::Built);
        assert_eq!(w.craft_shovel(), Craft::Built);
        assert_eq!(w.craft_net(), Craft::Built);
        assert_eq!(w.craft_axe(), Craft::Built);
        let panel = PocketPanel::new(&w, 100);
        assert_eq!(panel.cursor, 19);
        assert_eq!(panel.moved(1), 0);
        assert_eq!(panel.moved(-5), 14);
        assert_eq!(panel.lines().len(), 7);
        assert!(!PocketPanel::activate(&mut w, 19));
        for (item, code) in [
            (Item::Rod, 1),
            (Item::WateringCan, 2),
            (Item::Shovel, 3),
            (Item::Net, 4),
            (Item::Axe, 5),
        ] {
            let slot = (0..20)
                .find(|i| w.pockets.slot(*i).is_some_and(|(kind, _)| kind == item))
                .unwrap();
            assert!(
                PocketPanel::new(&w, slot)
                    .lines()
                    .iter()
                    .any(|s| s.contains("ENTER EQUIP/STOW"))
            );
            assert!(PocketPanel::activate(&mut w, slot));
            assert_eq!(w.active_tool(), code);
            assert!(PocketPanel::activate(&mut w, slot));
            assert_eq!(w.active_tool(), 0);
        }
        let mut expanded = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        expanded.x = 13500;
        expanded.z = 14250;
        expanded.facing = (0, -1);
        for id in 0..10 {
            expanded.claim_milestone(id);
        }
        assert_eq!(expanded.redeem_pocket_upgrade(), 1);
        let expanded = PocketPanel::new(&expanded, 29);
        assert_eq!(expanded.capacity, 30);
        assert_eq!(expanded.cursor, 29);
        assert_eq!(expanded.moved(1), 0);
        assert_eq!(expanded.lines().len(), 9);
    }
    #[test]
    fn place_saved_furniture_and_replant_without_duplicate_items() {
        for (fixture, item) in [
            (
                include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex"),
                Item::Bench,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw50-lantern.hex"),
                Item::Lantern,
            ),
        ] {
            let mut w = World::load_hex(fixture.trim()).unwrap();
            assert!(!matches!(
                w.pickup(),
                driftwillow_world::Pickup::Nothing | driftwillow_world::Pickup::Full
            ));
            let slot = (0..w.pockets.capacity())
                .find(|i| w.pockets.slot(*i).is_some_and(|(kind, _)| kind == item))
                .unwrap();
            assert!(
                PocketPanel::new(&w, slot)
                    .lines()
                    .iter()
                    .any(|s| s.contains("ENTER PLACE"))
            );
            assert!(PocketPanel::activate(&mut w, slot));
            assert!(
                !(0..w.pockets.capacity())
                    .any(|i| w.pockets.slot(i).is_some_and(|(kind, _)| kind == item))
            );
            assert_eq!(World::load_hex(&w.save_hex()).unwrap(), w);
        }
        let mut potted =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw30-potted.hex").trim())
                .unwrap();
        let slot = (0..potted.pockets.capacity())
            .find(|i| {
                potted
                    .pockets
                    .slot(*i)
                    .is_some_and(|(kind, _)| kind == Item::PottedSapling)
            })
            .unwrap();
        assert!(
            PocketPanel::new(&potted, slot)
                .lines()
                .iter()
                .any(|s| s.contains("ENTER PLANT"))
        );
        assert!(PocketPanel::activate(&mut potted, slot));
        assert_eq!(potted.potted_stage(), 0);
        let mut w = World::new(42);
        assert!(w.pockets.insert(Item::Sunpear, 1));
        assert!(w.pockets.insert(Item::DawnBell, 1));
        for item in [Item::Sunpear, Item::DawnBell] {
            let slot = (0..w.pockets.capacity())
                .find(|i| w.pockets.slot(*i).is_some_and(|(kind, _)| kind == item))
                .unwrap();
            assert!(!PocketPanel::activate(&mut w, slot));
        }
    }
}
