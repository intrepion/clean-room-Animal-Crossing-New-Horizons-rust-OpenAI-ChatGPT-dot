//! Bounded home chest for harvested materials. Transfers conserve the material ledger.
use super::{
    TILE, World,
    pockets::{Item, Pockets},
    room::Room,
};
struct StoragePlan {
    pockets: Pockets,
    index: usize,
    stored: u16,
}
pub const STORAGE_LIMIT: u16 = 100;
pub const EXPANDED_STORAGE_LIMIT: u16 = 200;
pub const UPGRADE_STAMPS: u64 = 3;
/// Original sea-glass painted cedar and brass latch, shared by every renderer.
pub const UPGRADED_CHEST_PALETTE: [u32; 3] = [0x385c61, 0x83b6ae, 0xe7bf6f];
impl World {
    pub fn storage_capacity(&self) -> u16 {
        if self.storage_expanded {
            EXPANDED_STORAGE_LIMIT
        } else {
            STORAGE_LIMIT
        }
    }
    pub fn storage_expanded(&self) -> bool {
        self.storage_expanded
    }
    pub fn redeem_storage_upgrade(&mut self) -> u32 {
        crate::improvements::purchase(self, 12)
    }

    pub fn stored_material(&self, kind: u32) -> u16 {
        match kind {
            1 => self.home_storage[0],
            2 => self.home_storage[1],
            6 => self.home_storage[2],
            8 => self.home_storage[3],
            4 => self.home_storage[4],
            5 => self.home_storage[5],
            10 => self.home_storage[6],
            12 => self.home_storage[7],
            13 => self.home_storage[8],
            16 => self.home_storage[9],
            18 => self.home_storage[10],
            20 => self.home_storage[11],
            _ => 0,
        }
    }
    pub fn at_storage(&self) -> bool {
        let Some(room) = self.room() else {
            return false;
        };
        if room.resting {
            return false;
        }
        let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
        let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
        Room::furniture(x, z, self.room_layout()) == 3
    }
    /// One bounded read-only mutation plan, never a full-island clone.
    fn storage_plan(&self, kind: u32, count: u32, deposit: bool) -> Result<StoragePlan, u32> {
        if !self.at_storage() {
            return Err(2);
        }
        let (index, item) = match kind {
            1 => (0, Item::Shell),
            2 => (1, Item::Twig),
            6 => (2, Item::DawnBell),
            8 => (3, Item::Sunpear),
            4 => (4, Item::Fish),
            5 => (5, Item::Moonstripe),
            10 => (6, Item::Fossil),
            12 => (7, Item::Cedarwing),
            13 => (8, Item::Ambermoth),
            16 => (9, Item::Stone),
            18 => (10, Item::Wood),
            20 => (11, Item::Copperwake),
            _ => return Err(3),
        };
        if !(1..=u32::from(self.storage_capacity())).contains(&count) {
            return Err(3);
        }
        let count = count as u16;
        let mut pockets = self.pockets;
        let stored = if deposit {
            if self.home_storage.iter().map(|&v| u32::from(v)).sum::<u32>() + u32::from(count)
                > u32::from(self.storage_capacity())
            {
                return Err(5);
            }
            if !pockets.remove_material(item, count) {
                return Err(4);
            }
            self.home_storage[index] + count
        } else {
            if self.home_storage[index] < count {
                return Err(4);
            }
            if !pockets.insert(item, count) {
                return Err(6);
            }
            self.home_storage[index] - count
        };
        Ok(StoragePlan {
            pockets,
            index,
            stored,
        })
    }
    /// 1 ready, 2 not at chest, 3 invalid, 4 insufficient source,
    /// 5 chest full, 6 pockets full.
    pub fn storage_preview(&self, kind: u32, count: u32, deposit: bool) -> u32 {
        self.storage_plan(kind, count, deposit)
            .map_or_else(|code| code, |_| 1)
    }
    /// Maximum quantity that can be moved now. The transfer predicate is monotone:
    /// a smaller positive transfer needs no more source items, chest space, or pocket slots.
    /// At most eight bounded previews for a 200-item chest, with no island mutation.
    pub fn storage_max_transfer(&self, kind: u32, deposit: bool) -> u32 {
        let mut low = 0;
        let mut high = u32::from(if deposit {
            self.storage_capacity()
        } else {
            self.stored_material(kind)
        });
        while low < high {
            let middle = (low + high).div_ceil(2);
            if self.storage_preview(kind, middle, deposit) == 1 {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        low
    }
    /// Recalculate against the current island and apply only the two changed records.
    pub fn storage_transfer(&mut self, kind: u32, count: u32, deposit: bool) -> u32 {
        let plan = match self.storage_plan(kind, count, deposit) {
            Ok(plan) => plan,
            Err(code) => return code,
        };
        self.pockets = plan.pockets;
        self.home_storage[plan.index] = plan.stored;
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn max_transfer_matches_every_single_quantity_for_real_saved_chests() {
        for fixture in [
            include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex"),
            include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-chest.hex"),
            include_str!("../../../web/tests/fixtures/dw72-expanded-chest.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex"),
        ] {
            let w = World::load_hex(fixture.trim()).unwrap();
            let before = w.save();
            for kind in [1, 2, 6, 8, 4, 5, 10, 12, 13, 16, 18, 20, 99] {
                for deposit in [false, true] {
                    let max = w.storage_max_transfer(kind, deposit);
                    for count in 1..=u32::from(w.storage_capacity()) {
                        assert_eq!(w.storage_preview(kind, count, deposit) == 1, count <= max);
                    }
                    assert_eq!(w.save(), before);
                }
            }
        }
    }
    #[test]
    fn max_transfer_accounts_for_real_stack_slots_and_partial_chest_room() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw72-expanded-chest.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.storage_max_transfer(1, false), 120);
        // Fill most pocket slots with two kinds: empty space cannot be inferred solely from item totals.
        assert!(w.pockets.insert(Item::Twig, 170));
        let maximum = w.storage_max_transfer(1, false);
        assert!(maximum < 120);
        assert!(maximum > 0);
        assert_eq!(w.storage_transfer(1, maximum, false), 1);
        assert_eq!(w.storage_max_transfer(1, false), 0);
        assert_eq!(w.storage_max_transfer(2, true), 80 + maximum);
        let deposit = w.storage_max_transfer(2, true);
        assert_eq!(w.storage_transfer(2, deposit, true), 1);
        assert_eq!(w.storage_max_transfer(1, true), 0);
    }
    #[test]
    fn enlarged_chest_costs_three_stamps_once_and_conserves_materials() {
        use crate::{pockets::Item, room::EXPANSION_COST};
        let mut w = World::new(42);
        assert_eq!(w.storage_capacity(), 100);
        assert!(!w.storage_expanded());
        assert_eq!(w.redeem_storage_upgrade(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.redeem_storage_upgrade(), 5);
        // Harvest histories are realistic and conserved: 13 sold shells fund the expansion,
        // 200 retained shells and 5 wood give two additional lifetime achievements.
        w.cottage_expanded = true;
        w.shells_gathered = 213;
        w.sold_shells = 13;
        assert!(w.pockets.insert(Item::Shell, 200));
        w.wood_gathered = 5;
        // This bounded in-memory case checks exact capacity limits; a separate test performs real pickups and a canonical restore.
        assert_eq!(w.redeem_storage_upgrade(), 4);
        for id in [0, 5, 8] {
            assert_eq!(w.claim_milestone(id), 1);
        }
        assert_eq!(w.island_stamps(), 3);
        assert_eq!(w.redeem_storage_upgrade(), 1);
        assert_eq!(w.storage_capacity(), 200);
        assert!(w.storage_expanded());
        assert_eq!(w.island_stamps(), 0);
        assert_eq!(w.redeem_storage_upgrade(), 3);
        assert!(w.enter_cottage());
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        assert_eq!(w.storage_transfer(1, 201, true), 3);
        assert_eq!(w.storage_transfer(1, 200, true), 1);
        assert!(w.pockets.insert(Item::Wood, 5));
        assert_eq!(w.storage_preview(18, 1, true), 5);
        assert_eq!(w.storage_transfer(18, 1, true), 5);
        assert_eq!(w.stored_material(1), 200);
        assert_eq!(w.storage_transfer(1, 101, false), 1);
        assert_eq!(w.stored_material(1), 99);
        assert_eq!(w.pockets.count(), 101);
        assert_eq!(w.balance(), 13 * 40 - EXPANSION_COST);
    }
    #[test]
    fn expanded_storage_portable_ledger_is_funded_by_genuine_existing_achievements() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        'days: for day in 1..=31 {
            w.refresh_day(crate::calendar::CivilTime::new(2027, 1, day, 5, 0).unwrap());
            for z in 0..crate::SIZE {
                for x in 0..crate::SIZE {
                    if w.cell(x, z).feature == crate::Feature::Shell {
                        w.x = x * TILE + 500;
                        w.z = z * TILE + 500;
                        assert_eq!(w.pickup(), crate::Pickup::Collected);
                        if w.pockets.count() == 120 {
                            break 'days;
                        }
                    }
                }
            }
        }
        assert_eq!(w.pockets.count(), 120);
        for id in [0, 1, 5] {
            assert_eq!(w.claim_milestone(id), 1);
        }
        assert_eq!(w.island_stamps(), 3);
        let stamps = w.island_stamps();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.redeem_storage_upgrade(), 1);
        assert_eq!(w.island_stamps(), stamps - 3);
        assert!(w.enter_cottage());
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        assert_eq!(w.storage_transfer(1, 120, true), 1);
        assert_eq!(w.stored_material(1), 120);
        let serial = w.save();
        let mut restored = World::load(&serial).unwrap();
        assert_eq!(restored.save(), serial);
        assert_eq!(restored.storage_capacity(), 200);
        assert_eq!(restored.storage_transfer(1, 120, false), 1);
        assert_eq!(restored.pockets.count(), 120);
        assert_eq!(restored.stored_material(1), 0);
    }
    #[test]
    fn immutable_storage_review_matches_commit_on_each_genuine_fixture() {
        for fixture in [
            include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex"),
            include_str!("../../../web/tests/fixtures/dw39-stored-garden.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-chest.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex"),
        ] {
            let w = World::load_hex(fixture.trim()).unwrap();
            let before = w.save();
            for kind in [1, 2, 6, 8, 4, 5, 10, 12, 13, 16, 18, 20, 99] {
                for count in [0, 1, 2, 100, 101] {
                    for deposit in [false, true] {
                        let reviewed = w.storage_preview(kind, count, deposit);
                        let mut copy = w.clone();
                        assert_eq!(reviewed, copy.storage_transfer(kind, count, deposit));
                        assert_eq!(w.save(), before);
                        if reviewed != 1 {
                            assert_eq!(copy.save(), before);
                        } else {
                            assert_eq!(World::load(&copy.save()).unwrap().save(), copy.save());
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn chest_transaction_requires_location_and_conserves_all_items() {
        let mut w = World::new(42);
        assert_eq!(w.storage_transfer(1, 1, true), 2);
        assert_eq!(w.stored_material(9), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        assert!(w.enter_cottage());
        assert_eq!(w.storage_transfer(1, 1, true), 2);
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        room.resting = true;
        assert!(!w.at_storage());
        w.room.as_mut().unwrap().resting = false;
        assert!(w.at_storage());
        assert_eq!(w.context_hint(), 44);
        assert_eq!(w.use_furniture(), 6);
        assert_eq!(w.storage_transfer(3, 1, true), 3);
        assert_eq!(w.storage_transfer(1, 0, true), 3);
        assert_eq!(w.storage_transfer(1, 101, true), 3);
        assert_eq!(w.storage_transfer(1, 1, true), 4);
        assert_eq!(w.storage_transfer(2, 1, false), 4);
        assert!(w.pockets.insert(Item::Shell, 100));
        assert!(w.pockets.insert(Item::Twig, 15));
        assert_eq!(w.storage_transfer(1, 90, true), 1);
        assert_eq!(w.storage_transfer(2, 10, true), 1);
        assert_eq!(w.storage_transfer(2, 1, true), 5);
        assert_eq!(w.stored_material(1), 90);
        assert_eq!(w.stored_material(2), 10);
        assert_eq!(w.pockets.count(), 10);
        assert_eq!(w.pockets.twigs(), 5);
        assert_eq!(w.storage_transfer(1, 10, false), 1);
        assert_eq!(w.storage_transfer(2, 5, false), 1);
        assert_eq!(w.pockets.count(), 20);
        assert_eq!(w.pockets.twigs(), 10);
        assert!(w.pockets.insert(Item::Shell, 170));
        let before = w.clone();
        assert_eq!(w.storage_transfer(2, 1, false), 6);
        assert_eq!(w, before);
        assert!(!w.pockets.remove_material(Item::Rod, 1));
    }
    #[test]
    fn chest_retains_original_copperwake_separately() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.pockets = crate::pockets::Pockets::from_validated_harvest(
            0,
            0,
            (true, false, false, false, false, false),
            0,
            0,
            0,
            (0, 0, 0, 0, 0, 0, 0),
        )
        .unwrap();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 6, 1, 5, 0).unwrap());
        w.tree_twigs_gathered = 5;
        w.copperwake_caught = 2;
        assert!(w.pockets.insert(Item::Copperwake, 2));
        assert!(w.enter_cottage());
        let r = w.room.as_mut().unwrap();
        r.x = 4500;
        r.z = 1500;
        r.facing = (0, -1);
        assert_eq!(w.storage_transfer(20, 1, true), 1);
        assert_eq!(w.stored_material(20), 1);
        assert_eq!(w.pockets.copperwake(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.storage_transfer(20, 1, false), 1);
        assert_eq!(w.pockets.copperwake(), 2);
        assert_eq!(w.stored_material(20), 0);
    }
    #[test]
    fn chest_preserves_flower_and_fruit_provenance() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.flowers_gathered = 2;
        w.fruit_gathered = 3;
        assert!(w.pockets.insert(Item::DawnBell, 2));
        assert!(w.pockets.insert(Item::Sunpear, 3));
        assert!(w.enter_cottage());
        let r = w.room.as_mut().unwrap();
        r.x = 4500;
        r.z = 1500;
        r.facing = (0, -1);
        assert_eq!(w.storage_transfer(6, 2, true), 1);
        assert_eq!(w.storage_transfer(8, 3, true), 1);
        assert_eq!(w.pockets.flowers(), 0);
        assert_eq!(w.pockets.fruit(), 0);
        assert_eq!(w.stored_material(6), 2);
        assert_eq!(w.stored_material(8), 3);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.storage_transfer(6, 1, false), 1);
        assert_eq!(w.storage_transfer(8, 2, false), 1);
        assert_eq!(w.pockets.flowers(), 1);
        assert_eq!(w.pockets.fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn wildlife_storage_preserves_species_and_discovery_and_cannot_sell_from_chest() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.tree_twigs_gathered = 14;
        assert!(w.pockets.insert(Item::Twig, 14));
        assert_eq!(w.craft_rod(), crate::crafting::Craft::Built);
        assert_eq!(w.craft_shovel(), crate::crafting::Craft::Built);
        assert_eq!(w.craft_net(), crate::crafting::Craft::Built);
        w.fish_caught = 1;
        w.moonstripe_caught = 1;
        w.fossils_gathered = 1;
        w.insects_caught = 1;
        w.moths_caught = 1;
        let kinds = [
            (4, Item::Fish),
            (5, Item::Moonstripe),
            (10, Item::Fossil),
            (12, Item::Cedarwing),
            (13, Item::Ambermoth),
        ];
        for (_, item) in kinds {
            assert!(w.pockets.insert(item, 1));
        }
        assert!(w.enter_cottage());
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        for (kind, _) in kinds {
            assert_eq!(w.storage_transfer(kind, 1, true), 1);
            assert_eq!(w.stored_material(kind), 1);
        }
        assert_eq!(w.pockets.total(), 3);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let room = w.room.as_mut().unwrap();
        room.x = 4000;
        room.z = 6250;
        assert!(w.leave_cottage());
        assert_eq!(w.sell_fish(), crate::economy::Sale::Empty);
        assert_eq!(w.fish_caught(), 1);
        assert_eq!(w.moonstripe_caught(), 1);
        assert!(w.enter_cottage());
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        for (kind, _) in kinds {
            assert_eq!(w.storage_transfer(kind, 1, false), 1);
            assert_eq!(w.stored_material(kind), 0);
        }
        assert_eq!(w.pockets.total(), 8);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn stone_storage_prevents_sale_and_preserves_provenance() {
        let (mut w, _, _) = crate::rocks::tests::beside_rock();
        assert_eq!(w.dig_action(), 10);
        assert_eq!(w.pickup(), crate::Pickup::CollectedStone);
        w.toggle_shovel();
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        let r = w.room.as_mut().unwrap();
        r.x = 4500;
        r.z = 1500;
        r.facing = (0, -1);
        assert_eq!(w.storage_transfer(16, 1, true), 1);
        assert_eq!(w.stored_material(16), 1);
        assert_eq!(w.pockets.stones(), 0);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.storage_transfer(16, 1, false), 1);
        assert_eq!(w.pockets.stones(), 1);
        assert_eq!(w.stored_material(16), 0);
        let r = w.room.as_mut().unwrap();
        r.x = 4000;
        r.z = 6250;
        assert!(w.leave_cottage());
        assert_eq!(w.sale_quote(256), 25);
        assert_eq!(w.sell_bundle(256), 1);
        assert_eq!(w.balance(), 45);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn renewable_wood_storage_and_sale_are_conserved() {
        let mut w = crate::wood::tests::with_axe();
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        let cells = (2..32 - 2)
            .flat_map(|z| (2..32 - 2).map(move |x| (x, z)))
            .filter(|&(x, z)| {
                w.cell(x, z).feature == crate::Feature::Tree
                    && w.passable(x * TILE + 500, z * TILE + 1250)
            })
            .collect::<Vec<_>>();
        let &(x, z) = cells.first().unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        w.toggle_axe();
        assert_eq!(w.wood_action(), 1);
        assert_eq!(w.pickup(), crate::Pickup::CollectedWood);
        w.toggle_axe();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        assert_eq!(w.storage_transfer(18, 1, true), 1);
        assert_eq!(w.stored_material(18), 1);
        assert_eq!(w.pockets.wood(), 0);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.storage_transfer(18, 1, false), 1);
        let room = w.room.as_mut().unwrap();
        room.x = 4000;
        room.z = 6250;
        assert!(w.leave_cottage());
        assert_eq!(w.sale_quote(512), 30);
        assert_eq!(w.sell_bundle(512), 1);
        assert_eq!(w.balance(), 50);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
}
