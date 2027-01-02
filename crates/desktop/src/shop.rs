//! Native island improvement counter. Each readiness status comes from an immutable
//! review of the same shared transaction used by explicit purchase.
use driftwillow_world::{
    Action, World,
    improvements::{self, COST, COUNT as N},
};
const LABELS: [&str; N] = [
    "CEDAR BENCH",
    "COTTAGE EXPANSION",
    "DECOR PALETTES",
    "LANDSCAPE PERMIT",
    "WARDROBE",
    "POCKET EXPANSION",
    "INVITE MIRA",
    "WOVEN RUG",
    "CEDAR SIDE TABLE",
    "WINDOW SEAT",
    "CEDAR FENCE KIT",
    "NORTHLIGHT PIER",
    "HOME CHEST EXPANSION",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopPanel {
    pub cursor: usize,
    pub balance: u64,
    pub stamps: u32,
    status: [u32; N],
}
impl ShopPanel {
    pub fn can_open(w: &World) -> bool {
        w.interact() == Action::House
    }
    pub fn new(w: &World, cursor: usize) -> Self {
        Self {
            cursor: cursor.min(N - 1),
            balance: w.balance(),
            stamps: w.island_stamps(),
            status: std::array::from_fn(|i| improvements::preview(w, i as u32)),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(N as i32) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "ISLAND IMPROVEMENTS  -  U OR ESC CLOSE".into(),
            format!("COINS {}  STAMPS {}", self.balance, self.stamps),
        ];
        for (i, label) in LABELS.iter().enumerate() {
            let unit = if !(4..7).contains(&i) && i != 12 {
                "COINS"
            } else if i == 6 {
                "FREE"
            } else {
                "STAMPS"
            };
            let marker = if i == self.cursor { "-" } else { " " };
            let price = COST[i];
            let status = match self.status[i] {
                1 => "READY",
                2 => "UNAVAILABLE",
                3 => "OWNED",
                4 if i == 6 => "NO SITE",
                5 if i == 6 || i == 12 => "EXPAND FIRST",
                4 => "NEED FUNDS",
                5 => "POCKET FULL",
                _ => "UNAVAILABLE",
            };
            lines.push(format!("{marker}{label:18} {price:3} {unit:6} {status}"));
        }
        lines.push("UP/DOWN SELECT  ENTER BUY".into());
        lines
    }
    pub fn activate(w: &mut World, cursor: usize) -> u32 {
        u32::try_from(cursor).map_or(0, |id| improvements::purchase(w, id))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{
        Feature, Pickup,
        furniture::BENCH_COST,
        paths::PATH_PERMIT_COST,
        room::{DECOR_COST, EXPANSION_COST},
    };
    #[test]
    fn pier_catalog_review_and_purchase_use_same_earned_price() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        let before = w.save_hex();
        let p = ShopPanel::new(&w, 11);
        let lines = p.lines();
        let line = lines
            .iter()
            .find(|l| l.contains("NORTHLIGHT PIER"))
            .unwrap();
        assert!(line.contains("240"));
        assert!(line.contains("READY"));
        assert_eq!(w.save_hex(), before);
        assert_eq!(ShopPanel::activate(&mut w, 11), 1);
        assert!(w.north_pier());
        assert_eq!(ShopPanel::activate(&mut w, 11), 3);
    }
    #[test]
    fn real_earned_coins_spent_once_and_preview_never_changes_state() {
        let mut w = World::new(42);
        assert!(!ShopPanel::can_open(&w));
        assert_eq!(ShopPanel::activate(&mut w, 13), 0);
        assert_eq!(ShopPanel::activate(&mut w, usize::MAX), 0);
        assert_eq!(ShopPanel::activate(&mut w, 0), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(ShopPanel::can_open(&w));
        let poor = ShopPanel::new(&w, 99);
        assert_eq!(poor.cursor, 12);
        assert_eq!(poor.moved(1), 0);
        assert!(poor.lines()[2].contains("NEED FUNDS"));
        assert!(poor.lines()[8].contains("EXPAND FIRST"));
        for day in 1..=3 {
            w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 1, day, 5, 0).unwrap());
            for z in 0..32 {
                for x in 0..32 {
                    if w.cell(x, z).feature == Feature::Shell {
                        w.x = x * 1000 + 500;
                        w.z = z * 1000 + 500;
                        assert_eq!(w.pickup(), Pickup::Collected);
                    }
                }
            }
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert_eq!(w.sell_bundle(1), 1);
        }
        let balance = w.balance();
        let before = w.clone();
        let preview = ShopPanel::new(&w, 0);
        assert_eq!(w, before);
        assert!(preview.lines()[2].contains("READY"));
        for i in 0..4 {
            assert_eq!(ShopPanel::activate(&mut w, i), 1);
            assert_eq!(ShopPanel::activate(&mut w, i), 3);
        }
        assert_eq!(
            w.balance(),
            balance - BENCH_COST - EXPANSION_COST - DECOR_COST - PATH_PERMIT_COST
        );
        assert_eq!(ShopPanel::activate(&mut w, 4), 4);
        assert_eq!(ShopPanel::activate(&mut w, 5), 4);
        assert_eq!(w.claim_milestone(0), 1);
        assert_eq!(ShopPanel::activate(&mut w, 4), 1);
        assert_eq!(ShopPanel::activate(&mut w, 4), 3);
        assert_eq!(w.island_stamps(), 0);
        let before = w.balance();
        assert_eq!(ShopPanel::activate(&mut w, 6), 1);
        assert_eq!(ShopPanel::activate(&mut w, 6), 3);
        assert_eq!(w.balance(), before);
        assert_ne!(w.mira_site(), 0);
        assert!(ShopPanel::new(&w, 0).lines()[2].contains("OWNED"));
        let mut expanded = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        expanded.x = 13500;
        expanded.z = 14250;
        expanded.facing = (0, -1);
        for id in 0..10 {
            expanded.claim_milestone(id);
        }
        assert_eq!(ShopPanel::activate(&mut expanded, 5), 1);
        assert_eq!(expanded.pockets.capacity(), 30);
        let mut rug = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        for _ in 0..5 {
            rug.step(-100, 0, true);
        }
        for _ in 0..80 {
            rug.step(0, 100, true);
        }
        assert!(rug.leave_cottage());
        let original = rug.clone();
        let panel = ShopPanel::new(&rug, 7);
        assert!(panel.lines()[9].contains("WOVEN RUG"));
        assert!(panel.lines()[9].contains("READY"));
        assert_eq!(rug, original);
        assert_eq!(ShopPanel::activate(&mut rug, 7), 1);
        assert_eq!(rug.balance(), 0);
        assert_eq!(ShopPanel::activate(&mut rug, 7), 3);
        assert!(rug.enter_cottage());
        let hud = crate::hud::Hud::new(
            &rug,
            driftwillow_world::calendar::CivilTime::default_epoch(),
            crate::View::Island,
            false,
            false,
        );
        assert!(hud.lines()[1].contains("G RUG TIDEGRASS"));
        assert_eq!(rug.change_woven_rug(1, 2), 1);
        let hud = crate::hud::Hud::new(
            &rug,
            driftwillow_world::calendar::CivilTime::default_epoch(),
            crate::View::Island,
            false,
            false,
        );
        assert!(hud.lines()[1].contains("G RUG SUNSET"));
        assert_eq!(rug.change_woven_rug(2, 3), 1);
        let hud = crate::hud::Hud::new(
            &rug,
            driftwillow_world::calendar::CivilTime::default_epoch(),
            crate::View::Island,
            false,
            false,
        );
        assert!(hud.lines()[1].contains("G RUG STORM"));
        let mut synthetic = ShopPanel::new(&w, 0);
        synthetic.status = [0, 2, 5, 1, 3, 4, 4, 1, 4, 4, 4, 4, 5];
        assert_eq!(synthetic.lines().len(), 16);
    }
}
