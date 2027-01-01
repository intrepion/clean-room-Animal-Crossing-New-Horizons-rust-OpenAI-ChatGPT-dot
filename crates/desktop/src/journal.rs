//! Native journal backed by the lifetime ledger; a stamp is never a UI-only award.
use driftwillow_world::{World, achievements::TARGETS};
const N: usize = TARGETS.len();
const LABELS: [&str; N] = [
    "SHORE WALKER",
    "PATIENT ANGLER",
    "GARDEN KEEPER",
    "ORCHARD PLANTER",
    "COLLECTION MAKER",
    "ROOM TO GROW",
    "GOOD NEIGHBOR",
    "STONE GATHERER",
    "TIMBER TENDER",
    "HELPING HAND",
];
const SPECIES: [&str; 5] = [
    "SILVERFIN",
    "MOONSTRIPE",
    "FOSSIL",
    "CEDARWING",
    "AMBERMOTH",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JournalPanel {
    pub cursor: usize,
    pub museum: bool,
    progress: [u32; N],
    eligible: u32,
    claimed: u32,
    stamps: u32,
    discovery: [u32; 5],
    exhibits: u32,
}
impl JournalPanel {
    pub fn new(w: &World, cursor: usize, museum: bool) -> Self {
        Self {
            cursor: cursor.min(N - 1),
            museum,
            progress: std::array::from_fn(|i| w.milestone_progress(i as u32)),
            eligible: w.milestone_mask(),
            claimed: w.milestone_claims(),
            stamps: w.island_stamps(),
            discovery: [
                w.fish_caught(),
                w.moonstripe_caught(),
                w.fossils_gathered(),
                w.insects_caught(),
                w.moths_caught(),
            ],
            exhibits: w.collection_mask(),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(N as i32) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["JOURNAL  -  J OR ESC CLOSE".into()];
        if self.museum {
            lines.push("DISCOVERED       DONATED".into());
            for (i, label) in SPECIES.iter().enumerate() {
                let status = if self.exhibits & (1 << i) != 0 {
                    "DISPLAYED"
                } else {
                    "EMPTY"
                };
                lines.push(format!("{label:12} {:5}  {status}", self.discovery[i]));
            }
            lines.push("TAB MILESTONES".into());
        } else {
            for (i, label) in LABELS.iter().enumerate() {
                let marker = if i == self.cursor { "-" } else { " " };
                let status = if self.claimed & (1 << i) != 0 {
                    "CLAIMED"
                } else if self.eligible & (1 << i) != 0 {
                    "CLAIM"
                } else {
                    "IN PROGRESS"
                };
                lines.push(format!(
                    "{marker}{label:17} {:5}/{}  {status}",
                    self.progress[i], TARGETS[i]
                ));
            }
            lines.push(format!("ISLAND STAMPS {}", self.stamps));
            lines.push("ARROWS SELECT  ENTER CLAIM  TAB EXHIBITS".into());
        }
        lines
    }
    pub fn claim(self, w: &mut World) -> u32 {
        if self.museum {
            0
        } else {
            w.claim_milestone(self.cursor as u32)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_journal_claims_once_and_collections_use_actual_donations() {
        let mut w = World::new(42);
        let empty = JournalPanel::new(&w, 99, false);
        assert_eq!(empty.cursor, 9);
        assert_eq!(empty.moved(1), 0);
        assert_eq!(empty.claim(&mut w), 0);
        assert!(empty.lines()[1].contains("IN PROGRESS"));
        let mut earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        let ready = JournalPanel::new(&earned, 5, false);
        assert!(ready.lines()[6].contains("CLAIM"));
        assert_eq!(ready.claim(&mut earned), 1);
        assert_eq!(ready.claim(&mut earned), 2);
        let claimed = JournalPanel::new(&earned, 5, false);
        assert!(claimed.lines()[6].contains("CLAIMED"));
        assert_eq!(claimed.stamps, 1);
        let exhibit =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw22-donation.hex").trim())
                .unwrap();
        let museum = JournalPanel::new(&exhibit, 0, true);
        assert!(museum.lines()[4].contains("DISPLAYED"));
        assert!(museum.lines()[2].contains("EMPTY"));
        assert_eq!(museum.claim(&mut earned), 0);
    }
}
