//! Review one retained kind at a time against the authoritative cottage ledger.
//! A changed quantity cannot produce the same quote for a single fixed-price kind.
use driftwillow_world::{Action, World};
pub const SALE_KINDS: u32 = 11;
pub fn sale_quote(w: &World, kind: u32) -> u32 {
    if kind >= SALE_KINDS {
        return 0;
    }
    w.sale_quote(1 << kind)
}
pub fn sell_reviewed(w: &mut World, kind: u32, expected: u32) -> u32 {
    if w.interact() != Action::House {
        return 2;
    }
    if kind >= SALE_KINDS {
        return 5;
    }
    let current = sale_quote(w, kind);
    if current != expected {
        return 6;
    }
    w.sell_bundle(1 << kind)
}
/// Stable pocket item IDs: silverfin, moonstripe, fossil, cedarwing, amber moth.
pub fn donate(w: &mut World, item: u32) -> u32 {
    match item {
        4 | 5 | 20 => w.donate_fish(item),
        10 => w.donate_fossil(),
        12 => w.donate_insect(),
        13 => w.donate_moth(),
        _ => 0,
    }
}
pub fn donation_preview(w: &World, item: u32) -> u32 {
    if matches!(item, 4 | 5 | 10 | 12 | 13 | 20) {
        w.donation_preview(item)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at_counter(fixture: &str) -> World {
        let mut w = World::load_hex(fixture.trim()).unwrap();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w
    }
    #[test]
    fn review_at_counter_matches_exact_retained_kind_and_refuses_stale_quotes() {
        let mut w = World::new(42);
        assert_eq!(sale_quote(&w, 0), 0);
        assert_eq!(sell_reviewed(&mut w, 0, 40), 2);
        w = at_counter(include_str!(
            "../../../web/tests/fixtures/v0.22-sold-retained.hex"
        ));
        assert_eq!(sale_quote(&w, 11), 0);
        assert_eq!(sell_reviewed(&mut w, 11, 0), 5);
        assert_eq!(sale_quote(&w, 0), 40);
        assert_eq!(sale_quote(&w, 9), 0);
        let before = w.clone();
        assert_eq!(sell_reviewed(&mut w, 0, 80), 6);
        assert_eq!(sell_reviewed(&mut w, 9, 0), 3);
        assert_eq!(w, before);
        assert_eq!(sell_reviewed(&mut w, 0, 40), 1);
        assert_eq!(w.balance(), before.balance() + 40);
        let after = w.clone();
        assert_eq!(sell_reviewed(&mut w, 0, 40), 6);
        assert_eq!(w, after);
    }
    #[test]
    fn copperwake_trade_and_unique_exhibit_use_real_caught_fish() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(sale_quote(&w, 10), 520);
        assert_eq!(donation_preview(&w, 20), 1);
        assert_eq!(donate(&mut w, 20), 1);
        assert_eq!(sell_reviewed(&mut w, 10, 520), 6);
        assert_eq!(sell_reviewed(&mut w, 10, 260), 1);
        assert_eq!(w.balance(), 260);
        assert_eq!(w.collection_mask(), 32);
    }
    #[test]
    fn exhibit_previews_match_real_donations_and_have_no_coin_reward() {
        let mut w = World::new(42);
        assert_eq!(donation_preview(&w, 0), 0);
        assert_eq!(donate(&mut w, 0), 0);
        for id in [4, 5, 10, 12, 13, 20] {
            assert_eq!(donation_preview(&w, id), 2);
        }
        for (id, fixture) in [
            (
                10,
                include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex"),
            ),
            (
                12,
                include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex"),
            ),
            (
                13,
                include_str!("../../../web/tests/fixtures/dw26-moth-counter.hex"),
            ),
        ] {
            let mut w = at_counter(fixture);
            let before = w.clone();
            assert_eq!(donation_preview(&w, id), 1);
            assert_eq!(w, before);
            assert_eq!(donate(&mut w, id), 1);
            assert_eq!(w.balance(), before.balance());
            assert_eq!(donation_preview(&w, id), 4);
            let after = w.clone();
            assert_eq!(donate(&mut w, id), 4);
            assert_eq!(w, after);
        }
    }
}
