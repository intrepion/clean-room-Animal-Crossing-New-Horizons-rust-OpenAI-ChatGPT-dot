//! One authoritative, immutable counter review produces a small mutation plan.
//! Preview never clones the island; commit reviews the current state again.
use crate::{
    Action, SIZE, World,
    furniture::BENCH_COST,
    paths::PATH_PERMIT_COST,
    pockets::Pockets,
    resident::MIRA_SITES,
    room::{DECOR_COST, EXPANSION_COST, RUG_COST, SEAT_COST, TABLE_COST},
};

pub const COUNT: usize = 13;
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
    crate::pier::NORTHLIGHT_COST,
    crate::storage::UPGRADE_STAMPS,
];
enum Plan {
    Bench(Pockets),
    Expansion,
    Decor,
    Path,
    Wardrobe,
    Pocket,
    Mira(u16),
    Rug,
    Table,
    Seat,
    Fence,
    Pier,
    Storage,
}
fn review(w: &World, id: u32) -> Result<Plan, u32> {
    if id >= COUNT as u32 {
        return Err(0);
    }
    if w.interact() != Action::House {
        return Err(2);
    }
    let owned = match id {
        0 => w.bench_location != 0,
        1 => w.cottage_expanded,
        2 => w.room_decor != 0,
        3 => w.path_permit,
        4 => w.wardrobe != 0,
        5 => w.pockets.expanded(),
        6 => w.mira_site != 0,
        7 => w.woven_rug != 0,
        8 => w.side_table != 0,
        9 => w.window_seat != 0,
        10 => w.fence_owned,
        11 => w.north_pier,
        _ => w.storage_expanded,
    };
    if owned {
        return Err(3);
    }
    if id == 6 {
        if !w.cottage_expanded() {
            return Err(5);
        }
        let (x, z) = MIRA_SITES
            .into_iter()
            .find(|&(x, z)| w.mira_site_valid(x, z))
            .ok_or(4u32)?;
        return Ok(Plan::Mira((z * SIZE + x) as u16 + 1));
    }
    if id == 12 && !w.cottage_expanded() {
        return Err(5);
    }
    let funds = if matches!(id, 4 | 5 | 12) {
        u64::from(w.island_stamps())
    } else {
        w.balance()
    };
    if funds < COST[id as usize] {
        return Err(4);
    }
    Ok(match id {
        0 => {
            let mut pockets = w.pockets;
            if !pockets.store_bench() {
                return Err(5);
            }
            Plan::Bench(pockets)
        }
        1 => Plan::Expansion,
        2 => Plan::Decor,
        3 => Plan::Path,
        4 => Plan::Wardrobe,
        5 => Plan::Pocket,
        7 => Plan::Rug,
        8 => Plan::Table,
        9 => Plan::Seat,
        10 => Plan::Fence,
        11 => Plan::Pier,
        _ => Plan::Storage,
    })
}
/// Stable improvement IDs 0–3 and 7–11 cost coins; 4–5 and 12 cost stamps; 6 is free.
/// A result of 0 indicates an unknown ID. Other results follow the specific transaction.
pub fn purchase(w: &mut World, id: u32) -> u32 {
    let plan = match review(w, id) {
        Ok(plan) => plan,
        Err(code) => return code,
    };
    match plan {
        Plan::Bench(pockets) => {
            w.pockets = pockets;
            w.bench_location = 1;
        }
        Plan::Expansion => w.apply_cottage_expansion(),
        Plan::Decor => w.room_decor = 1,
        Plan::Path => w.path_permit = true,
        Plan::Wardrobe => w.wardrobe = 1,
        Plan::Pocket => w.pockets.expand(),
        Plan::Mira(site) => w.mira_site = site,
        Plan::Rug => w.woven_rug = 1,
        Plan::Table => w.side_table = 1,
        Plan::Seat => w.window_seat = 1,
        Plan::Fence => w.fence_owned = true,
        Plan::Pier => w.north_pier = true,
        Plan::Storage => w.storage_expanded = true,
    }
    1
}
pub fn preview(w: &World, id: u32) -> u32 {
    review(w, id).map_or_else(|code| code, |_| 1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn immutable_review_matches_actual_purchase_and_never_changes_portable_bytes() {
        let fixtures = [
            include_str!("../../../web/tests/fixtures/side-table-counter.hex"),
            include_str!("../../../web/tests/fixtures/dw67-mail-counter.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex"),
        ];
        for fixture in fixtures {
            let w = World::load_hex(fixture.trim()).unwrap();
            let baseline = w.save_hex();
            for id in 0..=COUNT as u32 {
                let result = preview(&w, id);
                assert_eq!(w.save_hex(), baseline);
                let mut copy = w.clone();
                assert_eq!(purchase(&mut copy, id), result);
                if result == 1 {
                    assert_eq!(preview(&copy, id), 3);
                } else {
                    assert_eq!(copy.save_hex(), baseline);
                }
            }
        }
    }
    #[test]
    fn catalog_never_mutates_on_preview_and_uses_current_context() {
        let mut w = World::new(42);
        let before = w.clone();
        for id in 0..COUNT as u32 {
            assert_eq!(preview(&w, id), 2);
            assert_eq!(purchase(&mut w, id), 2);
        }
        assert_eq!(preview(&w, 13), 0);
        assert_eq!(purchase(&mut w, 13), 0);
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
        assert_eq!(preview(&w, 11), 4);
        assert_eq!(w, before);
    }
}
