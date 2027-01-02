//! Explicit review of real retained finds before a fictional island coin transaction.
use driftwillow_world::{Action, World};
const N: usize = 11;
const LABELS: [&str; N] = [
    "SHELL",
    "SILVERFIN",
    "MOONSTRIPE",
    "DAWNBELL",
    "SUNPEAR",
    "FOSSIL",
    "CEDARWING",
    "AMBERMOTH",
    "STONE",
    "WOOD",
    "COPPERWAKE",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradePanel {
    pub cursor: usize,
    pub mask: u32,
    quantities: [u16; N],
    prices: [u32; N],
    pub quote: u32,
    balance: u64,
}
impl TradePanel {
    pub fn can_open(world: &World) -> bool {
        world.interact() == Action::House
    }
    pub fn new(world: &World, cursor: usize, mask: u32) -> Self {
        let p = &world.pockets;
        let quantities = [
            p.count(),
            p.fish(),
            p.moonstripe(),
            p.flowers(),
            p.fruit(),
            p.fossils(),
            p.insects(),
            p.moths(),
            p.stones(),
            p.wood(),
            p.copperwake(),
        ];
        let prices = std::array::from_fn(|i| world.sale_quote(1 << i));
        let allowed = prices
            .iter()
            .enumerate()
            .fold(0, |acc, (i, n)| acc | (u32::from(*n != 0) << i));
        let mask = mask & allowed;
        Self {
            cursor: cursor.min(N - 1),
            mask,
            quantities,
            prices,
            quote: world.sale_quote(mask),
            balance: world.balance(),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(N as i32) as usize
    }
    pub fn toggled(self) -> u32 {
        if self.prices[self.cursor] == 0 {
            self.mask
        } else {
            self.mask ^ (1 << self.cursor)
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["TRADE FINDS  -  T OR ESC CLOSE".into()];
        for (i, label) in LABELS.iter().enumerate() {
            let cursor = if i == self.cursor { "-" } else { " " };
            let checked = if self.mask & (1 << i) != 0 {
                "YES"
            } else {
                "NO"
            };
            lines.push(format!(
                "{cursor}{label:10} {:3}  {:5}  {checked}",
                self.quantities[i], self.prices[i]
            ));
        }
        lines.push(format!("SELL SELECTED {} COINS", self.quote));
        lines.push(format!("CURRENT BALANCE {}", self.balance));
        lines.push("ARROWS SELECT  SPACE MARK  ENTER SELL".into());
        lines
    }
    /// Do not sell a stale selection or a changed quote; return shared result code.
    pub fn activate(self, world: &mut World) -> u32 {
        if !Self::can_open(world) {
            return 2;
        }
        let current = Self::new(world, self.cursor, self.mask);
        if current.mask != self.mask || current.quote != self.quote {
            return 6;
        }
        world.sell_bundle(self.mask)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_copperwake_trade_quotes_real_retained_species() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/copperwake-counter.hex").trim(),
        )
        .unwrap();
        let panel = TradePanel::new(&w, 10, 1024);
        assert_eq!(panel.quote, 520);
        assert!(panel.lines()[11].contains("COPPERWAKE"));
        assert_eq!(panel.activate(&mut w), 1);
        assert_eq!(w.balance(), 520);
        assert_eq!(w.pockets.copperwake(), 0);
    }
    #[test]
    fn explicit_review_only_sells_retained_selected_items() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim(),
        )
        .unwrap();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(TradePanel::can_open(&w));
        let empty = TradePanel::new(&w, 99, 0);
        assert_eq!(empty.cursor, 10);
        assert_eq!(empty.moved(1), 0);
        assert_eq!(empty.toggled(), 0);
        assert_eq!(empty.activate(&mut w), 3);
        let p = TradePanel::new(&w, 0, 0);
        assert_eq!(p.mask, 0);
        assert_eq!(p.toggled(), 1);
        let review = TradePanel::new(&w, 0, p.toggled());
        assert_eq!(review.quote, 40);
        assert!(review.lines()[1].contains("YES"));
        assert_eq!(review.lines().len(), 15);
        let stale = TradePanel {
            quote: 41,
            ..review
        };
        let unchanged = w.clone();
        assert_eq!(stale.activate(&mut w), 6);
        assert_eq!(w, unchanged);
        let prior = w.balance();
        assert_eq!(review.activate(&mut w), 1);
        assert_eq!(w.balance(), prior + 40);
        let after = w.clone();
        assert_eq!(review.activate(&mut w), 6);
        assert_eq!(w, after);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(review.activate(&mut w), 2);
        let mut wood =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw48-wood.hex").trim())
                .unwrap();
        wood.x = 13500;
        wood.z = 14250;
        wood.facing = (0, -1);
        let panel = TradePanel::new(&wood, 9, 1023);
        assert_eq!(panel.prices[9], 30);
        assert_eq!(panel.mask & (1 << 9), 1 << 9);
        assert_eq!(panel.toggled() & (1 << 9), 0);
        assert_eq!(panel.activate(&mut wood), 1);
    }
}
