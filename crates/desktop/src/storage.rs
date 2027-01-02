//! Native home chest: explicitly review one real material and transfer quantity.
use driftwillow_world::World;
const KINDS: [u32; 12] = [1, 2, 6, 8, 4, 5, 10, 12, 13, 16, 18, 20];
const N: usize = KINDS.len();
const LABELS: [&str; N] = [
    "SHELL",
    "TWIG",
    "DAWNBELL",
    "SUNPEAR",
    "SILVERFIN",
    "MOONSTRIPE",
    "FOSSIL",
    "CEDARWING",
    "AMBERMOTH",
    "STONE",
    "WOOD",
    "COPPERWAKE",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoragePanel {
    pub cursor: usize,
    pub amount: u32,
    pub deposit: bool,
    held: [u16; N],
    stored: [u16; N],
    status: u32,
    capacity: u16,
    maximum: u32,
}
impl StoragePanel {
    pub fn new(w: &World, cursor: usize, amount: u32, deposit: bool) -> Self {
        let p = &w.pockets;
        let cursor = cursor.min(N - 1);
        let amount = amount.clamp(1, u32::from(w.storage_capacity()));
        Self {
            cursor,
            amount,
            deposit,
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
            stored: KINDS.map(|kind| w.stored_material(kind)),
            status: w.storage_preview(KINDS[cursor], amount, deposit),
            capacity: w.storage_capacity(),
            maximum: w.storage_max_transfer(KINDS[cursor], deposit),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(N as i32) as usize
    }
    pub fn quantity(self, delta: i32) -> u32 {
        (self.amount as i32 + delta).clamp(1, i32::from(self.capacity)) as u32
    }
    pub fn max_quantity(self) -> u32 {
        self.maximum
    }
    pub fn lines(self) -> Vec<String> {
        let total: u32 = self.stored.into_iter().map(u32::from).sum();
        let mut lines = vec![
            format!("HOME CHEST {total}/{}  -  ESC CLOSE", self.capacity),
            "MATERIAL      HELD  STORED".into(),
        ];
        for (i, label) in LABELS.iter().enumerate() {
            let mark = if i == self.cursor { "-" } else { " " };
            lines.push(format!(
                "{mark}{label:11} {:4}  {:4}",
                self.held[i], self.stored[i]
            ));
        }
        let direction = if self.deposit { "DEPOSIT" } else { "WITHDRAW" };
        lines.push(format!(
            "{direction} {} / MAX {}  {}",
            self.amount,
            self.maximum,
            status(self.status)
        ));
        lines.push("UP/DOWN SELECT  LEFT/RIGHT AMOUNT  PAGE 10".into());
        lines.push("TAB DIRECTION  SPACE MAX  ENTER TRANSFER".into());
        lines
    }
    pub fn activate(self, w: &mut World) -> u32 {
        w.storage_transfer(KINDS[self.cursor], self.amount, self.deposit)
    }
}
fn status(code: u32) -> &'static str {
    match code {
        1 => "READY",
        2 => "AT CHEST ONLY",
        3 => "INVALID",
        4 => "NOT ENOUGH",
        5 => "CHEST FULL",
        6 => "POCKET FULL",
        _ => "UNAVAILABLE",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_copperwake_chest_keeps_exact_material_count() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-chest.hex").trim(),
        )
        .unwrap();
        let panel = StoragePanel::new(&w, 11, 1, true);
        assert!(panel.lines()[13].contains("COPPERWAKE"));
        assert_eq!(panel.activate(&mut w), 1);
        assert_eq!(w.stored_material(20), 1);
        assert_eq!(w.pockets.copperwake(), 0);
        assert_eq!(StoragePanel::new(&w, 11, 1, false).activate(&mut w), 1);
        assert_eq!(w.pockets.copperwake(), 1);
    }
    #[test]
    fn stored_shells_and_wildlife_are_real_and_review_never_mutates_save() {
        let w = World::new(42);
        let p = StoragePanel::new(&w, 99, 0, true);
        assert_eq!(p.cursor, 11);
        assert_eq!(p.moved(1), 0);
        assert_eq!(p.quantity(-1), 1);
        assert_eq!(p.quantity(200), 100);
        assert!(p.lines()[14].contains("AT CHEST ONLY"));
        for code in 0..=6 {
            assert!(!status(code).is_empty());
        }
        for (fixture, cursor) in [
            (
                include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex"),
                0,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
                2,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
                3,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw40-wildlife.hex"),
                4,
            ),
        ] {
            let mut w = World::load_hex(fixture.trim()).unwrap();
            assert!(w.at_storage());
            let before = w.clone();
            let withdraw = StoragePanel::new(&w, cursor, 1, false);
            assert_eq!(w, before);
            assert_eq!(withdraw.status, 1);
            assert!(withdraw.lines()[14].contains("WITHDRAW 1 / MAX"));
            assert!(withdraw.lines()[14].ends_with("READY"));
            let stored = w.stored_material(KINDS[cursor]);
            assert_eq!(withdraw.activate(&mut w), 1);
            assert_eq!(w.stored_material(KINDS[cursor]), stored - 1);
            assert_eq!(StoragePanel::new(&w, cursor, 1, true).activate(&mut w), 1);
            assert_eq!(w, before);
            assert_eq!(World::load_hex(&w.save_hex()).unwrap(), w);
        }
    }
}
