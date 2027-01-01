//! Native island improvement counter. Each readiness status comes from an isolated
//! preview of the same shared transaction used for the actual explicit purchase.
use driftwillow_world::{
    Action, World,
    furniture::BENCH_COST,
    paths::PATH_PERMIT_COST,
    room::{DECOR_COST, EXPANSION_COST},
};
const N: usize = 7;
const LABELS: [&str; N] = [
    "CEDAR BENCH",
    "COTTAGE EXPANSION",
    "DECOR PALETTES",
    "LANDSCAPE PERMIT",
    "WARDROBE",
    "POCKET EXPANSION",
    "INVITE MIRA",
];
const COST: [u64; N] = [
    BENCH_COST,
    EXPANSION_COST,
    DECOR_COST,
    PATH_PERMIT_COST,
    1,
    2,
    0,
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
            status: std::array::from_fn(|i| Self::activate(&mut w.clone(), i)),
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
            let unit = if i < 4 {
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
                5 if i == 6 => "EXPAND FIRST",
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
        match cursor {
            0 => w.buy_bench(),
            1 => w.buy_cottage_expansion(),
            2 => w.buy_decor(),
            3 => w.buy_path_permit(),
            4 => w.redeem_wardrobe(),
            5 => w.redeem_pocket_upgrade(),
            6 => w.invite_mira(),
            _ => 0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{Feature, Pickup};
    #[test]
    fn real_earned_coins_spent_once_and_preview_never_changes_state() {
        let mut w = World::new(42);
        assert!(!ShopPanel::can_open(&w));
        assert_eq!(ShopPanel::activate(&mut w, 7), 0);
        assert_eq!(ShopPanel::activate(&mut w, 0), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(ShopPanel::can_open(&w));
        let poor = ShopPanel::new(&w, 99);
        assert_eq!(poor.cursor, 6);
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
        let mut synthetic = ShopPanel::new(&w, 0);
        synthetic.status = [0, 2, 5, 1, 3, 4, 4];
        assert_eq!(synthetic.lines().len(), 10);
    }
}
