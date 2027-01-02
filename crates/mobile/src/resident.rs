//! Native neighbor review uses the shared daily ledger and current local clock.
use driftwillow_world::{World, calendar::CivilTime};
pub const GIFTS: [u32; 3] = [1, 6, 8];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResidentReview {
    pub resident: u32,
    pub day: u32,
    pub line: u32,
    pub friendship: u32,
    pub gifts: [u32; 3],
    pub errand: u32,
    pub errand_kind: u32,
    pub reward: u32,
}
fn gift(w: &mut World, resident: u32, item: u32) -> u32 {
    match (resident, item) {
        (1, 1) => w.gift_alder_shell(),
        (1, 6) => w.gift_alder_flower(),
        (1, 8) => w.gift_alder_fruit(),
        (2, 1 | 6 | 8) => w.gift_mira(item),
        _ => 0,
    }
}
impl ResidentReview {
    pub fn of(w: &World, time: CivilTime) -> Self {
        let resident = w.facing_resident();
        if resident == 0 {
            return Self::default();
        }
        Self {
            resident,
            day: w.daily_key(),
            line: w.resident_line(time),
            friendship: u32::from(if resident == 2 {
                w.mira_friendship()
            } else {
                w.alder_friendship()
            }),
            gifts: GIFTS.map(|item| w.gift_preview(resident, item)),
            errand: w.mira_errand_status(),
            errand_kind: w.mira_errand_kind(),
            reward: w.mira_errand_reward(),
        }
    }
}
/// Refuse a stale review if the player turned away or the daily clock advanced.
pub fn gift_reviewed(w: &mut World, resident: u32, day: u32, item: u32) -> u32 {
    if resident == 0 || w.facing_resident() != resident || w.daily_key() != day {
        return 4;
    }
    gift(w, resident, item)
}
/// A reviewed errand cannot switch from acceptance to delivery, or to another day.
pub fn errand_reviewed(w: &mut World, day: u32, expected: u32, kind: u32) -> u32 {
    if w.daily_key() != day || w.mira_errand_status() != expected || w.mira_errand_kind() != kind {
        return 2;
    }
    match expected {
        1 => w.accept_mira_errand(),
        2 => w.complete_mira_errand(),
        _ => 2,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{Feature, Pickup};
    fn gather_shell(w: &mut World) {
        let anchor = (w.x, w.z, w.facing);
        let (x, z) = (0..32)
            .flat_map(|z| (0..32).map(move |x| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * 1000 + 500;
        w.z = z * 1000 + 500;
        assert_eq!(w.pickup(), Pickup::Collected);
        (w.x, w.z, w.facing) = anchor;
    }
    #[test]
    fn native_commit_dispatch_rejects_unavailable_gifts() {
        let mut w = World::new(42);
        let before = w.save_hex();
        for kind in GIFTS {
            assert_eq!(gift(&mut w, 1, kind), 4);
            assert_eq!(gift(&mut w, 2, kind), 4);
        }
        assert_eq!(gift(&mut w, 0, 1), 0);
        assert_eq!(w.save_hex(), before);
    }
    #[test]
    fn real_gift_review_matches_current_neighbor_and_day() {
        let time = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut w = World::new(42);
        w.refresh_day(time);
        assert_eq!(ResidentReview::of(&w, time), ResidentReview::default());
        assert_eq!(gift_reviewed(&mut w, 0, 20270101, 1), 4);
        gather_shell(&mut w);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.greet_alder(), 1);
        let before = w.clone();
        let r = ResidentReview::of(&w, time);
        assert_eq!(r.resident, 1);
        assert_eq!(r.gifts, [1, 3, 3]);
        assert_eq!(r.friendship, 1);
        assert_eq!(r.day, 20270101);
        assert_eq!(w, before);
        assert_eq!(gift_reviewed(&mut w, 2, r.day, 1), 4);
        assert_eq!(gift_reviewed(&mut w, 1, r.day - 1, 1), 4);
        assert_eq!(gift_reviewed(&mut w, 1, r.day, 2), 0);
        assert_eq!(w, before);
        assert_eq!(gift_reviewed(&mut w, 1, r.day, 1), 1);
        assert_eq!(gift_reviewed(&mut w, 1, r.day, 1), 2);
        assert_eq!(w.alder_friendship(), 3);
        assert_eq!(w.balance(), before.balance());
    }
    #[test]
    fn mira_errand_review_never_auto_delivers_or_pays_twice() {
        let time = CivilTime::new(2027, 1, 3, 12, 0).unwrap();
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex").trim(),
        )
        .unwrap();
        w.refresh_day(time);
        assert_eq!(w.greet_mira(), 1);
        let offered = ResidentReview::of(&w, time);
        assert_eq!(offered.resident, 2);
        assert_eq!(offered.errand, 1);
        assert_eq!(offered.errand_kind, 1);
        assert_eq!(offered.reward, 100);
        assert_eq!(errand_reviewed(&mut w, offered.day - 1, 1, 1), 2);
        assert_eq!(errand_reviewed(&mut w, offered.day, 2, 1), 2);
        assert_eq!(errand_reviewed(&mut w, offered.day, 1, 2), 2);
        assert_eq!(errand_reviewed(&mut w, offered.day, 1, 1), 1);
        assert_eq!(errand_reviewed(&mut w, offered.day, 1, 1), 2);
        gather_shell(&mut w);
        let before = w.balance();
        let delivery = ResidentReview::of(&w, time);
        assert_eq!(delivery.errand, 2);
        assert_eq!(errand_reviewed(&mut w, delivery.day, 2, 1), 1);
        assert_eq!(w.balance(), before + 100);
        assert_eq!(errand_reviewed(&mut w, delivery.day, 2, 1), 2);
        assert_eq!(errand_reviewed(&mut w, delivery.day, 3, 1), 2);
        gather_shell(&mut w);
        assert_eq!(gift_reviewed(&mut w, 2, delivery.day, 1), 1);
        assert_eq!(gift_reviewed(&mut w, 2, delivery.day, 1), 2);
    }
}
