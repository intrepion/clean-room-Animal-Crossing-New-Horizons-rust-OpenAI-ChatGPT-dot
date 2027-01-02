//! Original contextual conversations with explicit, ledger-backed daily gifts and errands.
use driftwillow_world::{World, calendar::CivilTime};
pub(crate) fn portrait_status(points: u16, earned: bool) -> String {
    if earned {
        "EARNED".into()
    } else {
        let target = driftwillow_world::resident::MEMENTO_THRESHOLD;
        format!("{}/{}", points.min(target), target)
    }
}
const GIFTS: [u32; 3] = [1, 6, 8];
const LABELS: [&str; 3] = ["OFFER SHELL", "OFFER DAWNBELL", "OFFER SUNPEAR"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResidentPanel {
    pub cursor: usize,
    pub resident: u32,
    line: u32,
    friendship: u16,
    portrait: bool,
    gifts: [u32; 3],
    errand: u32,
    day: u32,
    reward: u32,
    kind: u32,
}
impl ResidentPanel {
    pub fn greet(w: &mut World) -> u32 {
        match w.facing_resident() {
            1 => w.greet_alder(),
            2 => w.greet_mira(),
            _ => 0,
        }
    }
    pub fn new(w: &World, time: CivilTime, cursor: usize) -> Self {
        let resident = w.facing_resident();
        Self {
            cursor: cursor.min(if resident == 2 { 3 } else { 2 }),
            resident,
            line: w.conversation_code(time),
            friendship: if resident == 2 {
                w.mira_friendship()
            } else {
                w.alder_friendship()
            },
            portrait: w.friendship_mementos() & (if resident == 2 { 2 } else { 1 }) != 0,
            gifts: GIFTS.map(|kind| w.gift_preview(resident, kind)),
            errand: w.mira_errand_status(),
            day: w.daily_key(),
            reward: w.mira_errand_reward(),
            kind: w.mira_errand_kind(),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(if self.resident == 2 { 4 } else { 3 }) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let name = if self.resident == 2 {
            "MIRA SEDGE"
        } else {
            "ALDER FINCH"
        };
        let text = driftwillow_world::resident::dialogue_text(self.resident, self.line)
            .unwrap_or("")
            .to_ascii_uppercase();
        let mut out = vec![format!("{name}  -  ESC CLOSE")];
        let mut line = String::new();
        for word in text.split_whitespace() {
            if !line.is_empty() && line.len() + word.len() + 1 > 36 {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
        out.push(format!(
            "FRIENDSHIP {}/100  PORTRAIT {}",
            self.friendship,
            portrait_status(self.friendship, self.portrait)
        ));
        for (i, label) in LABELS.iter().enumerate() {
            let mark = if self.cursor == i { "-" } else { " " };
            let status = match self.gifts[i] {
                1 => "READY",
                2 => "ALREADY GIFTED",
                3 => "NO ITEM",
                4 => "NOT AVAILABLE",
                5 => "MAX FRIENDSHIP",
                _ => "UNAVAILABLE",
            };
            out.push(format!("{mark}{label:17} {status}"));
        }
        if self.resident == 2 {
            let marker = if self.cursor == 3 { "-" } else { " " };
            let kind = driftwillow_world::errands::errand_name(self.kind)
                .unwrap_or("item")
                .to_ascii_uppercase();
            let task = match self.errand {
                1 => "ACCEPT",
                2 => "DELIVER",
                3 => "COMPLETED",
                _ => "UNAVAILABLE",
            };
            out.push(format!(
                "{marker}ERRAND {task} {kind}  {} COINS",
                self.reward
            ));
        }
        out.push("ARROWS SELECT  ENTER CONFIRM".into());
        out
    }
    fn gift(w: &mut World, resident: u32, kind: u32) -> u32 {
        match (resident, kind) {
            (1, 1) => w.gift_alder_shell(),
            (1, 6) => w.gift_alder_flower(),
            (1, 8) => w.gift_alder_fruit(),
            (2, _) => w.gift_mira(kind),
            _ => 0,
        }
    }
    pub fn activate(self, w: &mut World) -> u32 {
        if w.facing_resident() != self.resident {
            return 4;
        }
        match self.cursor {
            0..=2 => Self::gift(w, self.resident, GIFTS[self.cursor]),
            _ => w.reviewed_mira_errand(self.day, self.errand, self.kind),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portrait_progress_updates_from_real_greeting_and_is_read_only() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mira-portrait-ready.hex").trim(),
        )
        .unwrap();
        let t = CivilTime::new(2027, 2, 12, 12, 0).unwrap();
        let before = w.save_hex();
        assert!(
            ResidentPanel::new(&w, t, 0)
                .lines()
                .iter()
                .any(|l| l.contains("PORTRAIT 11/12"))
        );
        assert_eq!(w.save_hex(), before);
        w.refresh_day(t);
        assert_eq!(ResidentPanel::greet(&mut w), 1);
        assert!(
            ResidentPanel::new(&w, t, 0)
                .lines()
                .iter()
                .any(|l| l.contains("PORTRAIT EARNED"))
        );
        assert_eq!(portrait_status(15, false), "12/12");
    }
    #[test]
    fn native_commit_dispatch_rejects_unavailable_gifts() {
        let mut w = World::new(42);
        let before = w.save_hex();
        for kind in GIFTS {
            assert_eq!(ResidentPanel::gift(&mut w, 1, kind), 4);
            assert_eq!(ResidentPanel::gift(&mut w, 2, kind), 4);
        }
        assert_eq!(ResidentPanel::gift(&mut w, 0, 1), 0);
        assert_eq!(w.save_hex(), before);
    }
    #[test]
    fn native_banter_displays_shared_text_without_mutation() {
        let mut w = World::new(42);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        for day in 1..=3 {
            let t = CivilTime::new(2027, 7, day, 12, 0).unwrap();
            w.refresh_day(t);
            let before = w.save_hex();
            let panel = ResidentPanel::new(&w, t, 0);
            let lines = panel.lines();
            let expected = driftwillow_world::resident::dialogue_text(1, w.conversation_code(t))
                .unwrap()
                .to_ascii_uppercase();
            let end = lines
                .iter()
                .position(|l| l.starts_with("FRIENDSHIP"))
                .unwrap();
            assert_eq!(lines[1..end].join(" "), expected);
            assert!(lines[1..end].iter().all(|l| l.len() <= 36));
            assert_eq!(w.save_hex(), before);
        }
    }
    #[test]
    fn real_greeting_gift_and_errand_are_independent_and_atomic() {
        use driftwillow_world::{Feature, Pickup};
        let time = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut w = World::new(42);
        assert_eq!(ResidentPanel::greet(&mut w), 0);
        assert_eq!(ResidentPanel::new(&w, time, 0).lines().len(), 7);
        w.refresh_day(time);
        let tile = (0..32)
            .flat_map(|z| (0..32).map(move |x| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = tile.0 * 1000 + 500;
        w.z = tile.1 * 1000 + 500;
        assert_eq!(w.pickup(), Pickup::Collected);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(ResidentPanel::greet(&mut w), 1);
        assert_eq!(ResidentPanel::greet(&mut w), 2);
        let gift = ResidentPanel::new(&w, time, 0);
        assert_eq!(gift.moved(-1), 2);
        assert!(
            gift.lines()
                .iter()
                .any(|line| line.contains("OFFER SHELL") && line.contains("READY"))
        );
        assert_eq!(gift.activate(&mut w), 1);
        assert_eq!(gift.activate(&mut w), 2);
        assert!(
            ResidentPanel::new(&w, time, 0)
                .lines()
                .iter()
                .any(|line| line.contains("OFFER SHELL") && line.contains("ALREADY GIFTED"))
        );
        assert_eq!(w.alder_friendship(), 3);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(gift.activate(&mut w), 4);
        let mut mira = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex").trim(),
        )
        .unwrap();
        let p = ResidentPanel::new(&mira, time, 3);
        assert_eq!(p.resident, 2);
        assert_eq!(p.moved(1), 0);
        assert!(
            p.lines()
                .iter()
                .any(|line| line.contains("ERRAND") && line.contains("DELIVER"))
        );
        // A new local day offers a fresh, explicitly accepted shell errand.
        let future = CivilTime::new(2027, 1, 3, 12, 0).unwrap();
        mira.refresh_day(future);
        assert_eq!(ResidentPanel::greet(&mut mira), 1);
        let offered = ResidentPanel::new(&mira, future, 3);
        assert!(
            offered
                .lines()
                .iter()
                .any(|line| line.contains("ERRAND") && line.contains("ACCEPT"))
        );
        assert_eq!(offered.activate(&mut mira), 1);
        assert_eq!(offered.activate(&mut mira), 2);
        let anchor = (mira.x, mira.z, mira.facing);
        let tile = (0..32)
            .flat_map(|z| (0..32).map(move |x| (x, z)))
            .find(|&(x, z)| mira.cell(x, z).feature == Feature::Shell)
            .unwrap();
        mira.x = tile.0 * 1000 + 500;
        mira.z = tile.1 * 1000 + 500;
        assert_eq!(mira.pickup(), Pickup::Collected);
        (mira.x, mira.z, mira.facing) = anchor;
        let before = mira.balance();
        let delivery = ResidentPanel::new(&mira, future, 3);
        assert_eq!(delivery.activate(&mut mira), 1);
        assert_eq!(mira.balance(), before + 100);
        assert_eq!(delivery.activate(&mut mira), 2);
        let completed = ResidentPanel::new(&mira, future, 3);
        assert!(
            ResidentPanel::new(&mira, future, 0)
                .lines()
                .iter()
                .any(|line| line.starts_with(" ERRAND"))
        );
        assert!(
            completed
                .lines()
                .iter()
                .any(|line| line.contains("ERRAND") && line.contains("COMPLETED"))
        );
        let mut unavailable = completed;
        unavailable.errand = 0;
        unavailable.kind = 0;
        assert!(
            unavailable
                .lines()
                .iter()
                .any(|line| line.contains("ERRAND") && line.contains("UNAVAILABLE"))
        );
        let ready = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw45-completed-twig.hex").trim(),
        )
        .unwrap();
        assert!(
            ResidentPanel::new(&ready, time, 3)
                .lines()
                .iter()
                .any(|line| line.contains("ERRAND") && line.contains("TWIG"))
        );
        let mut labels = ResidentPanel::new(&w, time, 0);
        labels.gifts = [3, 4, 5];
        labels.lines();
    }
}
