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
    "DAILY CARE",
    "TIDEGLASS SEASONS",
    "NORTHLIGHT CATCH",
    "PIER BUILDER",
    "FISH VARIETY",
];
const SPECIES: [&str; 6] = [
    "SILVERFIN",
    "MOONSTRIPE",
    "FOSSIL",
    "CEDARWING",
    "AMBERMOTH",
    "COPPERWAKE",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JournalPanel {
    pub cursor: usize,
    pub museum: bool,
    progress: [u32; N],
    eligible: u32,
    claimed: u32,
    stamps: u32,
    discovery: [u32; 6],
    exhibits: u32,
    retained: [u16; 6],
    donation: [u32; 6],
    schedule: Option<u32>,
    portrait_mask: u32,
    friendship: [u16; 2],
}
impl JournalPanel {
    pub fn new(w: &World, cursor: usize, museum: bool) -> Self {
        Self {
            cursor: cursor.min(if museum { SPECIES.len() - 1 } else { N - 1 }),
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
                w.copperwake_caught(),
            ],
            exhibits: w.collection_mask(),
            retained: [
                w.pockets.fish(),
                w.pockets.moonstripe(),
                w.pockets.fossils(),
                w.pockets.insects(),
                w.pockets.moths(),
                w.pockets.copperwake(),
            ],
            schedule: None,
            portrait_mask: w.friendship_mementos(),
            friendship: [w.alder_friendship(), w.mira_friendship()],
            donation: if museum {
                [4, 5, 10, 12, 13, 20].map(|kind| w.donation_preview(kind))
            } else {
                [0; 6]
            },
        }
    }
    pub fn with_time(mut self, w: &World, time: driftwillow_world::calendar::CivilTime) -> Self {
        self.schedule = Some(w.wildlife_window_mask(time));
        self
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(if self.museum {
            SPECIES.len() as i32
        } else {
            N as i32
        }) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["JOURNAL  -  J OR ESC CLOSE".into()];
        if self.museum {
            lines.push("SPECIMEN     FOUND  HELD  EXHIBIT".into());
            for (i, label) in SPECIES.iter().enumerate() {
                let marker = if i == self.cursor { "-" } else { " " };
                let status = if self.exhibits & (1 << i) != 0 {
                    "DISPLAYED"
                } else {
                    match self.donation[i] {
                        1 => "DONATE ONE",
                        2 => "VISIT COUNTER",
                        3 => "EMPTY",
                        _ => "UNAVAILABLE",
                    }
                };
                lines.push(format!(
                    "{marker}{label:12} {:5}  {:3}  {status}",
                    self.discovery[i], self.retained[i]
                ));
            }
            if let Some(mask) = self.schedule {
                let window =
                    driftwillow_world::wildlife::SPECIMEN_WINDOWS[self.cursor].to_ascii_uppercase();
                lines.push(window);
                lines.push(
                    if mask & (1 << self.cursor) != 0 {
                        "WINDOW OPEN - FINDS NOT GUARANTEED"
                    } else {
                        "OUTSIDE THIS WINDOW"
                    }
                    .into(),
                );
            }
            lines.push("ENTER DONATE ONE AT COUNTER - NO COINS".into());
            lines.push("ARROWS SELECT  TAB MILESTONES".into());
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
            for (i, name) in ["ALDER", "MIRA"].iter().enumerate() {
                lines.push(format!(
                    "{name} PORTRAIT {}",
                    crate::resident::portrait_status(
                        self.friendship[i],
                        self.portrait_mask & (1 << i) != 0
                    )
                ));
            }
            lines.push("ARROWS SELECT  ENTER CLAIM  TAB EXHIBITS".into());
        }
        lines
    }
    pub fn activate(self, w: &mut World) -> u32 {
        if self.museum {
            Self::donate(w, self.cursor)
        } else {
            w.claim_milestone(self.cursor as u32)
        }
    }
    fn donate(w: &mut World, cursor: usize) -> u32 {
        match cursor {
            0 => w.donate_fish(4),
            1 => w.donate_fish(5),
            2 => w.donate_fossil(),
            3 => w.donate_insect(),
            4 => w.donate_moth(),
            5 => w.donate_fish(20),
            _ => 6,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journal_portraits_progress_is_independent_and_saved() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mira-portrait-ready.hex").trim(),
        )
        .unwrap();
        let lines = JournalPanel::new(&w, 0, false).lines();
        assert!(lines.iter().any(|l| l == "ALDER PORTRAIT 0/12"));
        assert!(lines.iter().any(|l| l == "MIRA PORTRAIT 11/12"));
        w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 2, 12, 12, 0).unwrap());
        assert_eq!(w.greet_mira(), 1);
        let lines = JournalPanel::new(&World::load(&w.save()).unwrap(), 0, false).lines();
        assert!(lines.iter().any(|l| l == "MIRA PORTRAIT EARNED"));
        assert!(lines.iter().any(|l| l == "ALDER PORTRAIT 0/12"));
    }
    #[test]
    fn native_field_window_uses_shared_live_clock_and_does_not_mutate() {
        let mut w = World::new(42);
        let t = driftwillow_world::calendar::CivilTime::new(2027, 7, 1, 7, 59).unwrap();
        w.refresh_day(t);
        let before = w.save_hex();
        let dawn = JournalPanel::new(&w, 5, true).with_time(&w, t).lines();
        assert!(dawn.iter().any(|l| l.contains("WINDOW OPEN")));
        assert!(dawn.iter().any(|l| l.contains("JUNE-AUGUST")));
        let day = driftwillow_world::calendar::CivilTime::new(2027, 7, 1, 8, 0).unwrap();
        let later = JournalPanel::new(&w, 5, true).with_time(&w, day).lines();
        assert!(later.iter().any(|l| l.contains("OUTSIDE THIS WINDOW")));
        assert_eq!(w.save_hex(), before);
    }
    #[test]
    fn native_copperwake_journal_preserves_discovery_and_unique_exhibit() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-counter.hex").trim(),
        )
        .unwrap();
        let panel = JournalPanel::new(&w, 5, true);
        assert!(panel.lines()[7].contains("COPPERWAKE"));
        assert!(panel.lines()[7].contains("DONATE ONE"));
        assert_eq!(panel.activate(&mut w), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.collection_mask(), 32);
        assert!(JournalPanel::new(&w, 5, true).lines()[7].contains("DISPLAYED"));
        assert_eq!(panel.activate(&mut w), 4);
    }
    #[test]
    fn new_native_journal_entries_claim_real_pier_and_event_stamps() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let pier = JournalPanel::new(&w, 13, false);
        assert!(pier.lines()[14].contains("PIER BUILDER"));
        assert_eq!(pier.activate(&mut w), 1);
        assert_eq!(pier.activate(&mut w), 2);
        let t = driftwillow_world::calendar::CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        assert_eq!(w.claim_catch_day(t, 20270117), 1);
        let catch_day = JournalPanel::new(&w, 12, false);
        assert!(catch_day.lines()[13].contains("NORTHLIGHT CATCH"));
        assert_eq!(catch_day.activate(&mut w), 1);
        assert_eq!(catch_day.activate(&mut w), 2);
        let save = w.save();
        assert_eq!(World::load(&save).unwrap().save(), save);
        assert_eq!(w.island_stamps(), 2);
        assert_eq!(w.balance(), 460);
    }
    #[test]
    fn native_journal_claims_once_and_collections_use_actual_donations() {
        let mut w = World::new(42);
        let empty = JournalPanel::new(&w, 99, false);
        assert_eq!(empty.cursor, 14);
        assert_eq!(empty.moved(1), 0);
        assert_eq!(empty.activate(&mut w), 0);
        assert!(empty.lines()[1].contains("IN PROGRESS"));
        let mut earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        let ready = JournalPanel::new(&earned, 5, false);
        assert!(ready.lines()[6].contains("CLAIM"));
        assert_eq!(ready.activate(&mut earned), 1);
        assert_eq!(ready.activate(&mut earned), 2);
        let claimed = JournalPanel::new(&earned, 5, false);
        assert!(claimed.lines()[6].contains("CLAIMED"));
        assert_eq!(claimed.stamps, 1);
        let mut exhibit =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw22-donation.hex").trim())
                .unwrap();
        exhibit.x = 13500;
        exhibit.z = 14250;
        exhibit.facing = (0, -1);
        let museum = JournalPanel::new(&exhibit, 0, true);
        assert!(museum.lines()[4].contains("DISPLAYED"));
        assert!(museum.lines()[2].contains("EMPTY"));
        assert_eq!(JournalPanel::new(&w, 0, true).activate(&mut w), 2);
    }
    #[test]
    fn selected_specimens_are_donated_once_without_coins() {
        use driftwillow_world::{
            calendar::CivilTime, crafting::Craft, fishing::FishAction, pockets::Item,
        };
        let mut w = World::new(42);
        assert_eq!(JournalPanel::donate(&mut w, 6), 6);
        assert_eq!(JournalPanel::new(&w, 99, true).moved(1), 0);
        assert!(JournalPanel::new(&w, 0, true).lines()[2].contains("VISIT COUNTER"));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.pockets.insert(Item::Twig, 5));
        assert_eq!(w.craft_rod(), Craft::Built);
        assert_eq!(w.toggle_rod(), 1);
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        for (hour, landed) in [(12, FishAction::Landed), (23, FishAction::MoonstripeLanded)] {
            let t = CivilTime::new(2027, 1, 1, hour, 0).unwrap();
            assert_eq!(w.fish_action_at(t), FishAction::Cast);
            for _ in 0..200 {
                if w.fishing().status() == 2 {
                    break;
                }
                w.step(0, 0, false);
            }
            assert_eq!(w.fish_action_at(t), landed);
        }
        assert_eq!(w.toggle_rod(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        for i in 0..2 {
            let before = w.clone();
            let p = JournalPanel::new(&w, i, true);
            assert_eq!(w, before);
            assert!(p.lines()[i + 2].contains("DONATE ONE"));
            assert_eq!(p.activate(&mut w), 1);
            assert_eq!(p.activate(&mut w), 4);
            assert_eq!(w.balance(), 0);
            assert!(JournalPanel::new(&w, i, true).lines()[i + 2].contains("DISPLAYED"));
        }
        for (raw, i) in [
            (
                include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex"),
                2,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex"),
                3,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw26-moth-counter.hex"),
                4,
            ),
        ] {
            let mut w = World::load_hex(raw.trim()).unwrap();
            let balance = w.balance();
            let p = JournalPanel::new(&w, i, true);
            assert!(p.lines()[i + 2].contains("DONATE ONE"));
            assert_eq!(p.activate(&mut w), 1);
            assert_eq!(w.balance(), balance);
            assert_ne!(w.collection_mask() & (1 << i), 0);
            assert_eq!(p.activate(&mut w), 4);
            assert_eq!(World::load_hex(&w.save_hex()).unwrap(), w);
        }
        let mut invalid = World::new(42);
        invalid.x = 13500;
        invalid.z = 14250;
        invalid.facing = (0, -1);
        assert!(invalid.pockets.insert(Item::Fish, 1));
        assert!(JournalPanel::new(&invalid, 0, true).lines()[2].contains("UNAVAILABLE"));
    }
}
