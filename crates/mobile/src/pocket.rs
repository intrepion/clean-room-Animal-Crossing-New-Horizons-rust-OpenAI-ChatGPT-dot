//! Portable packed inventory slots and stale-selection-safe activation.
use driftwillow_world::{
    World,
    pockets::{EXPANDED_SLOTS, Item},
};
pub const POCKET_COUNT: usize = EXPANDED_SLOTS;
fn packed(slot: Option<(Item, u16)>) -> u32 {
    slot.map_or(0, |(item, count)| ((count as u32) << 16) | item as u32)
}
pub fn snapshot(w: &World) -> [u32; POCKET_COUNT] {
    std::array::from_fn(|i| packed(w.pockets.slot(i)))
}
/// Coherent review: version, landscaping charges, retained fruit, potted growth, and 30 slots.
pub fn snack_review(w: &World) -> [u32; 34] {
    let mut out = [0u32; 34];
    out[..4].copy_from_slice(&[
        1,
        w.transplant_charges(),
        u32::from(w.pockets.fruit()),
        u32::from(w.potted_stage()),
    ]);
    out[4..].copy_from_slice(&snapshot(w));
    out
}
/// A different action from activating (planting) a fruit. Compare the reviewed slot and charges.
pub fn eat_reviewed(w: &mut World, index: usize, expected: u32, charges: u32) -> u32 {
    let Some((item, count)) = w.pockets.slot(index) else {
        return 0;
    };
    if item != Item::Sunpear
        || packed(Some((item, count))) != expected
        || w.transplant_charges() != charges
    {
        return 0;
    }
    w.eat_sunpear()
}
/// Reject a stale kind/count, empty slot, or out-of-range selection before dispatch.
/// Returns the original authoritative action status, zero for unsupported/stale selections.
pub fn activate(w: &mut World, index: usize, expected: u32) -> u32 {
    let Some((item, count)) = w.pockets.slot(index) else {
        return 0;
    };
    if packed(Some((item, count))) != expected {
        return 0;
    }
    match item {
        Item::Rod => w.toggle_rod(),
        Item::WateringCan => w.toggle_can(),
        Item::Shovel => w.toggle_shovel(),
        Item::Net => w.toggle_net(),
        Item::Axe => w.toggle_axe(),
        Item::Bench => w.place_bench(),
        Item::Lantern => w.place_lantern(),
        Item::Sunpear => w.plant_fruit(),
        Item::DawnBell => w.plant_flower(),
        Item::PottedSapling => w.replant_sapling(),
        Item::Copperwake => w.release_fish(20),
        _ => 0,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{Pickup, crafting::Craft};
    fn at_counter(w: &mut World) {
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
    }
    fn select(w: &World, item: Item) -> (usize, u32) {
        let slots = snapshot(w);
        let index = slots
            .iter()
            .position(|&packed| packed & 65535 == item as u32)
            .unwrap();
        (index, slots[index])
    }
    #[test]
    fn snack_review_rejects_stale_selection_and_keeps_planting_separate() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mature-transplant-tree.hex").trim(),
        )
        .unwrap();
        let (slot, word) = select(&w, Item::Sunpear);
        let (shovel, tool) = select(&w, Item::Shovel);
        let initial = w.save_hex();
        assert_eq!(snack_review(&w)[..4], [1, 0, 1, 0]);
        assert_eq!(eat_reviewed(&mut w, usize::MAX, word, 0), 0);
        assert_eq!(eat_reviewed(&mut w, shovel, tool, 0), 0);
        assert_eq!(eat_reviewed(&mut w, slot, word ^ 65536, 0), 0);
        assert_eq!(eat_reviewed(&mut w, slot, word, 1), 0);
        assert_eq!(w.save_hex(), initial);
        assert_eq!(eat_reviewed(&mut w, slot, word, 0), 1);
        assert_eq!(snack_review(&w)[..4], [1, 1, 0, 0]);
        assert_eq!(eat_reviewed(&mut w, slot, word, 0), 0);
        assert_eq!(activate(&mut w, shovel, tool), 1);
        assert_eq!(w.dig_action(), 13);
        assert_eq!(snack_review(&w)[..4], [1, 0, 0, 4]);
        let mut w = World::load_hex(&w.save_hex()).unwrap();
        let (tree, tree_word) = select(&w, Item::PottedSapling);
        assert_eq!(activate(&mut w, tree, tree_word), 1);
        assert_eq!(snack_review(&w)[..4], [1, 0, 0, 0]);
    }
    #[test]
    fn exact_stacks_and_stale_selection_guard() {
        let mut w = World::new(42);
        at_counter(&mut w);
        assert_eq!(snapshot(&w), [0; POCKET_COUNT]);
        assert_eq!(activate(&mut w, usize::MAX, 0), 0);
        assert!(w.pockets.insert(Item::Twig, 50));
        assert!(w.pockets.insert(Item::Stone, 10));
        for craft in [
            World::craft_rod,
            World::craft_can,
            World::craft_shovel,
            World::craft_net,
            World::craft_axe,
        ] {
            assert_eq!(craft(&mut w), Craft::Built);
        }
        for (item, code) in [
            (Item::Rod, 1),
            (Item::WateringCan, 2),
            (Item::Shovel, 3),
            (Item::Net, 4),
            (Item::Axe, 5),
        ] {
            let (i, expected) = select(&w, item);
            let before = w.clone();
            assert_eq!(activate(&mut w, i, expected ^ 65536), 0);
            assert_eq!(w, before);
            assert_eq!(activate(&mut w, i, expected), 1);
            assert_eq!(w.active_tool(), code);
            assert_eq!(activate(&mut w, i, expected), 2);
            assert_eq!(w.active_tool(), 0);
        }
        let (i, expected) = select(&w, Item::Twig);
        assert_eq!(activate(&mut w, i, expected), 0);
        for item in [Item::Sunpear, Item::DawnBell] {
            assert!(w.pockets.insert(item, 1));
            let (i, e) = select(&w, item);
            let mut copy = w.clone();
            let expected = if item == Item::Sunpear {
                copy.plant_fruit()
            } else {
                copy.plant_flower()
            };
            assert_eq!(activate(&mut w, i, e), expected);
            assert_eq!(w, copy);
        }
    }
    #[test]
    fn copperwake_release_uses_authoritative_shore_rule() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex").trim(),
        )
        .unwrap();
        let (i, e) = select(&w, Item::Copperwake);
        assert_eq!(activate(&mut w, i, e ^ 65536), 0);
        assert_eq!(activate(&mut w, i, e), 1);
        assert_eq!(w.pockets.copperwake(), 1);
        assert_eq!(w.copperwake_caught(), 2);
    }
    #[test]
    fn mobile_placement_uses_existing_persistence_and_consumption() {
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
            assert!(!matches!(w.pickup(), Pickup::Nothing | Pickup::Full));
            let (i, e) = select(&w, item);
            assert_eq!(activate(&mut w, i, e), 1);
            let save = w.save_hex();
            assert_eq!(activate(&mut w, i, e), 0);
            assert_eq!(w.save_hex(), save);
            assert_eq!(World::load_hex(&save).unwrap(), w);
        }
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw30-potted.hex").trim())
                .unwrap();
        let (i, e) = select(&w, Item::PottedSapling);
        assert_eq!(activate(&mut w, i, e), 1);
        assert_eq!(w.potted_stage(), 0);
    }
}
