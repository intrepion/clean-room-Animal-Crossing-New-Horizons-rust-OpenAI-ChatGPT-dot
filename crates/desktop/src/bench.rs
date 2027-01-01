//! Native workbench with the same atomic recipe previews and transactions as the web client.
use driftwillow_world::{
    Action, World,
    crafting::{AXE_STONE_COST, AXE_TWIG_COST, CAN_COST, Craft, NET_COST, ROD_COST, SHOVEL_COST},
    furniture::{LANTERN_STONE, LANTERN_WOOD},
};
const N: usize = 6;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchPanel {
    pub cursor: usize,
    twigs: u16,
    stones: u16,
    wood: u16,
    statuses: [Craft; N],
}
impl BenchPanel {
    pub fn can_open(w: &World) -> bool {
        w.interact() == Action::House
    }
    pub fn new(w: &World, cursor: usize) -> Self {
        Self {
            cursor: cursor.min(N - 1),
            twigs: w.pockets.twigs(),
            stones: w.pockets.stones(),
            wood: w.pockets.wood(),
            statuses: [
                w.rod_preview(),
                w.can_preview(),
                w.shovel_preview(),
                w.net_preview(),
                w.axe_preview(),
                w.lantern_preview(),
            ],
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(N as i32) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "WORKBENCH   B OR ESC CLOSE".into(),
            format!(
                "TWIG {}  STONE {}  WOOD {}",
                self.twigs, self.stones, self.wood
            ),
        ];
        for (i, (name, recipe)) in [
            ("ROD", format!("{ROD_COST} TWIG")),
            ("CAN", format!("{CAN_COST} TWIG")),
            ("SHOVEL", format!("{SHOVEL_COST} TWIG")),
            ("NET", format!("{NET_COST} TWIG")),
            (
                "AXE",
                format!("{AXE_TWIG_COST} TWIG {AXE_STONE_COST} STONE"),
            ),
            (
                "LANTERN",
                format!("{LANTERN_WOOD} WOOD {LANTERN_STONE} STONE"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let marker = if i == self.cursor { "-" } else { " " };
            lines.push(format!(
                "{marker}{name:7} {recipe:16} {}",
                status(self.statuses[i])
            ));
        }
        lines.push("UP/DOWN SELECT  ENTER CRAFT".into());
        lines
    }
    pub fn activate(w: &mut World, cursor: usize) -> Craft {
        match cursor {
            0 => w.craft_rod(),
            1 => w.craft_can(),
            2 => w.craft_shovel(),
            3 => w.craft_net(),
            4 => w.craft_axe(),
            5 => w.craft_lantern(),
            _ => Craft::NotAtWorkbench,
        }
    }
}
fn status(c: Craft) -> &'static str {
    match c {
        Craft::Built => "READY",
        Craft::AlreadyOwned => "OWNED",
        Craft::MissingMaterials => "MISSING",
        Craft::NotAtWorkbench => "UNAVAILABLE",
        Craft::PocketsFull => "FULL",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::pockets::Item;
    #[test]
    fn previews_costs_and_atomic_crafts() {
        let mut w = World::new(42);
        assert!(!BenchPanel::can_open(&w));
        assert_eq!(BenchPanel::activate(&mut w, 6), Craft::NotAtWorkbench);
        let before = w.clone();
        assert_eq!(BenchPanel::activate(&mut w, 0), Craft::NotAtWorkbench);
        assert_eq!(w, before);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(BenchPanel::can_open(&w));
        let b = BenchPanel::new(&w, 99);
        assert_eq!(b.cursor, 5);
        assert_eq!(b.moved(1), 0);
        assert!(b.lines()[7].contains("MISSING"));
        assert!(w.pockets.insert(Item::Twig, 40));
        assert!(w.pockets.insert(Item::Stone, 10));
        assert!(w.pockets.insert(Item::Wood, 10));
        assert!(BenchPanel::new(&w, 0).lines()[2].contains("READY"));
        for i in 0..N {
            assert_eq!(BenchPanel::activate(&mut w, i), Craft::Built);
            let saved = w.clone();
            assert_eq!(BenchPanel::activate(&mut w, i), Craft::AlreadyOwned);
            assert_eq!(w, saved);
        }
        assert!(BenchPanel::new(&w, 5).lines()[7].contains("OWNED"));
        for c in [
            Craft::Built,
            Craft::AlreadyOwned,
            Craft::MissingMaterials,
            Craft::NotAtWorkbench,
            Craft::PocketsFull,
        ] {
            assert!(!status(c).is_empty());
        }
    }
}
