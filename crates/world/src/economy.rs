//! Fictional island currency; deterministic cottage drop-off transactions.
use super::{Action, World};
pub const SHELL_VALUE: u64 = 40;
pub const STONE_VALUE: u64 = 25;
pub const WOOD_VALUE: u64 = 30;
pub const FISH_VALUE: u64 = 120;
pub const MOONSTRIPE_VALUE: u64 = 180;
pub const COPPERWAKE_VALUE: u64 = 260;
pub const FLOWER_VALUE: u64 = 60;
pub const FRUIT_VALUE: u64 = 100;
pub const FOSSIL_VALUE: u64 = 250;
pub const INSECT_VALUE: u64 = 140;
pub const MOTH_VALUE: u64 = 210;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Sale {
    Sold = 1,
    NotAtCounter = 2,
    Empty = 3,
    LedgerFull = 4,
}
impl World {
    /// Six unique species/specimen exhibits, independent of retained inventory.
    pub fn collection_mask(&self) -> u32 {
        u32::from(self.fish_donated(4))
            | (u32::from(self.fish_donated(5)) << 1)
            | (u32::from(self.fossil_donated) << 2)
            | (u32::from(self.insect_donated) << 3)
            | (u32::from(self.moth_donated) << 4)
            | (u32::from(self.copperwake_donated) << 5)
    }
    pub(super) fn gross_earnings(&self) -> u64 {
        u64::from(self.sold_shells) * SHELL_VALUE
            + u64::from(self.sold_fish) * FISH_VALUE
            + u64::from(self.sold_moonstripe) * MOONSTRIPE_VALUE
            + u64::from(self.copperwake_sold) * COPPERWAKE_VALUE
            + u64::from(self.sold_flowers) * FLOWER_VALUE
            + u64::from(self.sold_fruit) * FRUIT_VALUE
            + u64::from(self.fossils_sold) * FOSSIL_VALUE
            + u64::from(self.insects_sold) * INSECT_VALUE
            + u64::from(self.moths_sold) * MOTH_VALUE
            + self.mira_reward_total()
            + u64::from(self.stones_sold) * STONE_VALUE
            + u64::from(self.wood_sold) * WOOD_VALUE
            + self.market.earned
            + u64::from(self.care_rewards()) * super::daily_care::REWARD
            + u64::from(self.catch_day_rewards()) * super::catch_day::REWARD
    }
    pub(super) fn purchase_total(&self) -> u64 {
        u64::from(self.path_permit) * super::paths::PATH_PERMIT_COST
            + u64::from(self.bench_location != 0) * super::furniture::BENCH_COST
            + u64::from(self.cottage_expanded) * super::room::EXPANSION_COST
            + u64::from(self.room_decor != 0) * super::room::DECOR_COST
            + u64::from(self.woven_rug != 0) * super::room::RUG_COST
            + u64::from(self.side_table != 0) * super::room::TABLE_COST
            + u64::from(self.window_seat != 0) * super::room::SEAT_COST
            + u64::from(self.fence_owned) * super::fence::COST
            + u64::from(self.north_pier) * super::pier::NORTHLIGHT_COST
            + self.market.spent
    }
    pub fn balance(&self) -> u64 {
        self.gross_earnings().saturating_sub(self.purchase_total())
    }
    fn sale_counts(&self) -> [u16; 11] {
        [
            self.pockets.count(),
            self.pockets.fish(),
            self.pockets.moonstripe(),
            self.pockets.flowers(),
            self.pockets.fruit(),
            self.pockets.fossils(),
            self.pockets.insects(),
            self.pockets.moths(),
            self.pockets.stones(),
            self.pockets.wood(),
            self.pockets.copperwake(),
        ]
    }
    /// Eleven stable bits, one per sellable kind. Tools and twigs are excluded.
    pub fn sale_quote(&self, mask: u32) -> u32 {
        if self.interact() != Action::House || mask > 2047 {
            return 0;
        }
        let prices = [
            SHELL_VALUE,
            FISH_VALUE,
            MOONSTRIPE_VALUE,
            FLOWER_VALUE,
            FRUIT_VALUE,
            FOSSIL_VALUE,
            INSECT_VALUE,
            MOTH_VALUE,
            STONE_VALUE,
            WOOD_VALUE,
            COPPERWAKE_VALUE,
        ];
        self.sale_counts()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(i, n)| u32::from(n) * prices[i] as u32)
            .sum()
    }
    /// 1 sold, 2 not at counter, 3 empty, 4 impossible provenance, 5 invalid mask.
    /// Review and commit the selected kinds as a single transaction.
    pub fn sell_bundle(&mut self, mask: u32) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if mask > 2047 {
            return 5;
        }
        if self.sale_quote(mask) == 0 {
            return 3;
        }
        let methods: [fn(&mut Self) -> Sale; 11] = [
            Self::sell_shell,
            Self::sell_fish,
            Self::sell_moonstripe,
            Self::sell_flower,
            Self::sell_fruit,
            Self::sell_fossil,
            Self::sell_insect,
            Self::sell_moth,
            Self::sell_stone,
            Self::sell_wood,
            Self::sell_copperwake,
        ];
        let mut next = self.clone();
        for (i, count) in self.sale_counts().into_iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            for _ in 0..count {
                if methods[i](&mut next) != Sale::Sold {
                    return 4;
                }
            }
        }
        *self = next;
        1
    }
    pub fn sell_wood(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.wood() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.wood_sold)
            + u64::from(self.home_storage[10])
            + u64::from(self.mira_wood_errands)
            >= u64::from(self.wood_gathered)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_material(super::pockets::Item::Wood, 1);
        self.wood_sold += 1;
        Sale::Sold
    }
    pub fn sell_stone(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.stones() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.stones_sold)
            + u64::from(self.home_storage[9])
            + u64::from(self.mira_stone_errands)
            >= u64::from(self.stones_gathered)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_material(super::pockets::Item::Stone, 1);
        self.stones_sold += 1;
        Sale::Sold
    }
    pub fn sell_shell(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.shell_disposed() >= u64::from(self.shells_gathered) && self.pockets.count() > 0 {
            return Sale::LedgerFull;
        }
        if !self.pockets.remove_shell() {
            return Sale::Empty;
        }
        self.sold_shells += 1;
        Sale::Sold
    }
    pub fn sell_copperwake(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.copperwake() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.copperwake_sold) + u64::from(self.copperwake_donated)
            >= u64::from(self.copperwake_caught)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_copperwake();
        self.copperwake_sold += 1;
        Sale::Sold
    }
    pub fn sell_moonstripe(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.moonstripe() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.sold_moonstripe) + u64::from(self.fish_donated(5))
            >= u64::from(self.moonstripe_caught)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_moonstripe();
        self.sold_moonstripe += 1;
        Sale::Sold
    }
    pub fn sell_flower(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.flowers() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.sold_flowers)
            + u64::from(self.gifted_flowers)
            + u64::from(self.flowers_planted)
            >= u64::from(self.flowers_gathered)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_flower();
        self.sold_flowers += 1;
        Sale::Sold
    }
    pub(super) fn insect_disposed(&self) -> u64 {
        u64::from(self.insects_sold)
            + u64::from(self.insects_released)
            + u64::from(self.insect_donated)
    }
    pub fn insect_donated(&self) -> bool {
        self.insect_donated
    }
    /// One cedarwing specimen per island collection; no coin reward.
    pub fn donate_insect(&mut self) -> u32 {
        let status = self.donation_preview(12);
        if status != 1 {
            return status;
        }
        self.pockets.remove_insect();
        self.insect_donated = true;
        1
    }
    pub(super) fn moth_disposed(&self) -> u64 {
        u64::from(self.moths_sold) + u64::from(self.moths_released) + u64::from(self.moth_donated)
    }
    pub fn moth_donated(&self) -> bool {
        self.moth_donated
    }
    pub fn donate_moth(&mut self) -> u32 {
        let status = self.donation_preview(13);
        if status != 1 {
            return status;
        }
        self.pockets.remove_moth();
        self.moth_donated = true;
        1
    }
    pub fn sell_moth(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.moths() == 0 {
            return Sale::Empty;
        }
        if self.moth_disposed() >= u64::from(self.moths_caught) {
            return Sale::LedgerFull;
        }
        self.pockets.remove_moth();
        self.moths_sold += 1;
        Sale::Sold
    }
    pub fn sell_insect(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.insects() == 0 {
            return Sale::Empty;
        }
        if self.insect_disposed() >= u64::from(self.insects_caught) {
            return Sale::LedgerFull;
        }
        self.pockets.remove_insect();
        self.insects_sold += 1;
        Sale::Sold
    }
    pub fn fossil_donated(&self) -> bool {
        self.fossil_donated
    }
    /// Donate the first specimen to the island's collection. No currency reward.
    /// 1=accepted, 2=not at counter, 3=empty, 4=already exhibited, 5=invalid ledger.
    pub fn donate_fossil(&mut self) -> u32 {
        let status = self.donation_preview(10);
        if status != 1 {
            return status;
        }
        self.pockets.remove_fossil();
        self.fossil_donated = true;
        1
    }
    pub fn sell_fossil(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.fossils() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.fossils_sold) + u64::from(self.fossil_donated)
            >= u64::from(self.fossils_gathered)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_fossil();
        self.fossils_sold += 1;
        Sale::Sold
    }
    pub fn sell_fruit(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.fruit() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.sold_fruit) + u64::from(self.gifted_fruit) + u64::from(self.fruit_planted)
            >= u64::from(self.fruit_gathered)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_fruit();
        self.sold_fruit += 1;
        Sale::Sold
    }
    pub fn fish_donated(&self, kind: u32) -> bool {
        match kind {
            4 => self.fish_donations & 1 != 0,
            5 => self.fish_donations & 2 != 0,
            20 => self.copperwake_donated,
            _ => false,
        }
    }
    /// Permanent exhibit, one of each species. Donation consumes a genuine
    /// retained fish and never credits currency.
    pub fn donate_fish(&mut self, kind: u32) -> u32 {
        // Preserve the original invalid-fish status and counter precedence.
        if !matches!(kind, 4 | 5 | 20) {
            return if self.interact() == Action::House {
                6
            } else {
                2
            };
        }
        let status = self.donation_preview(kind);
        if status != 1 {
            return status;
        }
        match kind {
            4 => {
                self.pockets.remove_fish();
                self.fish_donations |= 1;
            }
            5 => {
                self.pockets.remove_moonstripe();
                self.fish_donations |= 2;
            }
            _ => {
                self.pockets.remove_copperwake();
                self.copperwake_donated = true;
            }
        }
        1
    }
    /// Read-only authoritative specimen donation review. No world clone, no mutation.
    /// Stable item IDs and the same status codes as the checked commit operations.
    pub fn donation_preview(&self, kind: u32) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        let (donated, held, disposed, found) = match kind {
            4 => (
                self.fish_donated(4),
                self.pockets.fish(),
                u64::from(self.sold_fish),
                self.fish_caught,
            ),
            5 => (
                self.fish_donated(5),
                self.pockets.moonstripe(),
                u64::from(self.sold_moonstripe),
                self.moonstripe_caught,
            ),
            10 => (
                self.fossil_donated,
                self.pockets.fossils(),
                u64::from(self.fossils_sold),
                self.fossils_gathered,
            ),
            12 => (
                self.insect_donated,
                self.pockets.insects(),
                self.insect_disposed(),
                self.insects_caught,
            ),
            13 => (
                self.moth_donated,
                self.pockets.moths(),
                self.moth_disposed(),
                self.moths_caught,
            ),
            20 => (
                self.copperwake_donated,
                self.pockets.copperwake(),
                u64::from(self.copperwake_sold),
                self.copperwake_caught,
            ),
            _ => return 6,
        };
        if donated {
            return 4;
        }
        if held == 0 {
            return 3;
        }
        if disposed >= u64::from(found) {
            return 5;
        }
        1
    }
    pub fn sell_fish(&mut self) -> Sale {
        if self.interact() != Action::House {
            return Sale::NotAtCounter;
        }
        if self.pockets.fish() == 0 {
            return Sale::Empty;
        }
        if u64::from(self.sold_fish) + u64::from(self.fish_donated(4))
            >= u64::from(self.fish_caught)
        {
            return Sale::LedgerFull;
        }
        self.pockets.remove_fish();
        self.sold_fish += 1;
        Sale::Sold
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feature, SIZE, TILE, pockets::Item};
    fn counter(w: &mut World) {
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
    }
    #[test]
    fn donation_preview_matches_commit_for_every_specimen_and_preserves_world() {
        let fixtures = [
            include_str!("../../../web/tests/fixtures/copperwake-counter.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex"),
            include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex"),
            include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex"),
            include_str!("../../../web/tests/fixtures/dw26-moth-counter.hex"),
            include_str!("../../../web/tests/fixtures/dw40-wildlife.hex"),
        ];
        for file in fixtures {
            let w = World::load_hex(file.trim()).unwrap();
            let baseline = w.save_hex();
            for kind in [4, 5, 10, 12, 13, 20, 99] {
                let mut copy = w.clone();
                let preview = w.donation_preview(kind);
                let actual = match kind {
                    10 => copy.donate_fossil(),
                    12 => copy.donate_insect(),
                    13 => copy.donate_moth(),
                    _ => copy.donate_fish(kind),
                };
                assert_eq!(preview, actual);
                assert_eq!(w.save_hex(), baseline);
                if actual == 1 {
                    assert_eq!(copy.donation_preview(kind), 4);
                    assert_eq!(w.balance(), copy.balance());
                }
            }
        }
    }
    #[test]
    fn selected_bulk_sale_is_quoted_and_atomic() {
        let mut w = World::new(42);
        assert_eq!(w.sale_quote(3), 0);
        assert_eq!(w.sell_bundle(3), 2);
        counter(&mut w);
        assert_eq!(w.sale_quote(2048), 0);
        assert_eq!(w.sell_bundle(2048), 5);
        assert_eq!(w.sell_bundle(0), 3);
        w.pockets.insert(Item::Shell, 2);
        w.shells_gathered = 2;
        w.pockets.insert(Item::Fish, 1);
        assert_eq!(w.sale_quote(3), 200);
        let before = w.clone();
        assert_eq!(w.sell_bundle(3), 4);
        assert_eq!(w, before);
        w.fish_caught = 1;
        assert_eq!(w.sell_bundle(2), 1);
        assert_eq!(w.balance(), 120);
        assert_eq!(w.pockets.count(), 2);
        w.pockets.insert(Item::Twig, 1);
        assert_eq!(w.sell_bundle(1), 1);
        assert_eq!(w.balance(), 200);
        assert_eq!(w.pockets.twigs(), 1);
        assert_eq!(w.sell_bundle(1), 3);
    }
    #[test]
    fn both_fish_exhibits_are_unique_and_have_independent_ledgers() {
        let mut w = World::new(42);
        assert_eq!(w.donate_fish(4), 2);
        counter(&mut w);
        assert_eq!(w.donate_fish(99), 6);
        assert!(!w.fish_donated(99));
        for (kind, item) in [(4, Item::Fish), (5, Item::Moonstripe)] {
            assert_eq!(w.donate_fish(kind), 3);
            w.pockets.insert(item, 2);
            assert_eq!(w.donate_fish(kind), 5);
        }
        w.fish_caught = 2;
        w.moonstripe_caught = 2;
        assert_eq!(w.donate_fish(4), 1);
        assert!(w.fish_donated(4));
        assert!(!w.fish_donated(5));
        assert_eq!(w.donate_fish(5), 1);
        assert!(w.fish_donated(5));
        assert_eq!(w.donate_fish(4), 4);
        assert_eq!(w.donate_fish(5), 4);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.collection_mask(), 3);
        assert_eq!(w.sell_fish(), Sale::Sold);
        assert_eq!(w.sell_moonstripe(), Sale::Sold);
        assert_eq!(w.balance(), 300);
    }
    #[test]
    fn moth_donation_is_independent_and_unique() {
        let mut w = World::new(42);
        assert_eq!(w.donate_moth(), 2);
        counter(&mut w);
        assert_eq!(w.donate_moth(), 3);
        w.pockets.insert(Item::Ambermoth, 2);
        assert_eq!(w.donate_moth(), 5);
        w.moths_caught = 2;
        assert_eq!(w.donate_moth(), 1);
        assert!(w.moth_donated());
        assert!(!w.insect_donated());
        assert_eq!(w.donate_moth(), 4);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.sell_moth(), Sale::Sold);
        assert_eq!(w.balance(), 210);
    }
    #[test]
    fn moth_sale_requires_provenance() {
        let mut w = World::new(42);
        assert_eq!(w.sell_moth(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_moth(), Sale::Empty);
        w.pockets.insert(Item::Ambermoth, 1);
        assert_eq!(w.sell_moth(), Sale::LedgerFull);
    }
    #[test]
    fn insect_donation_consumes_only_one_and_preserves_coins() {
        let mut w = World::new(42);
        assert_eq!(w.donate_insect(), 2);
        counter(&mut w);
        assert_eq!(w.donate_insect(), 3);
        w.pockets.insert(Item::Cedarwing, 2);
        assert_eq!(w.donate_insect(), 5);
        w.insects_caught = 2;
        assert_eq!(w.donate_insect(), 1);
        assert!(w.insect_donated());
        assert_eq!(w.donate_insect(), 4);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.sell_insect(), Sale::Sold);
        assert_eq!(w.balance(), 140);
        assert_eq!(w.pockets.insects(), 0);
    }
    #[test]
    fn insect_sale_requires_provenance_and_counter() {
        let mut w = World::new(42);
        assert_eq!(w.sell_insect(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_insect(), Sale::Empty);
        w.pockets.insert(Item::Cedarwing, 1);
        assert_eq!(w.sell_insect(), Sale::LedgerFull);
        w.insects_caught = 1;
        assert_eq!(w.sell_insect(), Sale::Sold);
        assert_eq!(w.balance(), 140);
    }
    #[test]
    fn donation_is_unique_and_cannot_be_sold() {
        let mut w = World::new(42);
        assert_eq!(w.donate_fossil(), 2);
        counter(&mut w);
        assert_eq!(w.donate_fossil(), 3);
        w.pockets.insert(Item::Fossil, 2);
        assert_eq!(w.donate_fossil(), 5);
        w.fossils_gathered = 2;
        assert_eq!(w.donate_fossil(), 1);
        assert!(w.fossil_donated());
        assert_eq!(w.pockets.fossils(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.donate_fossil(), 4);
        assert_eq!(w.sell_fossil(), Sale::Sold);
        assert_eq!(w.pockets.fossils(), 0);
        assert_eq!(w.balance(), 250);
    }
    #[test]
    fn fossil_sale_rejects_inland_and_impossible_ledger() {
        let mut w = World::new(42);
        assert_eq!(w.sell_fossil(), Sale::NotAtCounter);
        counter(&mut w);
        w.pockets.insert(Item::Fossil, 1);
        assert_eq!(w.sell_fossil(), Sale::LedgerFull);
    }
    #[test]
    fn shell_sale_removes_once_and_persists() {
        let mut w = World::new(42);
        assert_eq!(w.sell_shell(), Sale::NotAtCounter);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        assert_eq!(w.pickup(), crate::Pickup::Collected);
        counter(&mut w);
        assert_eq!(w.sell_shell(), Sale::Sold);
        assert_eq!(w.sell_shell(), Sale::Empty);
        assert_eq!(w.balance(), 40);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.sold_shells = w.shells_gathered;
        assert!(w.pockets.insert_shells(1));
        assert_eq!(w.sell_shell(), Sale::LedgerFull);
    }
    #[test]
    fn fish_sale_preserves_journal_and_uses_exact_ledger() {
        let mut w = World::new(42);
        assert_eq!(w.sell_fish(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_fish(), Sale::Empty);
        assert!(w.pockets.insert(Item::Fish, 1));
        assert_eq!(w.sell_fish(), Sale::LedgerFull);
        w.fish_caught = 1;
        assert_eq!(w.sell_fish(), Sale::Sold);
        assert_eq!(w.balance(), 120);
        assert_eq!(w.fish_caught(), 1);
        assert_eq!(w.pockets.fish(), 0);
    }

    #[test]
    fn original_copperwake_has_independent_sale_and_unique_exhibit() {
        let mut w = World::new(42);
        assert_eq!(w.sell_copperwake(), Sale::NotAtCounter);
        assert_eq!(w.donate_fish(20), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_copperwake(), Sale::Empty);
        assert_eq!(w.donate_fish(20), 3);
        assert!(w.pockets.insert(Item::Copperwake, 3));
        assert_eq!(w.sell_copperwake(), Sale::LedgerFull);
        assert_eq!(w.donate_fish(20), 5);
        w.copperwake_caught = 3;
        assert_eq!(w.donate_fish(20), 1);
        assert_eq!(w.donate_fish(20), 4);
        assert!(w.fish_donated(20));
        assert_eq!(w.collection_mask(), 32);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.sale_quote(1024), 520);
        assert_eq!(w.sell_bundle(1024), 1);
        assert_eq!(w.balance(), 520);
        assert_eq!(w.sell_copperwake(), Sale::Empty);
    }
    #[test]
    fn moonstripe_trade_has_distinct_value() {
        let mut w = World::new(42);
        assert_eq!(w.sell_moonstripe(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_moonstripe(), Sale::Empty);
        assert!(w.pockets.insert(Item::Moonstripe, 1));
        assert_eq!(w.sell_moonstripe(), Sale::LedgerFull);
        w.moonstripe_caught = 1;
        assert_eq!(w.sell_moonstripe(), Sale::Sold);
        assert_eq!(w.balance(), 180);
        assert_eq!(w.sell_moonstripe(), Sale::Empty);
        assert_eq!(w.moonstripe_caught(), 1);
    }

    #[test]
    fn flowers_sell_only_from_real_harvest_ledger() {
        let mut w = World::new(42);
        assert_eq!(w.sell_flower(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_flower(), Sale::Empty);
        w.pockets.insert(Item::DawnBell, 1);
        assert_eq!(w.sell_flower(), Sale::LedgerFull);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.flowers_gathered = 1;
        assert_eq!(w.sell_flower(), Sale::Sold);
        assert_eq!(w.balance(), 60);
        assert_eq!(w.sell_flower(), Sale::Empty);
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn fruit_sale_is_bounded_by_shared_provenance() {
        let mut w = World::new(42);
        assert_eq!(w.sell_fruit(), Sale::NotAtCounter);
        counter(&mut w);
        assert_eq!(w.sell_fruit(), Sale::Empty);
        w.pockets.insert(Item::Sunpear, 1);
        assert_eq!(w.sell_fruit(), Sale::LedgerFull);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.fruit_gathered = 2;
        w.gifted_fruit = 1;
        w.alder_gift_day = w.daily_key;
        w.alder_chat_day = w.daily_key;
        w.alder_friendship = 4;
        assert_eq!(w.sell_fruit(), Sale::Sold);
        assert_eq!(w.balance(), 100);
        assert_eq!(w.sell_fruit(), Sale::Empty);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn direct_stone_sale_requires_counter_and_real_stone() {
        let mut w = World::new(42);
        assert_eq!(w.sell_stone(), Sale::NotAtCounter);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_stone(), Sale::Empty);
        assert!(w.pockets.insert(super::super::pockets::Item::Stone, 1));
        assert_eq!(w.sell_stone(), Sale::LedgerFull);
        w.stones_gathered = 1;
        assert_eq!(w.sell_stone(), Sale::Sold);
        assert_eq!(w.balance(), 25);
    }
    #[test]
    fn direct_wood_sale_requires_counter_and_harvest() {
        let mut w = World::new(42);
        assert_eq!(w.sell_wood(), Sale::NotAtCounter);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_wood(), Sale::Empty);
        assert!(w.pockets.insert(super::super::pockets::Item::Wood, 1));
        assert_eq!(w.sell_wood(), Sale::LedgerFull);
        w.wood_gathered = 1;
        assert_eq!(w.sell_wood(), Sale::Sold);
        assert_eq!(w.balance(), 30);
    }
}
