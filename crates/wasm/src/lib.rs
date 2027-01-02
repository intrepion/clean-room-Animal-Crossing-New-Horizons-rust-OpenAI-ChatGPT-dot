use driftwillow_world::{Action, World, crafting::Craft};
use std::cell::RefCell;
thread_local! { static WORLD: RefCell<World> = RefCell::new(World::new(42)); }
#[unsafe(no_mangle)]
pub extern "C" fn reset(seed: u32) {
    WORLD.with(|w| *w.borrow_mut() = World::new(seed));
}
#[unsafe(no_mangle)]
pub extern "C" fn step(dx: i32, dz: i32, run: u32) {
    WORLD.with(|w| w.borrow_mut().step(dx, dz, run != 0));
}
#[unsafe(no_mangle)]
pub extern "C" fn inside() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().room().is_some()))
}
#[unsafe(no_mangle)]
pub extern "C" fn enter_cottage() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().enter_cottage()))
}
#[unsafe(no_mangle)]
pub extern "C" fn leave_cottage() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().leave_cottage()))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_x() -> i32 {
    WORLD.with(|w| w.borrow().room().map_or(0, |r| r.x))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_z() -> i32 {
    WORLD.with(|w| w.borrow().room().map_or(0, |r| r.z))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_fx() -> i32 {
    WORLD.with(|w| w.borrow().room().map_or(0, |r| r.facing.0))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_fz() -> i32 {
    WORLD.with(|w| w.borrow().room().map_or(0, |r| r.facing.1))
}
#[unsafe(no_mangle)]
pub extern "C" fn transplant_charges() -> u32 {
    WORLD.with(|w| w.borrow().transplant_charges())
}
#[unsafe(no_mangle)]
pub extern "C" fn eat_sunpear() -> u32 {
    WORLD.with(|w| w.borrow_mut().eat_sunpear())
}
#[unsafe(no_mangle)]
pub extern "C" fn upgraded_chest_color(index: u32) -> u32 {
    driftwillow_world::storage::UPGRADED_CHEST_PALETTE
        .get(index as usize)
        .copied()
        .unwrap_or(u32::MAX)
}
#[unsafe(no_mangle)]
pub extern "C" fn storage_capacity() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().storage_capacity()))
}
#[unsafe(no_mangle)]
pub extern "C" fn redeem_storage_upgrade() -> u32 {
    WORLD.with(|w| w.borrow_mut().redeem_storage_upgrade())
}
#[unsafe(no_mangle)]
pub extern "C" fn storage_max_transfer(kind: u32, deposit: u32) -> u32 {
    if deposit > 1 {
        return 0;
    }
    WORLD.with(|w| w.borrow().storage_max_transfer(kind, deposit == 1))
}
#[unsafe(no_mangle)]
pub extern "C" fn storage_preview(kind: u32, count: u32, deposit: u32) -> u32 {
    if deposit > 1 {
        return 3;
    }
    WORLD.with(|w| w.borrow().storage_preview(kind, count, deposit == 1))
}
#[unsafe(no_mangle)]
pub extern "C" fn stored_material(kind: u32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().stored_material(kind)))
}
#[unsafe(no_mangle)]
pub extern "C" fn storage_transfer(kind: u32, count: u32, deposit: u32) -> u32 {
    if deposit > 1 {
        return 3;
    }
    WORLD.with(|w| w.borrow_mut().storage_transfer(kind, count, deposit == 1))
}
#[unsafe(no_mangle)]
pub extern "C" fn window_seat() -> u32 {
    WORLD.with(|w| w.borrow().window_seat())
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_window_seat() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_window_seat())
}
#[unsafe(no_mangle)]
pub extern "C" fn window_seat_preview(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow().window_seat_preview(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn change_window_seat(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_window_seat(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn side_table() -> u32 {
    WORLD.with(|w| w.borrow().side_table())
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_side_table() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_side_table())
}
#[unsafe(no_mangle)]
pub extern "C" fn side_table_preview(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow().side_table_preview(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn change_side_table(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_side_table(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn rug_pose() -> u32 {
    WORLD.with(|w| w.borrow().rug_pose())
}
/// Visible placement as its packed 2..129 code, 0 when hidden.
#[unsafe(no_mangle)]
pub extern "C" fn rug_visible_pose() -> u32 {
    WORLD.with(|w| {
        w.borrow()
            .rug_placement()
            .and_then(|p| p.packed())
            .unwrap_or(0)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn rug_pose_preview(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow().rug_pose_preview(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn change_rug_pose(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_rug_pose(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn woven_rug() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().woven_rug()))
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_woven_rug() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_woven_rug())
}
#[unsafe(no_mangle)]
pub extern "C" fn change_woven_rug(expected: u32, design: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_woven_rug(expected, design))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_decor() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().room_decor()))
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_decor() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_decor())
}
#[unsafe(no_mangle)]
pub extern "C" fn cycle_room_decor() -> u32 {
    WORLD.with(|w| w.borrow_mut().cycle_room_decor())
}
#[unsafe(no_mangle)]
pub extern "C" fn fence_owned() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().fence_owned()))
}
#[unsafe(no_mangle)]
pub extern "C" fn fence_stock() -> u32 {
    WORLD.with(|w| w.borrow().fence_stock())
}
#[unsafe(no_mangle)]
pub extern "C" fn fence_style_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().fence_style_at(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_fence_kit() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_fence_kit())
}
#[unsafe(no_mangle)]
pub extern "C" fn fence_target() -> u32 {
    WORLD.with(|w| w.borrow().fence_target())
}
#[unsafe(no_mangle)]
pub extern "C" fn fence_preview(target: u32, expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow().fence_preview(target, expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn change_fence(target: u32, expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_fence(target, expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn roof_finish() -> u32 {
    WORLD.with(|w| w.borrow().roof_finish())
}
#[unsafe(no_mangle)]
pub extern "C" fn change_roof_finish(expected: u32, design: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_roof_finish(expected, design))
}
#[unsafe(no_mangle)]
pub extern "C" fn cottage_expanded() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().cottage_expanded()))
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_cottage_expansion() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_cottage_expansion())
}
#[unsafe(no_mangle)]
pub extern "C" fn room_width() -> i32 {
    WORLD.with(|w| w.borrow().room_size().0)
}
#[unsafe(no_mangle)]
pub extern "C" fn room_depth() -> i32 {
    WORLD.with(|w| w.borrow().room_size().1)
}
#[unsafe(no_mangle)]
pub extern "C" fn cottage_layout() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().cottage_layout()))
}
#[unsafe(no_mangle)]
pub extern "C" fn arrange_cottage(layout: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().arrange_cottage(layout))
}
#[unsafe(no_mangle)]
pub extern "C" fn use_furniture() -> u32 {
    WORLD.with(|w| w.borrow_mut().use_furniture())
}
#[unsafe(no_mangle)]
pub extern "C" fn room_resting() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().room().is_some_and(|r| r.resting)))
}
#[unsafe(no_mangle)]
pub extern "C" fn room_furniture(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().cottage_furniture(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn x() -> i32 {
    WORLD.with(|w| w.borrow().x)
}
#[unsafe(no_mangle)]
pub extern "C" fn z() -> i32 {
    WORLD.with(|w| w.borrow().z)
}
#[unsafe(no_mangle)]
pub extern "C" fn facing_x() -> i32 {
    WORLD.with(|w| w.borrow().facing.0)
}
#[unsafe(no_mangle)]
pub extern "C" fn facing_z() -> i32 {
    WORLD.with(|w| w.borrow().facing.1)
}
#[unsafe(no_mangle)]
pub extern "C" fn shells() -> u32 {
    WORLD.with(|w| w.borrow().shells())
}
#[unsafe(no_mangle)]
pub extern "C" fn cell(x: i32, z: i32) -> i32 {
    WORLD.with(|w| {
        let c = w.borrow().cell(x, z);
        c.ground as i32 + 8 * c.feature as i32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn context_hint() -> u32 {
    WORLD.with(|w| w.borrow().context_hint())
}
#[unsafe(no_mangle)]
pub extern "C" fn interact() -> u32 {
    WORLD.with(|w| match w.borrow().interact() {
        Action::Nothing => 0,
        Action::LooseShell => 1,
        Action::Tree => 2,
        Action::Stone => 3,
        Action::House => 4,
        Action::LooseTwig => 5,
        Action::Resident => 6,
        Action::Garden => 7,
        Action::Sapling => 8,
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn flowers_gathered() -> u32 {
    WORLD.with(|w| w.borrow().flowers_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn fruit_gathered() -> u32 {
    WORLD.with(|w| w.borrow().fruit_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn custom_bed_count() -> u32 {
    WORLD.with(|w| w.borrow().custom_bed_count())
}
#[unsafe(no_mangle)]
pub extern "C" fn flowers_planted() -> u32 {
    WORLD.with(|w| w.borrow().flowers_planted())
}
#[unsafe(no_mangle)]
pub extern "C" fn flower_plant_preview() -> u32 {
    WORLD.with(|w| w.borrow().flower_plant_preview())
}
#[unsafe(no_mangle)]
pub extern "C" fn plant_flower() -> u32 {
    WORLD.with(|w| w.borrow_mut().plant_flower())
}
#[unsafe(no_mangle)]
pub extern "C" fn flower_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.flowers()))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_flower() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_flower() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn potted_stage() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().potted_stage()))
}
#[unsafe(no_mangle)]
pub extern "C" fn replant_sapling() -> u32 {
    WORLD.with(|w| w.borrow_mut().replant_sapling())
}
#[unsafe(no_mangle)]
pub extern "C" fn orchard_stage(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().orchard_stage(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn fruit_planted() -> u32 {
    WORLD.with(|w| w.borrow().fruit_planted())
}
#[unsafe(no_mangle)]
pub extern "C" fn plant_preview() -> u32 {
    WORLD.with(|w| w.borrow().plant_preview())
}
#[unsafe(no_mangle)]
pub extern "C" fn plant_fruit() -> u32 {
    WORLD.with(|w| w.borrow_mut().plant_fruit())
}
#[unsafe(no_mangle)]
pub extern "C" fn fruit_status(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().fruit_status(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_fruit() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_fruit() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn gift_alder_fruit() -> u32 {
    WORLD.with(|w| w.borrow_mut().gift_alder_fruit())
}
#[unsafe(no_mangle)]
pub extern "C" fn fruit_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.fruit()))
}
#[unsafe(no_mangle)]
pub extern "C" fn tree_drop(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().tree_drop(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn shake_tree() -> u32 {
    WORLD.with(|w| w.borrow_mut().shake_tree())
}
#[unsafe(no_mangle)]
pub extern "C" fn cultivar_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().cultivar_at(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn cultivar_mask() -> u32 {
    WORLD.with(|w| w.borrow().cultivar_mask())
}
#[unsafe(no_mangle)]
pub extern "C" fn plant_cultivar(design: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().plant_cultivar(design))
}
/// Zero means no available target; otherwise one plus the packed island tile.
#[unsafe(no_mangle)]
pub extern "C" fn cultivar_target() -> u32 {
    WORLD.with(|w| {
        w.borrow()
            .cultivar_target()
            .map_or(0, |(x, z)| 1 + x + 32 * z)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn plant_cultivar_reviewed(x: u32, z: u32, design: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().plant_cultivar_reviewed(x, z, design))
}
#[unsafe(no_mangle)]
pub extern "C" fn garden_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().garden_at(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn rain_water() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow_mut().rain_water(*c.borrow())))
}
#[unsafe(no_mangle)]
pub extern "C" fn tend_garden() -> u32 {
    WORLD.with(|w| w.borrow_mut().tend_garden())
}
#[unsafe(no_mangle)]
pub extern "C" fn pickup() -> u32 {
    WORLD.with(|w| w.borrow_mut().pickup().code())
}
#[unsafe(no_mangle)]
pub extern "C" fn pocket_slots() -> u32 {
    WORLD.with(|w| w.borrow().pockets.capacity() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn pocket_stack(index: u32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.stack(index as usize)))
}
#[unsafe(no_mangle)]
pub extern "C" fn twigs() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.twigs()))
}
#[unsafe(no_mangle)]
pub extern "C" fn collected_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.total()))
}
#[unsafe(no_mangle)]
pub extern "C" fn pocket_kind(index: u32) -> u32 {
    WORLD.with(|w| {
        w.borrow()
            .pockets
            .slot(index as usize)
            .map_or(0, |(item, _)| item as u32)
    })
}
fn craft_code(result: Craft) -> u32 {
    result.code()
}
#[unsafe(no_mangle)]
pub extern "C" fn tool_choice_mask() -> u32 {
    WORLD.with(|w| w.borrow().tool_choice_mask())
}
#[unsafe(no_mangle)]
pub extern "C" fn tool_choice_state() -> u32 {
    WORLD.with(|w| w.borrow().tool_choice_state())
}
#[unsafe(no_mangle)]
pub extern "C" fn choose_tool(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().choose_tool(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn active_tool() -> u32 {
    WORLD.with(|w| w.borrow().active_tool())
}
#[unsafe(no_mangle)]
pub extern "C" fn cycle_tool(direction: i32) -> u32 {
    WORLD.with(|w| w.borrow_mut().cycle_tool(direction))
}
#[unsafe(no_mangle)]
pub extern "C" fn buried_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().buried_at(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_stone() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_stone() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn stone_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.stones()))
}
#[unsafe(no_mangle)]
pub extern "C" fn stones_gathered() -> u32 {
    WORLD.with(|w| w.borrow().stones_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn rock_hits(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().rock_hits(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn rock_drop(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().rock_drop(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn fossil_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.fossils()))
}
#[unsafe(no_mangle)]
pub extern "C" fn fossils_gathered() -> u32 {
    WORLD.with(|w| w.borrow().fossils_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn fossil_donated() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().fossil_donated()))
}
#[unsafe(no_mangle)]
pub extern "C" fn donate_fossil() -> u32 {
    WORLD.with(|w| w.borrow_mut().donate_fossil())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_fossil() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_fossil() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn net_aiming() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().net_aiming()))
}
#[unsafe(no_mangle)]
pub extern "C" fn begin_net_aim() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().begin_net_aim()))
}
#[unsafe(no_mangle)]
pub extern "C" fn cancel_net_aim() {
    WORLD.with(|w| w.borrow_mut().cancel_net_aim());
}
#[unsafe(no_mangle)]
pub extern "C" fn release_net_aim() -> u32 {
    WORLD.with(|w| w.borrow_mut().release_net_aim())
}
#[unsafe(no_mangle)]
pub extern "C" fn axe_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().axe_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_axe() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_axe()))
}
#[unsafe(no_mangle)]
pub extern "C" fn has_axe() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().has_axe()))
}
#[unsafe(no_mangle)]
pub extern "C" fn axe_equipped() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().axe_equipped()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_axe() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_axe())
}
#[unsafe(no_mangle)]
pub extern "C" fn wood_action() -> u32 {
    WORLD.with(|w| w.borrow_mut().wood_action())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_wood() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_wood() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn wood_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.wood()))
}
#[unsafe(no_mangle)]
pub extern "C" fn wood_drop(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().wood_drop(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn wood_gathered() -> u32 {
    WORLD.with(|w| w.borrow().wood_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn net_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().net_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_net() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_net()))
}
#[unsafe(no_mangle)]
pub extern "C" fn has_net() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().has_net()))
}
#[unsafe(no_mangle)]
pub extern "C" fn net_equipped() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().net_equipped()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_net() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_net())
}
#[unsafe(no_mangle)]
pub extern "C" fn insect_fled_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().insect_fled_count()))
}
#[unsafe(no_mangle)]
pub extern "C" fn insect_kind(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().insect_kind(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn moth_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.moths()))
}
#[unsafe(no_mangle)]
pub extern "C" fn moths_caught() -> u32 {
    WORLD.with(|w| w.borrow().moths_caught())
}
#[unsafe(no_mangle)]
pub extern "C" fn moth_donated() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().moth_donated()))
}
#[unsafe(no_mangle)]
pub extern "C" fn donate_moth() -> u32 {
    WORLD.with(|w| w.borrow_mut().donate_moth())
}
#[unsafe(no_mangle)]
pub extern "C" fn release_moth() -> u32 {
    WORLD.with(|w| w.borrow_mut().release_moth())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_moth() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_moth() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn insect_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().insect_at(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn catch_insect() -> u32 {
    WORLD.with(|w| w.borrow_mut().catch_insect())
}
#[unsafe(no_mangle)]
pub extern "C" fn insect_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.insects()))
}
#[unsafe(no_mangle)]
pub extern "C" fn insects_caught() -> u32 {
    WORLD.with(|w| w.borrow().insects_caught())
}
#[unsafe(no_mangle)]
pub extern "C" fn insect_donated() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().insect_donated()))
}
#[unsafe(no_mangle)]
pub extern "C" fn donate_insect() -> u32 {
    WORLD.with(|w| w.borrow_mut().donate_insect())
}
#[unsafe(no_mangle)]
pub extern "C" fn release_insect() -> u32 {
    WORLD.with(|w| w.borrow_mut().release_insect())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_insect() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_insect() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn shovel_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().shovel_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_shovel() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_shovel()))
}
#[unsafe(no_mangle)]
pub extern "C" fn has_shovel() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().has_shovel()))
}
#[unsafe(no_mangle)]
pub extern "C" fn shovel_equipped() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().shovel_equipped()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_shovel() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_shovel())
}
#[unsafe(no_mangle)]
pub extern "C" fn hole_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().hole_at(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn kick_hole() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().kick_hole()))
}
#[unsafe(no_mangle)]
pub extern "C" fn dig_action() -> u32 {
    WORLD.with(|w| w.borrow_mut().dig_action())
}
#[unsafe(no_mangle)]
pub extern "C" fn can_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().can_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_can() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_can()))
}
#[unsafe(no_mangle)]
pub extern "C" fn has_can() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().has_can()))
}
#[unsafe(no_mangle)]
pub extern "C" fn can_equipped() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().can_equipped()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_can() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_can())
}
#[unsafe(no_mangle)]
pub extern "C" fn water_zone() -> u32 {
    WORLD.with(|w| w.borrow_mut().water_zone())
}
#[unsafe(no_mangle)]
pub extern "C" fn rod_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().rod_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_rod() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_rod()))
}
#[unsafe(no_mangle)]
pub extern "C" fn has_rod() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().has_rod()))
}
#[unsafe(no_mangle)]
pub extern "C" fn equipped() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().equipped()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_rod() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_rod())
}
#[unsafe(no_mangle)]
pub extern "C" fn release_fish(kind: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().release_fish(kind))
}
#[unsafe(no_mangle)]
pub extern "C" fn fish_action() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow_mut().fish_action_at(*c.borrow()) as u32))
}
#[unsafe(no_mangle)]
pub extern "C" fn fishing_status() -> u32 {
    WORLD.with(|w| w.borrow().fishing().status())
}
#[unsafe(no_mangle)]
pub extern "C" fn fishing_x() -> i32 {
    WORLD.with(|w| w.borrow().fishing().target().0)
}
#[unsafe(no_mangle)]
pub extern "C" fn fishing_z() -> i32 {
    WORLD.with(|w| w.borrow().fishing().target().1)
}
#[unsafe(no_mangle)]
pub extern "C" fn moonstripe_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.moonstripe()))
}
#[unsafe(no_mangle)]
pub extern "C" fn moonstripe_caught() -> u32 {
    WORLD.with(|w| w.borrow().moonstripe_caught())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_moonstripe() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_moonstripe() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn copperwake_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.copperwake()))
}
#[unsafe(no_mangle)]
pub extern "C" fn copperwake_caught() -> u32 {
    WORLD.with(|w| w.borrow().copperwake_caught())
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_copperwake() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_copperwake() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn fish_count() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pockets.fish()))
}
// Platform-fed civil clock is independent of saves and 60 Hz movement.
use driftwillow_world::calendar::CivilTime;
thread_local! {static CLOCK:RefCell<CivilTime>=RefCell::new(CivilTime::default_epoch());}
#[unsafe(no_mangle)]
pub extern "C" fn clock_set(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> u32 {
    let Some(time) = CivilTime::new(year, month, day, hour, minute) else {
        return 0;
    };
    CLOCK.with(|c| *c.borrow_mut() = time);
    1
}
/// Low two bits: 0 closed, 1 buy, 2 sell; bits 8..31 price in island coins.
#[unsafe(no_mangle)]
pub extern "C" fn care_word() -> u32 {
    WORLD.with(|w| {
        w.borrow().care_board().map_or(0, |b| {
            b.kind
                | (b.shells << 4)
                | (u32::from(b.greeted) << 6)
                | (b.activity << 7)
                | (u32::from(b.claimed) << 8)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn care_rewards() -> u32 {
    WORLD.with(|w| w.borrow().care_rewards())
}
#[unsafe(no_mangle)]
pub extern "C" fn claim_care_reward(day: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().claim_care_reward(day))
}
#[unsafe(no_mangle)]
pub extern "C" fn market_held() -> u32 {
    WORLD.with(|w| w.borrow().market_held())
}
#[unsafe(no_mangle)]
pub extern "C" fn market_spoiled() -> u32 {
    WORLD.with(|w| w.borrow().market_spoiled())
}
#[unsafe(no_mangle)]
pub extern "C" fn market_bought() -> u32 {
    WORLD.with(|w| w.borrow().market_history().bought)
}
#[unsafe(no_mangle)]
pub extern "C" fn market_sold() -> u32 {
    WORLD.with(|w| w.borrow().market_history().sold)
}
#[unsafe(no_mangle)]
pub extern "C" fn market_spent() -> u64 {
    WORLD.with(|w| w.borrow().market_history().spent)
}
#[unsafe(no_mangle)]
pub extern "C" fn market_earned() -> u64 {
    WORLD.with(|w| w.borrow().market_history().earned)
}
#[unsafe(no_mangle)]
pub extern "C" fn market_review_slot() -> u32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            w.borrow()
                .market_review(*c.borrow())
                .map_or(0, |r| r.quote.slot)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn market_review_limit() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow().market_review(*c.borrow()).map_or(0, |r| r.limit)))
}
#[unsafe(no_mangle)]
pub extern "C" fn market_trade(slot: u32, price: u32, held: u32, balance: u64, count: u32) -> u32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            w.borrow_mut()
                .trade_market(*c.borrow(), slot, price, held, balance, count)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn market_quote() -> u32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            w.borrow()
                .market_window(*c.borrow())
                .map_or(0, |q| q.side as u32 | (q.price << 8))
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn clock_date() -> u32 {
    CLOCK.with(|c| c.borrow().date_key())
}
#[unsafe(no_mangle)]
pub extern "C" fn clock_minute() -> u32 {
    CLOCK.with(|c| c.borrow().minute_of_day())
}
#[unsafe(no_mangle)]
pub extern "C" fn clock_phase() -> u32 {
    CLOCK.with(|c| c.borrow().phase() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn clock_season() -> u32 {
    CLOCK.with(|c| c.borrow().season() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn clock_weather() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow().weather(*c.borrow()) as u32))
}
/// Event calendar: date, opens, closes, active, unlocked; -1 for an unavailable word.
#[unsafe(no_mangle)]
pub extern "C" fn island_event_word(index: u32, field: u32) -> i32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            let calendar = w.borrow().island_event_calendar(*c.borrow());
            let Some(row) = calendar.get(index as usize).copied().flatten() else {
                return -1;
            };
            match field {
                0 => row.date as i32,
                1 => row.opens as i32,
                2 => row.closes as i32,
                3 => i32::from(row.open_now),
                4 => i32::from(row.unlocked),
                _ => -1,
            }
        })
    })
}
/// Upcoming weather date/minute/type, or -1 for an invalid or unavailable slot.
#[unsafe(no_mangle)]
pub extern "C" fn weather_outlook_word(index: u32, field: u32) -> i32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            let slots = w.borrow().weather_outlook(*c.borrow());
            let Some(slot) = slots.get(index as usize).copied().flatten() else {
                return -1;
            };
            match field {
                0 => slot.day as i32,
                1 => slot.minute as i32,
                2 => slot.weather as i32,
                _ => -1,
            }
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn fish_caught() -> u32 {
    WORLD.with(|w| w.borrow().fish_caught())
}
#[unsafe(no_mangle)]
pub extern "C" fn bench_resting() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().bench_resting()))
}
#[unsafe(no_mangle)]
pub extern "C" fn stand_bench() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().stand_bench()))
}
#[unsafe(no_mangle)]
pub extern "C" fn bench_orientation() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().bench_orientation()))
}
#[unsafe(no_mangle)]
pub extern "C" fn rotate_bench() -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().rotate_bench()))
}
#[unsafe(no_mangle)]
pub extern "C" fn lantern_lit() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().lantern_lit()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_lantern() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_lantern())
}
#[unsafe(no_mangle)]
pub extern "C" fn lantern_location() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().lantern_location()))
}
#[unsafe(no_mangle)]
pub extern "C" fn lantern_preview() -> u32 {
    WORLD.with(|w| craft_code(w.borrow().lantern_preview()))
}
#[unsafe(no_mangle)]
pub extern "C" fn craft_lantern() -> u32 {
    WORLD.with(|w| craft_code(w.borrow_mut().craft_lantern()))
}
#[unsafe(no_mangle)]
pub extern "C" fn place_lantern() -> u32 {
    WORLD.with(|w| w.borrow_mut().place_lantern())
}
#[unsafe(no_mangle)]
pub extern "C" fn bench_location() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().bench_location()))
}
#[unsafe(no_mangle)]
pub extern "C" fn north_pier() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().north_pier()))
}
#[unsafe(no_mangle)]
pub extern "C" fn build_pier() -> u32 {
    WORLD.with(|w| w.borrow_mut().build_pier())
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_bench() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_bench())
}
#[unsafe(no_mangle)]
pub extern "C" fn place_bench() -> u32 {
    WORLD.with(|w| w.borrow_mut().place_bench())
}
#[unsafe(no_mangle)]
pub extern "C" fn path_permit() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().path_permit()))
}
#[unsafe(no_mangle)]
pub extern "C" fn buy_path_permit() -> u32 {
    WORLD.with(|w| w.borrow_mut().buy_path_permit())
}
#[unsafe(no_mangle)]
pub extern "C" fn path_mode() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().path_mode()))
}
#[unsafe(no_mangle)]
pub extern "C" fn toggle_path_mode() -> u32 {
    WORLD.with(|w| w.borrow_mut().toggle_path_mode())
}
#[unsafe(no_mangle)]
pub extern "C" fn path_style(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().path_style(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn path_material() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().path_material()))
}
#[unsafe(no_mangle)]
pub extern "C" fn select_path_material(style: u32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow_mut().select_path_material(style)))
}
#[unsafe(no_mangle)]
pub extern "C" fn path_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().path_at(x, z)))
}
#[unsafe(no_mangle)]
pub extern "C" fn path_action() -> u32 {
    WORLD.with(|w| w.borrow_mut().path_action())
}
#[unsafe(no_mangle)]
pub extern "C" fn collection_mask() -> u32 {
    WORLD.with(|w| w.borrow().collection_mask())
}
#[unsafe(no_mangle)]
pub extern "C" fn balance() -> u64 {
    WORLD.with(|w| w.borrow().balance())
}
#[unsafe(no_mangle)]
pub extern "C" fn sale_quote(mask: u32) -> u32 {
    WORLD.with(|w| w.borrow().sale_quote(mask))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_bundle(mask: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_bundle(mask))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_shell() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_shell() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn fish_donated(kind: u32) -> u32 {
    WORLD.with(|w| u32::from(w.borrow().fish_donated(kind)))
}
#[unsafe(no_mangle)]
pub extern "C" fn donate_fish(kind: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().donate_fish(kind))
}
#[unsafe(no_mangle)]
pub extern "C" fn sell_fish() -> u32 {
    WORLD.with(|w| w.borrow_mut().sell_fish() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn refresh_day() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| u32::from(w.borrow_mut().refresh_day(*c.borrow()))))
}
#[unsafe(no_mangle)]
pub extern "C" fn gameplay_day() -> u32 {
    WORLD.with(|w| w.borrow().daily_key())
}
#[unsafe(no_mangle)]
pub extern "C" fn pocket_upgrade_owned() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().pocket_upgrade_owned()))
}
#[unsafe(no_mangle)]
pub extern "C" fn redeem_pocket_upgrade() -> u32 {
    WORLD.with(|w| w.borrow_mut().redeem_pocket_upgrade())
}
#[unsafe(no_mangle)]
pub extern "C" fn wardrobe() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().wardrobe()))
}
#[unsafe(no_mangle)]
pub extern "C" fn redeem_wardrobe() -> u32 {
    WORLD.with(|w| w.borrow_mut().redeem_wardrobe())
}
#[unsafe(no_mangle)]
pub extern "C" fn cycle_outfit() -> u32 {
    WORLD.with(|w| w.borrow_mut().cycle_outfit())
}
#[unsafe(no_mangle)]
pub extern "C" fn island_stamps() -> u32 {
    WORLD.with(|w| w.borrow().island_stamps())
}
#[unsafe(no_mangle)]
pub extern "C" fn milestone_claims() -> u32 {
    WORLD.with(|w| w.borrow().milestone_claims())
}
#[unsafe(no_mangle)]
pub extern "C" fn claim_milestone(id: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().claim_milestone(id))
}
#[unsafe(no_mangle)]
pub extern "C" fn milestone_target(id: u32) -> u32 {
    driftwillow_world::achievements::milestone_target(id)
}
#[unsafe(no_mangle)]
pub extern "C" fn milestone_progress(id: u32) -> u32 {
    WORLD.with(|w| w.borrow().milestone_progress(id))
}
#[unsafe(no_mangle)]
pub extern "C" fn milestone_mask() -> u32 {
    WORLD.with(|w| w.borrow().milestone_mask())
}
#[unsafe(no_mangle)]
pub extern "C" fn shells_gathered() -> u32 {
    WORLD.with(|w| w.borrow().shells_gathered())
}
#[unsafe(no_mangle)]
pub extern "C" fn resident_at(x: i32, z: i32) -> u32 {
    WORLD.with(|w| w.borrow().resident_at(x, z))
}
#[unsafe(no_mangle)]
pub extern "C" fn facing_resident() -> u32 {
    WORLD.with(|w| w.borrow().facing_resident())
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_site() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().mira_site()))
}
#[unsafe(no_mangle)]
pub extern "C" fn invite_mira() -> u32 {
    WORLD.with(|w| w.borrow_mut().invite_mira())
}
#[unsafe(no_mangle)]
pub extern "C" fn greet_mira() -> u32 {
    WORLD.with(|w| w.borrow_mut().greet_mira())
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_errand_kind() -> u32 {
    WORLD.with(|w| w.borrow().mira_errand_kind())
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_errand_reward() -> u32 {
    WORLD.with(|w| w.borrow().mira_errand_reward())
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_errand_status() -> u32 {
    WORLD.with(|w| w.borrow().mira_errand_status())
}
#[unsafe(no_mangle)]
pub extern "C" fn reviewed_mira_errand(day: u32, status: u32, kind: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().reviewed_mira_errand(day, status, kind))
}
#[unsafe(no_mangle)]
pub extern "C" fn accept_mira_errand() -> u32 {
    WORLD.with(|w| w.borrow_mut().accept_mira_errand())
}
#[unsafe(no_mangle)]
pub extern "C" fn complete_mira_errand() -> u32 {
    WORLD.with(|w| w.borrow_mut().complete_mira_errand())
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_errands() -> u32 {
    WORLD.with(|w| w.borrow().mira_errands())
}
#[unsafe(no_mangle)]
pub extern "C" fn gift_mira(kind: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().gift_mira(kind))
}
#[unsafe(no_mangle)]
pub extern "C" fn friendship_mementos() -> u32 {
    WORLD.with(|w| w.borrow().friendship_mementos())
}
#[unsafe(no_mangle)]
pub extern "C" fn memento_threshold() -> u32 {
    u32::from(driftwillow_world::resident::MEMENTO_THRESHOLD)
}
#[unsafe(no_mangle)]
pub extern "C" fn memento_color(resident: u32, part: u32) -> u32 {
    driftwillow_world::resident::memento_color(resident, part).unwrap_or(0)
}
#[unsafe(no_mangle)]
pub extern "C" fn mira_friendship() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().mira_friendship()))
}
#[unsafe(no_mangle)]
pub extern "C" fn resident_conversation_code() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow().conversation_code(*c.borrow())))
}
#[unsafe(no_mangle)]
pub extern "C" fn resident_dialogue_len(resident: u32, code: u32) -> u32 {
    driftwillow_world::resident::dialogue_text(resident, code).map_or(0, |s| s.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn resident_dialogue_byte(resident: u32, code: u32, index: u32) -> i32 {
    driftwillow_world::resident::dialogue_text(resident, code)
        .and_then(|s| s.as_bytes().get(index as usize))
        .map_or(-1, |&b| i32::from(b))
}
#[unsafe(no_mangle)]
pub extern "C" fn resident_line() -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow().resident_line(*c.borrow())))
}
#[unsafe(no_mangle)]
pub extern "C" fn greet_alder() -> u32 {
    WORLD.with(|w| w.borrow_mut().greet_alder())
}
#[unsafe(no_mangle)]
pub extern "C" fn alder_friendship() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().alder_friendship()))
}
#[unsafe(no_mangle)]
pub extern "C" fn gift_alder_shell() -> u32 {
    WORLD.with(|w| w.borrow_mut().gift_alder_shell())
}
#[unsafe(no_mangle)]
pub extern "C" fn gift_alder_flower() -> u32 {
    WORLD.with(|w| w.borrow_mut().gift_alder_flower())
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_unread() -> u32 {
    WORLD.with(|w| w.borrow().unread_mail())
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_at_counter() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().at_mailbox()))
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_day(index: u32) -> u32 {
    WORLD.with(|w| w.borrow().postcard(index as usize).map_or(0, |c| c.day))
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_code(index: u32) -> u32 {
    WORLD.with(|w| {
        w.borrow()
            .postcard(index as usize)
            .map_or(0, |c| u32::from(c.kind) | (u32::from(c.read) << 7))
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_read(day: u32, kind: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().read_postcard(day, kind))
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_text_len(kind: u32) -> u32 {
    driftwillow_world::mail::postcard_text(kind).map_or(0, |text| text.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_text_byte(kind: u32, index: u32) -> i32 {
    driftwillow_world::mail::postcard_text(kind)
        .and_then(|text| text.as_bytes().get(index as usize))
        .map_or(-1, |&b| i32::from(b))
}
#[unsafe(no_mangle)]
pub extern "C" fn mail_sender(kind: u32) -> u32 {
    if driftwillow_world::mail::postcard_sender(kind).is_none() {
        0
    } else if kind < 7 {
        1
    } else {
        2
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn wildlife_window_mask() -> u32 {
    CLOCK.with(|t| WORLD.with(|w| w.borrow().wildlife_window_mask(*t.borrow())))
}
#[unsafe(no_mangle)]
pub extern "C" fn wildlife_text_len(index: u32, part: u32) -> u32 {
    driftwillow_world::wildlife::field_guide_text(index, part).map_or(0, |s| s.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn wildlife_text_byte(index: u32, part: u32, byte: u32) -> i32 {
    driftwillow_world::wildlife::field_guide_text(index, part)
        .and_then(|s| s.as_bytes().get(byte as usize))
        .map_or(-1, |&b| i32::from(b))
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_badge_color(index: u32) -> u32 {
    driftwillow_world::trail::KEEPSAKE_COLORS
        .get(index as usize)
        .copied()
        .unwrap_or(u32::MAX)
}
#[unsafe(no_mangle)]
pub extern "C" fn catch_day_pennants() -> u32 {
    WORLD.with(|w| w.borrow().catch_day_pennants())
}
#[unsafe(no_mangle)]
pub extern "C" fn catch_day_pennant_color(index: u32) -> u32 {
    driftwillow_world::catch_day::PENNANT_COLORS
        .get(index as usize)
        .copied()
        .unwrap_or(u32::MAX)
}
#[unsafe(no_mangle)]
pub extern "C" fn catch_day_review_word(index: u32) -> u32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            let r = w.borrow().catch_day_review(*c.borrow());
            [
                r.day,
                u32::from(r.on_pier),
                r.catches,
                u32::from(r.claimed),
                r.pennants,
                r.completed,
            ]
            .get(index as usize)
            .copied()
            .unwrap_or(u32::MAX)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn catch_day_claim(day: u32) -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow_mut().claim_catch_day(*c.borrow(), day)))
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_review_word(index: u32) -> u32 {
    CLOCK.with(|c| {
        WORLD.with(|w| {
            let r = w.borrow().trail_review(*c.borrow());
            [r.open_day, r.station, r.visits, r.badges, r.completed]
                .get(index as usize)
                .copied()
                .unwrap_or(u32::MAX)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_station_tile(station: u32) -> u32 {
    station
        .checked_sub(1)
        .and_then(|i| driftwillow_world::trail::STATIONS.get(i as usize))
        .map_or(0, |&(x, z)| (z * 32 + x + 1) as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_station_text_len(station: u32) -> u32 {
    driftwillow_world::trail::station_name(station).map_or(0, |s| s.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_station_text_byte(station: u32, index: u32) -> i32 {
    driftwillow_world::trail::station_name(station)
        .and_then(|s| s.as_bytes().get(index as usize))
        .map_or(-1, |&b| i32::from(b))
}
#[unsafe(no_mangle)]
pub extern "C" fn trail_stamp(day: u32, station: u32) -> u32 {
    CLOCK.with(|c| WORLD.with(|w| w.borrow_mut().stamp_trail(*c.borrow(), day, station)))
}
thread_local! {static ISLAND_REVIEW:std::cell::Cell<[u32;8]>=const{std::cell::Cell::new([1,1,0,0,0,0,0,0])};}
/// Prepare one bounded read-only review; subsequent word calls never scan the island.
#[unsafe(no_mangle)]
pub extern "C" fn island_review_prepare() {
    WORLD.with(|w| ISLAND_REVIEW.with(|r| r.set(w.borrow().island_review().words())));
}
#[unsafe(no_mangle)]
pub extern "C" fn island_review_word(index: u32) -> u32 {
    ISLAND_REVIEW.with(|r| r.get().get(index as usize).copied().unwrap_or(u32::MAX))
}
fn island_review_text(index: u32, part: u32) -> Option<&'static str> {
    match part {
        0 => driftwillow_world::island_review::measure_name(index),
        1 => driftwillow_world::island_review::suggestion(index),
        _ => None,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn island_review_text_len(index: u32, part: u32) -> u32 {
    island_review_text(index, part).map_or(0, |s| s.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn island_review_text_byte(index: u32, part: u32, byte: u32) -> i32 {
    island_review_text(index, part)
        .and_then(|s| s.as_bytes().get(byte as usize))
        .map_or(-1, |&b| i32::from(b))
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_code() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().appearance_code()))
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_available() -> u32 {
    WORLD.with(|w| u32::from(w.borrow().appearance_available()))
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_change(expected: u32, desired: u32) -> u32 {
    WORLD.with(|w| w.borrow_mut().change_appearance(expected, desired))
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_palette_word(code: u32, index: u32) -> u32 {
    u16::try_from(code)
        .ok()
        .and_then(driftwillow_world::appearance::Appearance::decode)
        .and_then(|a| a.palette().get(index as usize).copied())
        .unwrap_or(u32::MAX)
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_name_len(group: u32, index: u32) -> u32 {
    driftwillow_world::appearance::option_name(group, index).map_or(0, |s| s.len() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn appearance_name_byte(group: u32, index: u32, byte: u32) -> i32 {
    driftwillow_world::appearance::option_name(group, index)
        .and_then(|s| s.as_bytes().get(byte as usize))
        .map_or(-1, |&b| i32::from(b))
}
// Copy through indexed bytes, avoiding unchecked host pointers or variable lengths.
use driftwillow_world::save::{
    OLD_LEN, SAVE_LEN, V3_LEN, V4_LEN, V5_LEN, V6_LEN, V7_LEN, V8_LEN, V9_LEN, V10_LEN, V11_LEN,
    V12_LEN, V13_LEN, V14_LEN, V15_LEN, V16_LEN, V17_LEN, V18_LEN, V19_LEN, V20_LEN, V21_LEN,
    V22_LEN, V23_LEN, V24_LEN, V25_LEN, V26_LEN, V27_LEN, V28_LEN, V29_LEN, V30_LEN, V31_LEN,
    V32_LEN, V33_LEN, V34_LEN, V35_LEN, V36_LEN, V37_LEN, V38_LEN, V39_LEN, V40_LEN, V41_LEN,
    V42_LEN, V43_LEN, V44_LEN, V45_LEN, V46_LEN, V47_LEN, V48_LEN, V49_LEN, V50_LEN, V51_LEN,
    V52_LEN, V53_LEN, V54_LEN, V55_LEN, V56_LEN, V57_LEN, V58_LEN, V59_LEN, V60_LEN, V61_LEN,
    V62_LEN, V63_LEN, V64_LEN, V65_LEN, V66_LEN, V67_LEN, V68_LEN, V69_LEN, V71_LEN, V72_LEN,
};
thread_local! { static SNAPSHOT: RefCell<[u8; SAVE_LEN]> = const { RefCell::new([0; SAVE_LEN]) }; static SNAPSHOT_LEN: std::cell::Cell<usize> = const { std::cell::Cell::new(SAVE_LEN) }; }
#[unsafe(no_mangle)]
pub extern "C" fn save_len() -> u32 {
    SAVE_LEN as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn save_prepare() {
    SNAPSHOT_LEN.with(|n| n.set(SAVE_LEN));
    WORLD.with(|w| SNAPSHOT.with(|s| *s.borrow_mut() = w.borrow().save()));
}
#[unsafe(no_mangle)]
pub extern "C" fn save_byte(index: u32) -> i32 {
    SNAPSHOT.with(|s| {
        s.borrow()
            .get(index as usize)
            .copied()
            .map_or(-1, i32::from)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn restore_prepare(len: u32) -> u32 {
    let n = len as usize;
    if n != SAVE_LEN
        && n != V72_LEN
        && n != V71_LEN
        && n != V69_LEN
        && n != V68_LEN
        && n != V67_LEN
        && n != V66_LEN
        && n != V65_LEN
        && n != V64_LEN
        && n != V63_LEN
        && n != V62_LEN
        && n != V61_LEN
        && n != V60_LEN
        && n != V59_LEN
        && n != V58_LEN
        && n != V57_LEN
        && n != V56_LEN
        && n != V55_LEN
        && n != V54_LEN
        && n != V53_LEN
        && n != V52_LEN
        && n != V51_LEN
        && n != V50_LEN
        && n != V49_LEN
        && n != V48_LEN
        && n != V47_LEN
        && n != V46_LEN
        && n != V45_LEN
        && n != V44_LEN
        && n != V43_LEN
        && n != V42_LEN
        && n != V41_LEN
        && n != V40_LEN
        && n != V39_LEN
        && n != V38_LEN
        && n != V37_LEN
        && n != V36_LEN
        && n != V35_LEN
        && n != V34_LEN
        && n != V33_LEN
        && n != V32_LEN
        && n != V31_LEN
        && n != V30_LEN
        && n != V29_LEN
        && n != V28_LEN
        && n != V27_LEN
        && n != V26_LEN
        && n != V25_LEN
        && n != V24_LEN
        && n != V23_LEN
        && n != V22_LEN
        && n != V21_LEN
        && n != V20_LEN
        && n != V19_LEN
        && n != V18_LEN
        && n != V17_LEN
        && n != V16_LEN
        && n != V15_LEN
        && n != V14_LEN
        && n != V13_LEN
        && n != V12_LEN
        && n != V11_LEN
        && n != V10_LEN
        && n != V9_LEN
        && n != V8_LEN
        && n != V7_LEN
        && n != V6_LEN
        && n != V5_LEN
        && n != V4_LEN
        && n != V3_LEN
        && n != OLD_LEN
    {
        return 0;
    }
    SNAPSHOT_LEN.with(|l| l.set(n));
    SNAPSHOT.with(|s| s.borrow_mut().fill(0));
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn restore_byte(index: u32, byte: u32) -> u32 {
    if byte > 255 || SNAPSHOT_LEN.with(|n| index as usize >= n.get()) {
        return 0;
    }
    SNAPSHOT.with(|s| s.borrow_mut()[index as usize] = byte as u8);
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn restore_validate() -> u32 {
    SNAPSHOT.with(|s| u32::from(World::load(&s.borrow()[..SNAPSHOT_LEN.with(|n| n.get())]).is_ok()))
}
#[unsafe(no_mangle)]
pub extern "C" fn restore_commit() -> u32 {
    SNAPSHOT.with(
        |s| match World::load(&s.borrow()[..SNAPSHOT_LEN.with(|n| n.get())]) {
            Ok(w) => {
                WORLD.with(|dest| *dest.borrow_mut() = w);
                1
            }
            Err(_) => 0,
        },
    )
}
#[cfg(test)]
mod tests {
    #[test]
    fn wildlife_text_uses_shared_bounded_labels() {
        for index in 0..6 {
            for part in 0..2 {
                let n = wildlife_text_len(index, part);
                let bytes = (0..n)
                    .map(|i| wildlife_text_byte(index, part, i) as u8)
                    .collect::<Vec<_>>();
                assert_eq!(
                    bytes,
                    driftwillow_world::wildlife::field_guide_text(index, part)
                        .unwrap()
                        .as_bytes()
                );
                assert_eq!(wildlife_text_byte(index, part, n), -1);
            }
        }
        assert_eq!(wildlife_text_len(6, 0), 0);
        assert_eq!(wildlife_text_byte(0, 2, 0), -1);
    }
    #[test]
    fn catch_day_exports_are_bounded_and_closed_without_pier() {
        reset(42);
        assert_eq!(catch_day_pennants(), 0);
        assert_eq!(catch_day_pennant_color(0), 0x365e80);
        assert_eq!(catch_day_pennant_color(4), u32::MAX);
        assert_eq!(catch_day_review_word(0), 0);
        assert_eq!(catch_day_review_word(5), 0);
        assert_eq!(catch_day_review_word(6), u32::MAX);
        assert_eq!(catch_day_claim(20270117), 0);
    }
    #[test]
    fn northlight_pier_exports_reject_unavailable_and_insufficient_funds() {
        reset(42);
        assert_eq!(north_pier(), 0);
        assert_eq!(build_pier(), 2);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(build_pier(), 4);
        assert_eq!(north_pier(), 0);
    }
    #[test]
    fn island_review_snapshot_is_bounded_consistent_and_read_only() {
        reset(42);
        island_review_prepare();
        assert_eq!(
            (0..8).map(|i| island_review_word(i)).collect::<Vec<_>>(),
            [1, 1, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(island_review_word(8), u32::MAX);
        for i in 0..5 {
            for part in 0..2 {
                let n = island_review_text_len(i, part);
                let bytes = (0..n)
                    .map(|k| island_review_text_byte(i, part, k) as u8)
                    .collect::<Vec<_>>();
                assert_eq!(bytes, island_review_text(i, part).unwrap().as_bytes());
                assert_eq!(island_review_text_byte(i, part, n), -1);
            }
        }
        assert_eq!(island_review_text_len(5, 0), 0);
        assert_eq!(island_review_text_len(5, 1), 0);
        assert_eq!(island_review_text_byte(0, 2, 0), -1);
    }
    #[test]
    fn appearance_exports_use_reviewed_shared_palette_and_catalog() {
        reset(42);
        assert_eq!(appearance_code(), 0);
        assert_eq!(appearance_available(), 0);
        assert_eq!(appearance_change(0, 1), 2);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(appearance_available(), 1);
        let code = 4 | 2 << 3 | 1 << 6 | 3 << 8;
        assert_eq!(appearance_change(1, code), 4);
        assert_eq!(appearance_change(0, code), 1);
        assert_eq!(appearance_code(), code);
        let palette = [0x634135, 0xc2874d, 0x456f70];
        for (i, value) in palette.into_iter().enumerate() {
            assert_eq!(appearance_palette_word(code, i as u32), value);
        }
        assert_eq!(appearance_palette_word(code, 3), u32::MAX);
        assert_eq!(appearance_palette_word(1024, 0), u32::MAX);
        assert_eq!(appearance_palette_word(u32::MAX, 0), u32::MAX);
        for (group, n) in [5, 5, 3, 4].into_iter().enumerate() {
            for index in 0..n {
                let group = group as u32;
                let len = appearance_name_len(group, index);
                let data = (0..len)
                    .map(|i| appearance_name_byte(group, index, i) as u8)
                    .collect::<Vec<_>>();
                assert_eq!(
                    data,
                    driftwillow_world::appearance::option_name(group, index)
                        .unwrap()
                        .as_bytes()
                );
                assert_eq!(appearance_name_byte(group, index, len), -1);
            }
        }
        assert_eq!(appearance_name_len(4, 0), 0);
        assert_eq!(appearance_name_byte(0, 5, 0), -1);
    }
    #[test]
    fn trail_exports_use_real_world_location_and_calendar_with_bounded_fields() {
        reset(42);
        assert_eq!(trail_review_word(0), 0);
        assert_eq!(trail_review_word(5), u32::MAX);
        assert_eq!(trail_badge_color(4), u32::MAX);
        for index in 0..4 {
            assert_eq!(
                trail_badge_color(index),
                driftwillow_world::trail::KEEPSAKE_COLORS[index as usize]
            );
        }

        assert_eq!(trail_station_tile(0), 0);
        assert_eq!(trail_station_tile(5), 0);
        clock_set(2027, 1, 2, 12, 0);
        refresh_day();
        assert_eq!(trail_review_word(0), 20270102);
        assert_eq!(trail_stamp(20270102, 1), 4);
        for station in 1..=4 {
            let tile = trail_station_tile(station) - 1;
            WORLD.with(|w| {
                let mut w = w.borrow_mut();
                w.x = (tile as i32 % 32) * 1000 + 500;
                w.z = (tile as i32 / 32) * 1000 + 500;
            });
            assert_eq!(trail_review_word(1), station);
            assert_eq!(
                trail_stamp(20270102, station),
                if station == 4 { 2 } else { 1 }
            );
            assert_eq!(trail_review_word(2), (1 << station) - 1);
            let count = trail_station_text_len(station);
            let data = (0..count)
                .map(|i| trail_station_text_byte(station, i) as u8)
                .collect::<Vec<_>>();
            assert_eq!(
                data,
                driftwillow_world::trail::station_name(station)
                    .unwrap()
                    .as_bytes()
            );
            assert_eq!(trail_station_text_byte(station, count), -1);
        }
        assert_eq!(trail_review_word(3), 1);
        assert_eq!(trail_review_word(4), 1);
        assert_eq!(trail_station_text_len(5), 0);
        assert_eq!(trail_station_text_byte(0, 0), -1);
    }
    #[test]
    fn resident_conversation_exports_shared_original_text_and_bounds() {
        reset(42);
        assert_eq!(resident_conversation_code(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 18500;
            w.z = 15250;
            w.facing = (0, -1);
        });
        clock_set(2027, 7, 1, 12, 0);
        refresh_day();
        let code = resident_conversation_code();
        assert!((1..=18).contains(&code));
        assert_eq!((code - 1) % 6 + 1, resident_line());
        for who in [1, 2] {
            for code in 1..=18 {
                let n = resident_dialogue_len(who, code);
                let bytes = (0..n)
                    .map(|i| resident_dialogue_byte(who, code, i) as u8)
                    .collect::<Vec<_>>();
                assert_eq!(
                    bytes,
                    driftwillow_world::resident::dialogue_text(who, code)
                        .unwrap()
                        .as_bytes()
                );
                assert_eq!(resident_dialogue_byte(who, code, n), -1);
            }
        }
        assert_eq!(resident_dialogue_len(0, 1), 0);
        assert_eq!(resident_dialogue_byte(1, 0, 0), -1);
    }
    #[test]
    fn friendship_memento_words_are_read_only_and_bounded() {
        reset(42);
        assert_eq!(friendship_mementos(), 0);
        assert_eq!(memento_threshold(), 12);
        assert_ne!(memento_color(0, 0), 0);
        assert_eq!(memento_color(2, 0), 0);
    }
    #[test]
    fn explicit_tool_words_share_real_inventory() {
        reset(42);
        assert_eq!(tool_choice_mask(), 1);
        assert_eq!(tool_choice_state(), 0);
        assert_eq!(choose_tool(0, 5), 3);
        assert_eq!(choose_tool(1, 0), 4);
        assert_eq!(choose_tool(0, 0), 2);
    }
    #[test]
    fn snack_words_use_shared_inventory() {
        reset(42);
        assert_eq!(transplant_charges(), 0);
        assert_eq!(eat_sunpear(), 2);
    }
    #[test]
    fn storage_capacity_and_preview_are_bounded_and_use_current_world() {
        reset(42);
        assert_eq!(upgraded_chest_color(0), 0x385c61);
        assert_eq!(upgraded_chest_color(3), u32::MAX);
        assert_eq!(storage_capacity(), 100);
        assert_eq!(redeem_storage_upgrade(), 2);
        assert_eq!(storage_max_transfer(1, 2), 0);
        assert_eq!(storage_max_transfer(1, 0), 0);
        assert_eq!(storage_max_transfer(1, 1), 0);
        assert_eq!(storage_preview(1, 1, 2), 3);
        assert_eq!(storage_preview(1, 1, 1), 2);
        assert_eq!(storage_preview(1, 1, 0), 2);
    }
    #[test]
    fn event_calendar_words_are_bounded_and_match_clock() {
        reset(42);
        clock_set(2027, 1, 2, 4, 59);
        refresh_day();
        assert_eq!(
            (0..5).map(|f| island_event_word(0, f)).collect::<Vec<_>>(),
            [20270102, 300, 1320, 0, 1]
        );
        assert_eq!(
            (0..5).map(|f| island_event_word(1, f)).collect::<Vec<_>>(),
            [20270117, 480, 1020, 0, 0]
        );
        assert_eq!(island_event_word(2, 0), -1);
        assert_eq!(island_event_word(0, 5), -1);
        clock_set(2027, 1, 2, 5, 0);
        refresh_day();
        assert_eq!(island_event_word(0, 3), 1);
        clock_set(2027, 1, 2, 22, 0);
        assert_eq!(island_event_word(0, 0), 20270109);
        clock_set(9999, 12, 31, 23, 59);
        assert_eq!(island_event_word(0, 0), -1);
    }
    #[test]
    fn forecast_words_match_future_clock_and_bounds() {
        reset(42);
        clock_set(2027, 11, 30, 22, 59);
        assert_eq!(weather_outlook_word(0, 0), 20271201);
        assert_eq!(weather_outlook_word(0, 1), 0);
        assert_eq!(weather_outlook_word(1, 0), 20271201);
        assert_eq!(weather_outlook_word(1, 1), 180);
        let expected = weather_outlook_word(0, 2);
        clock_set(2027, 12, 1, 0, 0);
        assert_eq!(clock_weather() as i32, expected);
        assert_eq!(weather_outlook_word(2, 0), -1);
        assert_eq!(weather_outlook_word(0, 3), -1);
        clock_set(9999, 12, 31, 23, 59);
        assert_eq!(weather_outlook_word(0, 0), -1);
    }
    #[test]
    fn wildlife_schedule_uses_live_clock_and_monotonic_island_day() {
        reset(42);
        clock_set(2027, 4, 1, 4, 59);
        refresh_day();
        assert_eq!(wildlife_window_mask(), 14);
        clock_set(2027, 4, 1, 5, 0);
        refresh_day();
        assert_eq!(wildlife_window_mask(), 29);
        clock_set(2027, 7, 1, 7, 59);
        refresh_day();
        assert_eq!(wildlife_window_mask(), 60);
        clock_set(2027, 7, 1, 8, 0);
        refresh_day();
        assert_eq!(wildlife_window_mask(), 29);
        clock_set(2027, 11, 1, 18, 0);
        refresh_day();
        assert_eq!(wildlife_window_mask(), 14);
    }
    #[test]
    fn original_mail_catalog_bytes_match_shared_text_and_bounds() {
        assert_eq!(mail_text_len(0), 0);
        assert_eq!(mail_text_byte(0, 0), -1);
        assert_eq!(mail_sender(13), 0);
        for kind in 1..=12 {
            let expected = driftwillow_world::mail::postcard_text(kind).unwrap();
            let n = mail_text_len(kind);
            let actual = (0..n)
                .map(|i| mail_text_byte(kind, i) as u8)
                .collect::<Vec<_>>();
            assert_eq!(actual, expected.as_bytes());
            assert_eq!(mail_text_byte(kind, n), -1);
            assert_eq!(mail_sender(kind), if kind < 7 { 1 } else { 2 });
        }
    }
    #[test]
    fn mailbox_exports_read_real_postcards_without_touching_other_ledgers() {
        reset(42);
        assert_eq!(mail_unread(), 0);
        assert_eq!(mail_day(0), 0);
        assert_eq!(mail_code(u32::MAX), 0);
        assert_eq!(clock_set(2027, 1, 1, 5, 0), 1);
        refresh_day();
        assert_eq!(mail_unread(), 1);
        assert_eq!(mail_day(0), 20270101);
        let kind = mail_code(0);
        assert!((1..=6).contains(&kind));
        assert_eq!(mail_at_counter(), 0);
        assert_eq!(mail_read(20270101, kind), 2);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(mail_at_counter(), 1);
        assert_eq!(mail_read(20270101, kind), 1);
        assert_eq!(mail_code(0), kind | 128);
        assert_eq!(mail_unread(), 0);
        assert_eq!(mail_read(20270101, kind), 4);
        assert_eq!(clock_set(2027, 1, 3, 5, 0), 1);
        refresh_day();
        assert_eq!(mail_day(0), 20270103);
        assert_eq!(mail_day(1), 20270101);
        assert_eq!(mail_day(2), 0);
    }

    use super::*;
    use driftwillow_world::Pickup;
    #[test]
    fn bridge_reset_and_movement() {
        reset(17);
        let a = x();
        step(100, 0, 0);
        assert!(x() > a);
        reset(17);
        assert_eq!(x(), a);
        assert_eq!(z(), 16500);
        assert_eq!(shells(), 0);
        assert_eq!(cell(-1, 0), 0);
        assert_eq!(interact(), 0);
        assert_eq!(context_hint(), 0);
    }
    #[test]
    fn action_codes_match_shared_world() {
        use driftwillow_world::{Feature, SIZE, TILE};
        reset(42);
        for (feature, code) in [
            (Feature::Shell, 1),
            (Feature::Tree, 2),
            (Feature::Stone, 3),
            (Feature::House, 4),
            (Feature::Twig, 5),
            (Feature::Resident, 6),
            (Feature::Garden, 7),
        ] {
            WORLD.with(|w| {
                let mut w = w.borrow_mut();
                let (x, z) = (0..SIZE)
                    .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                    .find(|&(x, z)| w.cell(x, z).feature == feature)
                    .unwrap();
                w.x = x * TILE + 500;
                w.z = z * TILE - 100;
                w.facing = (0, 1);
            });
            assert_eq!(interact(), code);
            if feature == Feature::Shell {
                assert_eq!(pickup(), 1);
            }
            if feature == Feature::Twig {
                assert_eq!(pickup(), 3);
            }
        }
        assert_eq!(shells(), 1);
        assert_eq!(pocket_slots(), 20);
        assert_eq!(pocket_stack(0), 1);
        assert_eq!(twigs(), 1);
        assert_eq!(collected_count(), 2);
        assert_eq!(pocket_kind(0), 1);
        assert_eq!(pocket_kind(1), 2);
        assert_eq!(pocket_kind(20), 0);
        assert_eq!(pocket_stack(20), 0);
        reset(42);
        assert_eq!(pickup(), 0);
    }
    #[test]
    fn snapshot_roundtrip_and_atomic_rejection() {
        reset(42);
        step(100, 0, 0);
        let prior = x();
        save_prepare();
        let bytes = (0..save_len()).map(|i| save_byte(i)).collect::<Vec<_>>();
        assert_eq!(save_byte(save_len()), -1);
        assert_eq!(restore_byte(save_len(), 0), 0);
        assert_eq!(restore_byte(0, 256), 0);
        reset(1);
        assert_ne!(x(), prior);
        assert_eq!(restore_byte(0, 0), 1);
        assert_eq!(restore_validate(), 0);
        assert_eq!(restore_commit(), 0);
        assert_eq!(x(), 16500);
        for (i, b) in bytes.into_iter().enumerate() {
            assert_eq!(restore_byte(i as u32, b as u32), 1);
        }
        assert_eq!(restore_validate(), 1);
        assert_eq!(x(), 16500);
        assert_eq!(restore_commit(), 1);
        assert_eq!(x(), prior);
    }
    #[test]
    fn full_pocket_result() {
        use driftwillow_world::{Feature, SIZE, TILE};
        reset(42);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            let (x, z) = (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
                .unwrap();
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert!(w.pockets.insert_shells(200));
        });
        assert_eq!(pickup(), 2);
    }
    #[test]
    fn facing_survives_release_and_restore() {
        reset(42);
        assert_eq!((facing_x(), facing_z()), (0, 1));
        step(-100, -100, 0);
        assert_eq!((facing_x(), facing_z()), (-1, -1));
        step(0, 0, 0);
        save_prepare();
        reset(42);
        assert_eq!(restore_commit(), 1);
        assert_eq!((facing_x(), facing_z()), (-1, -1));
    }
    #[test]
    fn craft_codes_and_legacy_staging() {
        reset(42);
        assert_eq!(rod_preview(), 4);
        assert_eq!(craft_rod(), 4);
        assert_eq!(has_rod(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(rod_preview(), 3);
        assert_eq!(craft_rod(), 3);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            assert!(w.pockets.insert(driftwillow_world::pockets::Item::Twig, 5));
        });
        assert_eq!(rod_preview(), 1);
        assert_eq!(craft_rod(), 1);
        assert_eq!(has_rod(), 1);
        assert_eq!(rod_preview(), 2);
        assert_eq!(craft_rod(), 2);
        assert_eq!(pocket_kind(0), 3);
        assert_eq!(restore_prepare(3), 0);
        assert_eq!(restore_prepare(OLD_LEN as u32), 1);
        assert_eq!(restore_byte(OLD_LEN as u32, 0), 0);
        assert_eq!(restore_commit(), 0);
        assert_eq!(restore_prepare(SAVE_LEN as u32), 1);
        assert_eq!(restore_prepare(V54_LEN as u32), 1);
        assert_eq!(restore_prepare(V55_LEN as u32), 1);
        assert_eq!(restore_prepare(V56_LEN as u32), 1);
        assert_eq!(restore_prepare(V57_LEN as u32), 1);
        assert_eq!(restore_prepare(V58_LEN as u32), 1);
        assert_eq!(restore_prepare(V59_LEN as u32), 1);
        assert_eq!(restore_prepare(V60_LEN as u32), 1);
        assert_eq!(restore_prepare(V61_LEN as u32), 1);
        assert_eq!(restore_prepare(V62_LEN as u32), 1);
        assert_eq!(restore_prepare(V63_LEN as u32), 1);
        assert_eq!(restore_prepare(V64_LEN as u32), 1);
        assert_eq!(restore_prepare(V65_LEN as u32), 1);
        assert_eq!(restore_prepare(V66_LEN as u32), 1);
        assert_eq!(restore_prepare(V67_LEN as u32), 1);
        assert_eq!(restore_prepare(V68_LEN as u32), 1);
        assert_eq!(restore_prepare(V69_LEN as u32), 1);
        assert_eq!(restore_prepare(V71_LEN as u32), 1);
        assert_eq!(restore_prepare(V72_LEN as u32), 1);
        assert_eq!(restore_prepare(V3_LEN as u32), 1);
        assert_eq!(restore_prepare(V4_LEN as u32), 1);
        assert_eq!(restore_prepare(V5_LEN as u32), 1);
        assert_eq!(restore_prepare(V6_LEN as u32), 1);
        assert_eq!(restore_prepare(V7_LEN as u32), 1);
        assert_eq!(restore_prepare(V8_LEN as u32), 1);
        assert_eq!(restore_prepare(V9_LEN as u32), 1);
        assert_eq!(restore_prepare(V10_LEN as u32), 1);
        assert_eq!(restore_prepare(V11_LEN as u32), 1);
        assert_eq!(restore_prepare(V12_LEN as u32), 1);
        assert_eq!(restore_prepare(V13_LEN as u32), 1);
        assert_eq!(restore_prepare(V14_LEN as u32), 1);
        assert_eq!(restore_prepare(V15_LEN as u32), 1);
        assert_eq!(restore_prepare(V16_LEN as u32), 1);
        assert_eq!(restore_prepare(V17_LEN as u32), 1);
        assert_eq!(restore_prepare(V18_LEN as u32), 1);
        assert_eq!(restore_prepare(V19_LEN as u32), 1);
        assert_eq!(restore_prepare(V20_LEN as u32), 1);
        assert_eq!(restore_prepare(V21_LEN as u32), 1);
        assert_eq!(restore_prepare(V22_LEN as u32), 1);
        assert_eq!(restore_prepare(V23_LEN as u32), 1);
        assert_eq!(restore_prepare(V24_LEN as u32), 1);
        assert_eq!(restore_prepare(V25_LEN as u32), 1);
        assert_eq!(restore_prepare(V26_LEN as u32), 1);
        assert_eq!(restore_prepare(V27_LEN as u32), 1);
        assert_eq!(restore_prepare(V28_LEN as u32), 1);
        assert_eq!(restore_prepare(V29_LEN as u32), 1);
        assert_eq!(restore_prepare(V30_LEN as u32), 1);
        assert_eq!(restore_prepare(V31_LEN as u32), 1);
        assert_eq!(restore_prepare(V32_LEN as u32), 1);
        assert_eq!(restore_prepare(V33_LEN as u32), 1);
        assert_eq!(restore_prepare(V34_LEN as u32), 1);
        assert_eq!(restore_prepare(V35_LEN as u32), 1);
        assert_eq!(restore_prepare(V36_LEN as u32), 1);
        assert_eq!(restore_prepare(V37_LEN as u32), 1);
        assert_eq!(restore_prepare(V38_LEN as u32), 1);
        assert_eq!(restore_prepare(V39_LEN as u32), 1);
        assert_eq!(restore_prepare(V40_LEN as u32), 1);
        assert_eq!(restore_prepare(V41_LEN as u32), 1);
        assert_eq!(restore_prepare(V42_LEN as u32), 1);
        assert_eq!(restore_prepare(V43_LEN as u32), 1);
        assert_eq!(restore_prepare(V44_LEN as u32), 1);
        assert_eq!(restore_prepare(V45_LEN as u32), 1);
        assert_eq!(restore_prepare(V46_LEN as u32), 1);
        assert_eq!(restore_prepare(V47_LEN as u32), 1);
        assert_eq!(restore_prepare(V48_LEN as u32), 1);
        assert_eq!(restore_prepare(V49_LEN as u32), 1);
        assert_eq!(restore_prepare(V50_LEN as u32), 1);
        assert_eq!(restore_prepare(V51_LEN as u32), 1);
        assert_eq!(restore_prepare(V52_LEN as u32), 1);
        assert_eq!(restore_prepare(V53_LEN as u32), 1);
        assert_eq!(moonstripe_count(), 0);
        assert_eq!(moonstripe_caught(), 0);
        assert_eq!(sell_moonstripe(), 3);
        assert_eq!(fish_caught(), 0);
        assert_eq!(fish_donated(4), 0);
        assert_eq!(sale_quote(0), 0);
        assert_eq!(sell_bundle(0), 3);
        assert_eq!(collection_mask(), 0);
        assert_eq!(bench_location(), 0);
        assert_eq!(buy_bench(), 4);
        assert_eq!(place_bench(), 2);
        assert_eq!(path_permit(), 0);
        assert_eq!(buy_path_permit(), 4);
        assert_eq!(path_mode(), 0);
        assert_eq!(toggle_path_mode(), 0);
        assert_eq!(path_at(0, 0), 0);
        assert_eq!(path_style(0, 0), 0);
        assert_eq!(path_material(), 1);
        assert_eq!(select_path_material(2), 0);
        assert_eq!(path_action(), 0);
        assert_eq!(donate_fish(4), 3);
        assert_eq!(fish_count(), 0);
        assert_eq!(copperwake_count(), 0);
        assert_eq!(copperwake_caught(), 0);
        assert_eq!(sell_copperwake(), 3);
    }
    #[test]
    fn furniture_pickup_bridge() {
        reset(42);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            let cells = (0..32)
                .flat_map(|z| (0..32).map(move |x| (x, z)))
                .filter(|&(x, z)| w.cell(x, z).feature == driftwillow_world::Feature::Shell)
                .take(5)
                .collect::<Vec<_>>();
            for (x, z) in cells {
                w.x = x * 1000 + 500;
                w.z = z * 1000 + 500;
                assert_eq!(w.pickup(), Pickup::Collected);
            }
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        for _ in 0..5 {
            assert_eq!(sell_shell(), 1);
        }
        assert_eq!(buy_bench(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, -1);
        });
        assert_eq!(place_bench(), 1);
        assert_eq!(context_hint(), 42);
        assert_eq!(rotate_bench(), 1);
        assert_eq!(bench_orientation(), 1);
        assert_eq!(bench_resting(), 0);
        assert_eq!(stand_bench(), 0);
        assert_eq!(pickup(), 6);
        assert_eq!(bench_location(), 1);
    }
    #[test]
    fn stone_pickup_bridge() {
        reset(42);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
                w.x = x * 1000 + 500;
                w.z = z * 1000 + 500;
                assert_eq!(w.pickup(), Pickup::CollectedTwig);
            }
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert_eq!(w.craft_shovel(), Craft::Built);
            w.toggle_shovel();
            w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
            let (x, z) = (2..30)
                .flat_map(|z| (2..30).map(move |x| (x, z)))
                .find(|&(x, z)| {
                    w.cell(x, z).feature == driftwillow_world::Feature::Stone
                        && w.cell(x, z + 1).feature == driftwillow_world::Feature::Empty
                })
                .unwrap();
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 1250;
            w.facing = (0, -1);
        });
        assert_eq!(stone_count(), 0);
        assert_eq!(sell_stone(), 2);
        assert_eq!(stones_gathered(), 0);
        assert_eq!(rock_hits(0, 0), 0);
        assert_eq!(rock_drop(0, 0), 0);
        assert_eq!(dig_action(), 10);
        assert_eq!(pickup(), 7);
        assert_eq!(stone_count(), 1);
    }
    #[test]
    fn axe_wood_pickup_bridge() {
        reset(42);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
                w.x = x * 1000 + 500;
                w.z = z * 1000 + 500;
                assert_eq!(w.pickup(), Pickup::CollectedTwig);
            }
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert_eq!(w.craft_shovel(), Craft::Built);
            w.toggle_shovel();
            w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
            let (x, z) = (2..30)
                .flat_map(|z| (2..30).map(move |x| (x, z)))
                .find(|&(x, z)| {
                    w.cell(x, z).feature == driftwillow_world::Feature::Stone
                        && w.cell(x, z + 1).feature == driftwillow_world::Feature::Empty
                })
                .unwrap();
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 1250;
            w.facing = (0, -1);
            for _ in 0..2 {
                assert_eq!(w.dig_action(), 10);
                assert_eq!(w.pickup(), Pickup::CollectedStone);
            }
            w.toggle_shovel();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert!(w.pockets.insert(driftwillow_world::pockets::Item::Twig, 3));
            assert_eq!(w.craft_axe(), Craft::Built);
            w.toggle_axe();
            let (x, z) = (2..30)
                .flat_map(|z| (2..30).map(move |x| (x, z)))
                .find(|&(x, z)| {
                    w.cell(x, z).feature == driftwillow_world::Feature::Tree
                        && w.cell(x, z + 1).feature == driftwillow_world::Feature::Empty
                })
                .unwrap();
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 1250;
            w.facing = (0, -1);
        });
        assert_eq!(wood_action(), 1);
        assert_eq!(pickup(), 8);
        assert_eq!(wood_count(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.toggle_axe();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert!(w.pockets.insert(driftwillow_world::pockets::Item::Wood, 2));
            assert!(w.pockets.insert(driftwillow_world::pockets::Item::Stone, 1));
        });
        assert_eq!(lantern_preview(), 1);
        assert_eq!(craft_lantern(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, -1);
        });
        assert_eq!(place_lantern(), 1);
        assert_eq!(lantern_lit(), 0);
        assert_eq!(toggle_lantern(), 1);
        assert_eq!(lantern_lit(), 1);
        assert_eq!(pickup(), 9);
        assert_eq!(lantern_lit(), 0);
    }
    #[test]
    fn fishing_bridge() {
        reset(42);
        assert_eq!(equipped(), 0);
        assert_eq!(toggle_rod(), 0);
        assert_eq!(fish_action(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert!(w.pockets.insert(driftwillow_world::pockets::Item::Twig, 5));
        });
        assert_eq!(rod_preview(), 1);
        assert_eq!(craft_rod(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 16500;
            w.z = 29500;
            w.facing = (0, 1);
        });
        assert_eq!(toggle_rod(), 1);
        assert_eq!(equipped(), 1);
        assert_eq!(fish_action(), 2);
        assert_eq!(fishing_status(), 1);
        assert_eq!(fishing_x(), 16500);
        assert!(fishing_z() > 29500);
        assert_eq!(toggle_rod(), 2);
        assert_eq!(fishing_status(), 0);
    }
    #[test]
    fn original_market_quote_uses_adopted_platform_day() {
        reset(42);
        assert_eq!(market_held(), 0);
        assert_eq!(cultivar_mask(), 3);
        assert_eq!(cultivar_at(0, 0), 0);
        assert_eq!(plant_cultivar(0), 3);
        assert_eq!(cultivar_target(), 0);
        assert_eq!(plant_cultivar_reviewed(0, 0, 0), 5);
        assert_eq!(market_spoiled(), 0);
        assert_eq!(market_bought(), 0);
        assert_eq!(market_sold(), 0);
        assert_eq!(market_spent(), 0);
        assert_eq!(market_earned(), 0);
        assert_eq!(market_review_slot(), 0);
        assert_eq!(market_review_limit(), 0);
        assert_eq!(market_trade(0, 0, 0, 0, 1), 0);
        clock_set(2027, 1, 3, 5, 0);
        assert_eq!(market_quote(), 0);
        refresh_day();
        let buy = market_quote();
        assert_eq!(buy & 3, 1);
        assert!((85..=115).contains(&(buy >> 8)));
        clock_set(2027, 1, 3, 12, 0);
        assert_eq!(market_quote(), 0);
        clock_set(2027, 1, 4, 8, 0);
        refresh_day();
        assert_eq!(market_quote() & 3, 2);
        clock_set(2027, 1, 3, 5, 0);
        assert_eq!(market_quote(), 0);
        let earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        let coins = earned.balance();
        WORLD.with(|w| *w.borrow_mut() = earned);
        clock_set(2027, 1, 3, 5, 0);
        refresh_day();
        assert!(market_review_slot() > 0);
        assert!(market_review_limit() >= 1);
        assert_eq!(
            market_trade(market_review_slot(), market_quote() >> 8, 0, coins, 1),
            1
        );
        assert_eq!(market_held(), 1);
        assert_eq!(market_bought(), 1);
        assert_eq!(market_sold(), 0);
        assert_eq!(market_spent(), u64::from(market_quote() >> 8));
        assert_eq!(market_earned(), 0);
    }
    #[test]
    fn fence_bridge_review_and_purchase_are_shared() {
        reset(42);
        assert_eq!(fence_owned(), 0);
        assert_eq!(fence_stock(), 0);
        assert_eq!(fence_style_at(0, 0), 0);
        assert_eq!(buy_fence_kit(), 2);
        assert_eq!(fence_target(), 0);
        assert_eq!(fence_preview(0, 0, 1), 0);
        assert_eq!(change_fence(0, 0, 1), 0);
        let earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        WORLD.with(|w| *w.borrow_mut() = earned);
        assert_eq!(buy_fence_kit(), 1);
        assert_eq!(fence_stock(), 8);
    }
    #[test]
    fn daily_care_bridge_is_bounded_and_rejects_stale_day() {
        reset(42);
        assert_eq!(care_word(), 0);
        assert_eq!(care_rewards(), 0);
        assert_eq!(claim_care_reward(0), 0);
        clock_set(2027, 1, 1, 5, 0);
        refresh_day();
        assert_eq!(care_word(), 1);
        assert_eq!(claim_care_reward(20270102), 4);
        assert_eq!(claim_care_reward(20270101), 2);
    }
    #[test]
    fn roof_finish_bridge_requires_paid_expansion_and_counter() {
        reset(42);
        assert_eq!(roof_finish(), 0);
        assert_eq!(change_roof_finish(0, 1), 0);
        let earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        WORLD.with(|w| *w.borrow_mut() = earned);
        assert_eq!(buy_cottage_expansion(), 1);
        assert_eq!(change_roof_finish(0, 2), 1);
        assert_eq!(roof_finish(), 2);
        assert_eq!(change_roof_finish(0, 1), 3);
    }
    #[test]
    fn civil_clock_bridge_validation() {
        assert_eq!(clock_set(2027, 1, 1, 7, 8), 1);
        assert_eq!(clock_date(), 20270101);
        assert_eq!(clock_minute(), 428);
        assert_eq!(clock_phase(), 1);
        assert_eq!(clock_season(), 0);
        assert_eq!(clock_set(2027, 2, 29, 7, 8), 0);
        assert_eq!(clock_date(), 20270101);
        assert_eq!(clock_set(2027, 7, 1, 20, 8), 1);
        assert_eq!(clock_season(), 2);
        assert!(clock_weather() < 4);
        assert_eq!(clock_phase(), 3);
    }
    #[test]
    fn trade_bridge() {
        reset(42);
        assert_eq!(balance(), 0);
        assert_eq!(sell_shell(), 2);
        assert_eq!(sell_fish(), 2);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            use driftwillow_world::{Feature, SIZE, TILE};
            let (x, z) = (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
                .unwrap();
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), Pickup::Collected);
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(sell_shell(), 1);
        assert_eq!(sell_shell(), 3);
        assert_eq!(balance(), 40);
        assert_eq!(sell_fish(), 3);
    }
    #[test]
    fn day_bridge() {
        reset(42);
        assert_eq!(gameplay_day(), 0);
        assert_eq!(shells_gathered(), 0);
        clock_set(2027, 1, 1, 4, 59);
        assert_eq!(refresh_day(), 1);
        assert_eq!(gameplay_day(), 20261231);
        clock_set(2027, 1, 1, 5, 0);
        assert_eq!(refresh_day(), 1);
        assert_eq!(refresh_day(), 0);
    }
    #[test]
    fn resident_bridge() {
        reset(42);
        assert_eq!(resident_line(), 0);
        assert_eq!(resident_at(18, 14), 1);
        assert_eq!(facing_resident(), 0);
        assert_eq!(mira_site(), 0);
        assert_eq!(invite_mira(), 2);
        assert_eq!(greet_mira(), 0);
        assert_eq!(gift_mira(1), 4);
        assert_eq!(mira_errand_status(), 0);
        assert_eq!(reviewed_mira_errand(0, 1, 1), 2);
        assert_eq!(mira_errand_kind(), 0);
        assert_eq!(mira_errand_reward(), 0);
        assert_eq!(accept_mira_errand(), 2);
        assert_eq!(complete_mira_errand(), 2);
        assert_eq!(mira_errands(), 0);
        assert_eq!(mira_friendship(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 18500;
            w.z = 15250;
            w.facing = (0, -1);
        });
        clock_set(2027, 1, 1, 12, 0);
        assert_eq!(interact(), 6);
        assert!(resident_line() > 0);
        assert_eq!(refresh_day(), 1);
        assert_eq!(greet_alder(), 1);
        assert_eq!(greet_alder(), 2);
        assert_eq!(alder_friendship(), 1);
        assert_eq!(gift_alder_shell(), 3);
    }

    #[test]
    fn rug_pose_bridge_reads_real_owned_and_stowed_placements() {
        WORLD.with(|slot| {
            let mut w = World::load_hex(
                include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
            )
            .unwrap();
            for _ in 0..5 {
                w.step(-100, 0, true);
            }
            for _ in 0..80 {
                w.step(0, 100, true);
            }
            assert!(w.leave_cottage());
            assert_eq!(w.buy_woven_rug(), 1);
            assert!(w.enter_cottage());
            *slot.borrow_mut() = w;
        });
        assert_eq!(rug_visible_pose(), 12);
        assert_eq!(rug_pose_preview(0, 85), 1);
        assert_eq!(change_rug_pose(0, 85), 1);
        assert_eq!(rug_visible_pose(), 85);
        assert_eq!(change_rug_pose(85, 1), 1);
        assert_eq!(rug_visible_pose(), 0);
    }
    #[test]
    fn cottage_bridge() {
        reset(42);
        assert_eq!(
            (inside(), room_x(), room_z(), room_fx(), room_fz()),
            (0, 0, 0, 0, 0)
        );
        assert_eq!(enter_cottage(), 0);
        assert_eq!(leave_cottage(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(enter_cottage(), 1);
        assert_eq!(inside(), 1);
        assert_eq!(
            (room_x(), room_z(), room_fx(), room_fz()),
            (3000, 4250, 0, -1)
        );
        step(100, 0, 0);
        assert_eq!(room_fx(), 1);
        assert_eq!(room_furniture(0, 0), 1);
        assert_eq!(room_furniture(5, 0), 2);
        assert_eq!(room_furniture(3, 3), 0);
        assert_eq!(cottage_layout(), 0);
        assert_eq!(cottage_expanded(), 0);
        assert_eq!(woven_rug(), 0);
        assert_eq!(side_table(), 0);
        assert_eq!(window_seat(), 0);
        assert_eq!(buy_window_seat(), 2);
        assert_eq!(window_seat_preview(0, 1), 0);
        assert_eq!(change_window_seat(0, 1), 0);
        assert_ne!(buy_side_table(), 1);
        assert_eq!(side_table_preview(0, 1), 0);
        assert_eq!(change_side_table(0, 1), 0);
        assert_eq!(rug_pose(), 0);
        assert_eq!(rug_visible_pose(), 0);
        assert_eq!(rug_pose_preview(0, 1), 0);
        assert_eq!(change_rug_pose(0, 1), 0);
        assert_ne!(buy_woven_rug(), 1);
        assert_eq!(change_woven_rug(0, 1), 0);
        assert_eq!(room_decor(), 0);
        assert_eq!(buy_decor(), 2);
        assert_eq!(cycle_room_decor(), 0);
        assert_eq!(stored_material(1), 0);
        assert_eq!(storage_transfer(1, 1, 1), 2);
        assert_eq!(storage_transfer(1, 1, 2), 3);
        assert_eq!(buy_cottage_expansion(), 2);
        assert_eq!(room_width(), 6);
        assert_eq!(room_depth(), 5);
        assert_eq!(arrange_cottage(1), 1);
        assert_eq!(cottage_layout(), 1);
        assert_eq!(room_furniture(1, 0), 1);
        assert_eq!(leave_cottage(), 1);
        assert_eq!(inside(), 0);
    }

    #[test]
    fn furniture_bridge() {
        reset(42);
        assert_eq!(room_resting(), 0);
        assert_eq!(use_furniture(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(enter_cottage(), 1);
        for _ in 0..25 {
            step(-100, 0, 1);
        }
        for _ in 0..20 {
            step(0, -100, 1);
        }
        assert_eq!(use_furniture(), 1);
        assert_eq!(room_resting(), 1);
        step(0, 100, 0);
        assert_eq!(room_resting(), 0);
    }

    #[test]
    fn gardening_bridge() {
        reset(42);
        clock_set(2027, 1, 1, 5, 0);
        refresh_day();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 15500;
            w.z = 16250;
            w.facing = (0, 1);
        });
        assert_eq!(interact(), 7);
        assert_eq!(garden_at(15, 17), 1);
        assert_eq!(cultivar_target(), 1 + 15 + 32 * 17);
        assert_eq!(plant_cultivar_reviewed(14, 17, 1), 5);
        assert_eq!(plant_cultivar_reviewed(15, 17, 2), 4);
        assert_eq!(plant_cultivar_reviewed(15, 17, 0), 1);
        assert_eq!(cultivar_target(), 0);
        assert_eq!(tend_garden(), 2);
        assert_eq!(garden_at(15, 17), 3);
        clock_set(2027, 1, 2, 5, 0);
        refresh_day();
        assert_eq!(garden_at(15, 17), 4);
        assert_eq!(pickup(), 4);
        assert_eq!(flower_count(), 1);
        assert_eq!(flowers_planted(), 0);
        assert_eq!(custom_bed_count(), 0);
        assert_eq!(flower_plant_preview(), 2);
        assert_eq!(plant_flower(), 2);
        assert_eq!(flowers_gathered(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
        });
        assert_eq!(sell_flower(), 1);
        assert_eq!(flower_count(), 0);
        assert_eq!(flowers_gathered(), 1);
    }

    #[test]
    fn tree_bridge() {
        reset(42);
        clock_set(2027, 1, 1, 5, 0);
        refresh_day();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            let (x, z) = (0..32)
                .flat_map(|x| (0..32).map(move |z| (x, z)))
                .find(|&(x, z)| {
                    w.cell(x, z).feature == driftwillow_world::Feature::Tree && !w.fruit_tree(x, z)
                })
                .unwrap();
            w.x = x * 1000 + 500;
            w.z = z * 1000 - 250;
            w.facing = (0, 1);
        });
        assert_eq!(shake_tree(), 1);
        assert_eq!(tree_drop(x() / 1000, (z() + 750) / 1000), 1);
        assert_eq!(pickup(), 3);
        assert_eq!(twigs(), 1);
        assert_eq!(shake_tree(), 3);
    }

    #[test]
    fn rain_watering_bridge() {
        reset(42);
        clock_set(2027, 6, 2, 6, 0);
        refresh_day();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 15500;
            w.z = 16250;
            w.facing = (0, 1);
        });
        assert_eq!(tend_garden(), 1);
        assert_eq!(rain_water(), 1);
        assert_eq!(rain_water(), 0);
        assert_eq!(garden_at(15, 17), 3);
    }

    #[test]
    fn full_recipe_bridge() {
        reset(42);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert_shells(190);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 6);
        });
        assert_eq!(rod_preview(), 5);
        assert_eq!(craft_rod(), 5);
        assert_eq!(twigs(), 6);
        assert_eq!(has_rod(), 0);
    }

    #[test]
    fn watering_can_bridge() {
        reset(42);
        assert_eq!(has_can(), 0);
        assert_eq!(can_equipped(), 0);
        assert_eq!(can_preview(), 4);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 3);
        });
        assert_eq!(can_preview(), 1);
        assert_eq!(craft_can(), 1);
        assert_eq!(has_can(), 1);
        assert_eq!(toggle_can(), 1);
        assert_eq!(can_equipped(), 1);
        assert_eq!(water_zone(), 0);
    }

    #[test]
    fn tool_cycle_bridge() {
        reset(42);
        assert_eq!(active_tool(), 0);
        assert_eq!(cycle_tool(1), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 3);
        });
        craft_can();
        assert_eq!(cycle_tool(1), 2);
        assert_eq!(active_tool(), 2);
        assert_eq!(cycle_tool(-1), 0);
    }

    #[test]
    fn release_bridge() {
        reset(42);
        assert_eq!(release_fish(4), 2);
    }

    #[test]
    fn fruit_bridge() {
        reset(42);
        clock_set(2027, 1, 1, 5, 0);
        refresh_day();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            let (x, z) = (0..32)
                .flat_map(|x| (0..32).map(move |z| (x, z)))
                .find(|&(x, z)| w.fruit_tree(x, z))
                .unwrap();
            w.x = x * 1000 + 500;
            w.z = z * 1000 - 250;
            w.facing = (0, 1);
        });
        assert_eq!(fruit_status(x() / 1000, (z() + 750) / 1000), 1);
        assert_eq!(shake_tree(), 5);
        assert_eq!(pickup(), 5);
        assert_eq!(fruit_count(), 1);
        assert_eq!(orchard_stage(0, 0), 0);
        assert_eq!(potted_stage(), 0);
        assert_eq!(replant_sapling(), 2);
        assert_eq!(fruit_planted(), 0);
        assert_eq!(plant_preview(), 2);
        assert_eq!(plant_fruit(), 2);
        assert_eq!(fruit_gathered(), 1);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 4);
        });
        assert_eq!(craft_shovel(), 1);
        toggle_shovel();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, -1);
        });
        assert_eq!(dig_action(), 1);
        toggle_shovel();
        assert_eq!(plant_fruit(), 1);
        assert_eq!(interact(), 8);
    }

    #[test]
    fn fruit_trade_bridge() {
        reset(42);
        assert_eq!(sell_fruit(), 2);
        assert_eq!(gift_alder_fruit(), 4);
        assert_eq!(gift_alder_flower(), 4);
    }
    #[test]
    fn shovel_bridge() {
        reset(42);
        assert_eq!(shovel_preview(), 4);
        assert_eq!(has_shovel(), 0);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 4);
        });
        assert_eq!(shovel_preview(), 1);
        assert_eq!(craft_shovel(), 1);
        assert_eq!(toggle_shovel(), 1);
        assert_eq!(shovel_equipped(), 1);
        clock_set(2027, 1, 1, 5, 0);
        refresh_day();
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, -1);
        });
        assert_eq!(dig_action(), 1);
        assert_eq!(hole_at(16, 15), 1);
        assert_eq!(dig_action(), 2);
        assert_eq!(buried_at(16, 15), 0);
        assert_eq!(fossil_count(), 0);
        assert_eq!(fossils_gathered(), 0);
        assert_eq!(sell_fossil(), 2);
        assert_eq!(fossil_donated(), 0);
        assert_eq!(donate_fossil(), 2);
        assert_eq!(hole_at(16, 15), 0);
        assert_eq!(dig_action(), 1);
        assert_eq!(toggle_shovel(), 2);
        assert_eq!(kick_hole(), 1);
        assert_eq!(kick_hole(), 0);
    }
    #[test]
    fn net_bridge() {
        reset(42);
        assert_eq!(net_preview(), 4);
        assert_eq!(axe_preview(), 4);
        assert_eq!(lantern_preview(), 4);
        assert_eq!(craft_lantern(), 4);
        assert_eq!(place_lantern(), 2);
        assert_eq!(lantern_location(), 0);
        assert_eq!(milestone_target(0), 5);
        assert_eq!(milestone_progress(0), 0);
        assert_eq!(milestone_mask(), 0);
        assert_eq!(island_stamps(), 0);
        assert_eq!(milestone_claims(), 0);
        assert_eq!(claim_milestone(0), 0);
        assert_eq!(wardrobe(), 0);
        assert_ne!(redeem_wardrobe(), 1);
        assert_eq!(cycle_outfit(), 0);
        assert_eq!(pocket_upgrade_owned(), 0);
        assert_ne!(redeem_pocket_upgrade(), 1);
        assert_eq!(craft_axe(), 4);
        assert_eq!(has_axe(), 0);
        assert_eq!(axe_equipped(), 0);
        assert_eq!(toggle_axe(), 0);
        assert_eq!(wood_action(), 0);
        assert_eq!(wood_count(), 0);
        assert_ne!(sell_wood(), 1);
        assert_eq!(wood_drop(0, 0), 0);
        assert_eq!(wood_gathered(), 0);
        assert_eq!(has_net(), 0);
        assert_eq!(net_equipped(), 0);
        assert_eq!(insect_at(0, 0), 0);
        assert_eq!(insect_kind(0, 0), 0);
        assert_eq!(moth_count(), 0);
        assert_eq!(moths_caught(), 0);
        assert_eq!(sell_moth(), 2);
        assert_eq!(moth_donated(), 0);
        assert_eq!(donate_moth(), 2);
        assert_eq!(release_moth(), 3);
        assert_eq!(insect_fled_count(), 0);
        assert_eq!(catch_insect(), 0);
        assert_eq!(insect_count(), 0);
        assert_eq!(insects_caught(), 0);
        assert_eq!(sell_insect(), 2);
        assert_eq!(insect_donated(), 0);
        assert_eq!(donate_insect(), 2);
        assert_eq!(release_insect(), 3);
        WORLD.with(|w| {
            let mut w = w.borrow_mut();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            w.pockets.insert(driftwillow_world::pockets::Item::Twig, 5);
        });
        assert_eq!(net_preview(), 1);
        assert_eq!(craft_net(), 1);
        assert_eq!(toggle_net(), 1);
        assert_eq!(net_equipped(), 1);
        assert_eq!(begin_net_aim(), 1);
        assert_eq!(net_aiming(), 1);
        cancel_net_aim();
        assert_eq!(release_net_aim(), 0);
    }
}
