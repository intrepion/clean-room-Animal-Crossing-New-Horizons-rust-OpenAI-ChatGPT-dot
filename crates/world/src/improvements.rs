//! The shared counter catalog. Preview executes the real transaction on a private
//! clone at menu-open time; commit always revalidates the current island.
use crate::{
    World,
    furniture::BENCH_COST,
    paths::PATH_PERMIT_COST,
    room::{DECOR_COST, EXPANSION_COST, RUG_COST, SEAT_COST, TABLE_COST},
};

pub const COUNT: usize = 11;
pub const COST: [u64; COUNT] = [
    BENCH_COST,
    EXPANSION_COST,
    DECOR_COST,
    PATH_PERMIT_COST,
    1,
    2,
    0,
    RUG_COST,
    TABLE_COST,
    SEAT_COST,
    crate::fence::COST,
];
/// Stable improvement IDs 0–3 and 7–10 cost coins; 4–5 cost stamps; 6 is free.
/// A result of 0 indicates an unknown ID. Other results follow the specific transaction.
pub fn purchase(w: &mut World, id: u32) -> u32 {
    match id {
        0 => w.buy_bench(),
        1 => w.buy_cottage_expansion(),
        2 => w.buy_decor(),
        3 => w.buy_path_permit(),
        4 => w.redeem_wardrobe(),
        5 => w.redeem_pocket_upgrade(),
        6 => w.invite_mira(),
        7 => w.buy_woven_rug(),
        8 => w.buy_side_table(),
        9 => w.buy_window_seat(),
        10 => w.buy_fence_kit(),
        _ => 0,
    }
}
pub fn preview(w: &World, id: u32) -> u32 {
    purchase(&mut w.clone(), id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_never_mutates_on_preview_and_uses_current_context() {
        let mut w = World::new(42);
        let before = w.clone();
        for id in 0..COUNT as u32 {
            assert_eq!(preview(&w, id), 2);
            assert_eq!(purchase(&mut w, id), 2);
        }
        assert_eq!(preview(&w, 11), 0);
        assert_eq!(purchase(&mut w, 11), 0);
        assert_eq!(w, before);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        let before = w.clone();
        for id in 0..6 {
            assert_eq!(preview(&w, id), 4);
        }
        assert_eq!(preview(&w, 6), 5);
        assert_eq!(preview(&w, 7), 4);
        assert_eq!(preview(&w, 8), 4);
        assert_eq!(preview(&w, 9), 4);
        assert_eq!(preview(&w, 10), 4);
        assert_eq!(w, before);
    }
}
