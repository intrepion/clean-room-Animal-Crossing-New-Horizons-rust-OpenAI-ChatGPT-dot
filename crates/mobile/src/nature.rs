//! Read-only field guide based on the authoritative lifetime and inventory ledger.
//! The guide does not discover, donate, release, or consume specimens.
use driftwillow_world::World;

pub const KINDS: [u32; 5] = [4, 5, 10, 12, 13];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NatureEntry {
    pub kind: u32,
    pub lifetime: u32,
    pub held: u32,
    pub stored: u32,
    pub donated: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NatureReview {
    pub entries: [NatureEntry; 5],
    pub day: u32,
    pub discovered: u32,
    pub exhibited: u32,
}
impl NatureReview {
    pub fn of(w: &World) -> Self {
        let lifetime = [
            w.fish_caught(),
            w.moonstripe_caught(),
            w.fossils_gathered(),
            w.insects_caught(),
            w.moths_caught(),
        ];
        let held = [
            w.pockets.fish(),
            w.pockets.moonstripe(),
            w.pockets.fossils(),
            w.pockets.insects(),
            w.pockets.moths(),
        ];
        let donated = [
            w.fish_donated(4),
            w.fish_donated(5),
            w.fossil_donated(),
            w.insect_donated(),
            w.moth_donated(),
        ];
        let entries = std::array::from_fn(|i| NatureEntry {
            kind: KINDS[i],
            lifetime: lifetime[i],
            held: u32::from(held[i]),
            stored: u32::from(w.stored_material(KINDS[i])),
            donated: donated[i],
        });
        Self {
            entries,
            day: w.daily_key(),
            discovered: lifetime.into_iter().map(|n| u32::from(n != 0)).sum(),
            exhibited: donated.into_iter().map(u32::from).sum(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guide_preserves_real_discoveries_and_permanent_exhibits() {
        let empty = World::new(42);
        let guide = NatureReview::of(&empty);
        assert_eq!(guide.discovered, 0);
        assert_eq!(guide.exhibited, 0);
        for (i, entry) in guide.entries.into_iter().enumerate() {
            assert_eq!(
                entry,
                NatureEntry {
                    kind: KINDS[i],
                    ..Default::default()
                }
            );
        }
        for (kind, fixture) in [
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
            let mut w = World::load_hex(fixture.trim()).unwrap();
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            let before = w.save_hex();
            let guide = NatureReview::of(&w);
            assert_eq!(w.save_hex(), before);
            let entry = guide.entries.into_iter().find(|e| e.kind == kind).unwrap();
            assert_eq!(entry.held, 1);
            assert!(entry.lifetime >= 1);
            assert!(!entry.donated);
            assert_eq!(crate::trade::donate(&mut w, kind), 1);
            let after = NatureReview::of(&w);
            let donated = after.entries.into_iter().find(|e| e.kind == kind).unwrap();
            assert_eq!(donated.held, 0);
            assert_eq!(donated.lifetime, entry.lifetime);
            assert!(donated.donated);
            assert_eq!(guide.discovered, after.discovered);
            assert_eq!(guide.exhibited + 1, after.exhibited);
            assert_eq!(
                NatureReview::of(&World::load_hex(&w.save_hex()).unwrap()),
                after
            );
        }
        let fish = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw28-fish-donation.hex").trim(),
        )
        .unwrap();
        let guide = NatureReview::of(&fish);
        assert!(guide.entries[0].donated);
        assert!(!guide.entries[1].donated);
        assert!(guide.entries[0].lifetime >= 1);
        assert_eq!(guide.day, fish.daily_key());
    }
}
