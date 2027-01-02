//! Read-only native home chest review, with a stale-selection check before transfer.
use driftwillow_world::World;
pub const KINDS: [u32; 12] = [1, 2, 6, 8, 4, 5, 10, 12, 13, 16, 18, 20];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageReview {
    pub at_chest: bool,
    pub held: [u16; 12],
    pub stored: [u16; 12],
    pub total: u32,
    pub capacity: u32,
}
impl StorageReview {
    pub fn of(w: &World) -> Self {
        let p = &w.pockets;
        let stored = KINDS.map(|kind| w.stored_material(kind));
        Self {
            at_chest: w.at_storage(),
            held: [
                p.count(),
                p.twigs(),
                p.flowers(),
                p.fruit(),
                p.fish(),
                p.moonstripe(),
                p.fossils(),
                p.insects(),
                p.moths(),
                p.stones(),
                p.wood(),
                p.copperwake(),
            ],
            stored,
            total: stored.into_iter().map(u32::from).sum(),
            capacity: u32::from(w.storage_capacity()),
        }
    }
    /// Pack the exact source/destination counts and total occupancy, not a hash.
    pub fn expectation(self, kind: u32) -> Option<u64> {
        let index = KINDS.iter().position(|&item| item == kind)?;
        Some(
            u64::from(self.held[index])
                | (u64::from(self.stored[index]) << 16)
                | (u64::from(self.total) << 32),
        )
    }
}
/// Coherent v4 review: v3's 27 words followed by twelve deposit maxima
/// and twelve withdrawal maxima, in the same stable material order.
pub fn maximum_review(w: &World) -> [u32; 51] {
    let r = StorageReview::of(w);
    let mut words = [0u32; 51];
    words[0] = u32::from(r.at_chest);
    words[1] = r.total;
    words[26] = r.capacity;
    for (i, kind) in KINDS.into_iter().enumerate() {
        words[2 + i] = u32::from(r.held[i]);
        words[14 + i] = u32::from(r.stored[i]);
        words[27 + i] = w.storage_max_transfer(kind, true);
        words[39 + i] = w.storage_max_transfer(kind, false);
    }
    words
}
pub fn preview(w: &World, kind: u32, count: u32, deposit: bool) -> u32 {
    w.storage_preview(kind, count, deposit)
}
/// Existing World results 1..6; 7 means the previously displayed counts changed.
pub fn transfer_reviewed(
    w: &mut World,
    kind: u32,
    count: u32,
    deposit: bool,
    expected: u64,
) -> u32 {
    if !w.at_storage() {
        return 2;
    }
    if !(1..=u32::from(w.storage_capacity())).contains(&count) {
        return 3;
    }
    let Some(current) = StorageReview::of(w).expectation(kind) else {
        return 3;
    };
    if current != expected {
        return 7;
    }
    w.storage_transfer(kind, count, deposit)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copperwake_chest_preserves_exact_review_and_total() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-chest.hex").trim(),
        )
        .unwrap();
        let r = StorageReview::of(&w);
        assert_eq!(r.held[11], 1);
        assert_eq!(r.stored[11], 0);
        let expected = r.expectation(20).unwrap();
        assert_eq!(transfer_reviewed(&mut w, 20, 1, true, expected), 1);
        let r = StorageReview::of(&w);
        assert_eq!(r.held[11], 0);
        assert_eq!(r.stored[11], 1);
        assert_eq!(r.total, 1);
        assert_eq!(transfer_reviewed(&mut w, 20, 1, false, expected), 7);
        assert_eq!(
            transfer_reviewed(&mut w, 20, 1, false, r.expectation(20).unwrap()),
            1
        );
    }
    #[test]
    fn native_chest_review_and_transfer_preserve_exact_material_ledger() {
        let mut w = World::new(42);
        let fresh = StorageReview::of(&w);
        assert!(!fresh.at_chest);
        assert_eq!(fresh.total, 0);
        assert_eq!(fresh.expectation(3), None);
        assert_eq!(preview(&w, 1, 1, false), 2);
        assert_eq!(transfer_reviewed(&mut w, 1, 1, false, 0), 2);
        for (fixture, kind) in [
            (
                include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex"),
                1,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
                6,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
                8,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw40-wildlife.hex"),
                4,
            ),
        ] {
            let mut w = World::load_hex(fixture.trim()).unwrap();
            let before = w.clone();
            let review = StorageReview::of(&w);
            assert!(review.at_chest);
            assert!(review.total > 0);
            let expected = review.expectation(kind).unwrap();
            assert_eq!(preview(&w, kind, 1, false), 1);
            assert_eq!(w, before);
            assert_eq!(transfer_reviewed(&mut w, kind, 0, false, expected), 3);
            assert_eq!(transfer_reviewed(&mut w, kind, 101, false, expected), 3);
            assert_eq!(transfer_reviewed(&mut w, 3, 1, false, expected), 3);
            assert_eq!(transfer_reviewed(&mut w, kind, 1, false, expected ^ 1), 7);
            assert_eq!(w, before);
            assert_eq!(transfer_reviewed(&mut w, kind, 1, false, expected), 1);
            assert_eq!(transfer_reviewed(&mut w, kind, 1, false, expected), 7);
            let changed = StorageReview::of(&w).expectation(kind).unwrap();
            assert_eq!(preview(&w, kind, 1, true), 1);
            assert_eq!(transfer_reviewed(&mut w, kind, 1, true, changed), 1);
            assert_eq!(w, before);
        }
    }
}
