//! Original island milestones derived solely from the validated lifetime ledger.
use super::World;
// Fifteen IDs preserve both 16-bit lanes of the native protocol, including its signed sentinel.
pub const TARGETS: [u32; 15] = [5, 3, 3, 3, 3, 1, 2, 5, 5, 2, 3, 2, 1, 1, 3];
pub fn milestone_target(id: u32) -> u32 {
    TARGETS.get(id as usize).copied().unwrap_or(0)
}
impl World {
    pub(super) fn stamp_spent(&self) -> u32 {
        u32::from(self.wardrobe != 0)
            + 2 * u32::from(self.pockets.expanded())
            + 3 * u32::from(self.storage_expanded)
    }
    pub fn pocket_upgrade_owned(&self) -> bool {
        self.pockets.expanded()
    }
    pub fn redeem_pocket_upgrade(&mut self) -> u32 {
        crate::improvements::purchase(self, 5)
    }

    /// 0 locked, 1 original, 2 kelp green, 3 berry, 4 twilight.
    pub fn wardrobe(&self) -> u8 {
        self.wardrobe
    }
    /// 1 purchased, 2 not at the counter, 3 already owned, 4 insufficient stamps.
    pub fn redeem_wardrobe(&mut self) -> u32 {
        crate::improvements::purchase(self, 4)
    }
    pub fn cycle_outfit(&mut self) -> u32 {
        if self.room.is_none() || self.wardrobe == 0 {
            return 0;
        }
        self.wardrobe = self.wardrobe % 4 + 1;
        u32::from(self.wardrobe)
    }

    pub fn milestone_claims(&self) -> u32 {
        u32::from(self.milestone_claims)
    }
    pub fn island_stamps(&self) -> u32 {
        self.milestone_claims.count_ones() - self.stamp_spent()
    }
    /// 0 unavailable, 1 claimed, 2 already claimed.
    pub fn claim_milestone(&mut self, id: u32) -> u32 {
        if id >= TARGETS.len() as u32 {
            return 0;
        }
        let bit = 1u16 << id;
        if self.milestone_claims & bit != 0 {
            return 2;
        }
        if self.milestone_mask() & u32::from(bit) == 0 {
            return 0;
        }
        self.milestone_claims |= bit;
        1
    }

    pub fn milestone_progress(&self, id: u32) -> u32 {
        match id {
            0 => self.shells_gathered(),
            1 => self
                .fish_caught()
                .saturating_add(self.moonstripe_caught())
                .saturating_add(self.copperwake_caught()),
            2 => self.flowers_gathered(),
            3 => self.fruit_planted(),
            4 => self.collection_mask().count_ones(),
            5 => u32::from(self.cottage_expanded()),
            6 => u32::from(self.alder_friendship() > 0) + u32::from(self.mira_friendship() > 0),
            7 => self.stones_gathered(),
            8 => self.wood_gathered(),
            9 => self.mira_errands(),
            10 => self.care_rewards(),
            11 => self.trail_badges().count_ones(),
            12 => self.catch_day_rewards(),
            13 => u32::from(self.north_pier()),
            14 => {
                u32::from(self.fish_caught() > 0)
                    + u32::from(self.moonstripe_caught() > 0)
                    + u32::from(self.copperwake_caught() > 0)
            }
            _ => 0,
        }
    }
    pub fn milestone_mask(&self) -> u32 {
        let mut mask = 0;
        for (id, &goal) in TARGETS.iter().enumerate() {
            if self.milestone_progress(id as u32) >= goal {
                mask |= 1 << id;
            }
        }
        mask
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn earned_progress_is_lifetime_based_and_stable() {
        let mut fresh = World::new(42);
        assert_eq!(fresh.island_stamps(), 0);
        assert_eq!(fresh.claim_milestone(15), 0);
        assert_eq!(fresh.claim_milestone(0), 0);
        fresh.shells_gathered = 5;
        fresh.sold_shells = 5;
        assert_eq!(fresh.claim_milestone(0), 1);
        assert_eq!(fresh.claim_milestone(0), 2);
        assert_eq!(fresh.island_stamps(), 1);
        assert_eq!(fresh.milestone_claims(), 1);
        assert_eq!(World::load(&fresh.save()).unwrap(), fresh);

        let mut w = World::new(42);
        assert_eq!(w.milestone_mask(), 0);
        assert_eq!(milestone_target(99), 0);
        assert_eq!(w.milestone_progress(99), 0);
        w.shells_gathered = 5;
        w.sold_shells = 5;
        w.fish_caught = u32::MAX;
        w.moonstripe_caught = 1;
        w.flowers_gathered = 3;
        w.fruit_planted = 3;
        w.fish_donations = 3;
        w.fossil_donated = true;
        w.cottage_expanded = true;
        w.alder_friendship = 1;
        w.mira_friendship = 1;
        w.stones_gathered = 5;
        w.wood_gathered = 5;
        w.mira_errands = 2;
        assert_eq!(w.milestone_progress(1), u32::MAX);
        assert_eq!(w.milestone_mask(), 1023);
        assert_eq!(milestone_target(8), 5);
        w.mira_friendship = 0;
        assert_eq!(w.milestone_mask(), 1023 ^ (1 << 6));
        w.wood_gathered = 4;
        assert_eq!(w.milestone_mask(), 1023 ^ (1 << 6) ^ (1 << 8));
    }
    #[test]
    fn five_new_island_milestones_use_permanent_progress_and_claim_once() {
        use crate::{TILE, calendar::CivilTime, trail::STATIONS};
        let mut w = World::new(42);
        for id in 10..15 {
            assert_eq!(w.milestone_progress(id), 0);
            assert_eq!(w.claim_milestone(id), 0);
        }
        let first = CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        let second = CivilTime::new(2027, 3, 6, 12, 0).unwrap();
        for time in [first, second] {
            w.refresh_day(time);
            for (i, (x, z)) in STATIONS.into_iter().enumerate() {
                w.x = x * TILE + 500;
                w.z = z * TILE + 500;
                assert_eq!(
                    w.stamp_trail(time, time.date_key(), i as u32 + 1),
                    if i == 3 { 2 } else { 1 }
                );
            }
        }
        assert_eq!(w.milestone_progress(11), 2);
        assert_eq!(w.claim_milestone(11), 1);
        assert_eq!(w.claim_milestone(11), 2);
        let saved = w.save();
        assert_eq!(World::load(&saved).unwrap().save(), saved);
        // The independent lifetime care count must reach its exact threshold.
        w.care.claims = 2;
        assert_eq!(w.claim_milestone(10), 0);
        w.care.claims = 3;
        assert_eq!(w.claim_milestone(10), 1);
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let time = CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        assert_eq!(w.claim_milestone(12), 0);
        assert_eq!(w.claim_milestone(13), 1);
        assert_eq!(w.claim_catch_day(time, 20270117), 1);
        assert_eq!(w.claim_milestone(12), 1);
        assert_eq!(w.claim_milestone(12), 2);
        assert_eq!(w.claim_milestone(13), 2);
        let saved = w.save();
        assert_eq!(World::load(&saved).unwrap().save(), saved);
        w.fish_caught = 1;
        w.moonstripe_caught = 1;
        w.copperwake_caught = 0;
        assert_eq!(w.milestone_progress(14), 2);
        assert_eq!(w.claim_milestone(14), 0);
        w.copperwake_caught = 1;
        assert_eq!(w.claim_milestone(14), 1);
        assert_eq!(w.milestone_claims() & (1 << 15), 0);
    }
    #[test]
    fn wardrobe_spends_one_earned_stamp_and_changes_outfit_only_at_home() {
        let mut w = World::new(42);
        assert_eq!(w.wardrobe(), 0);
        assert_eq!(w.redeem_wardrobe(), 2);
        assert_eq!(w.cycle_outfit(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.redeem_wardrobe(), 4);
        assert!(w.enter_cottage());
        assert_eq!(w.cycle_outfit(), 0);
        assert!(w.leave_cottage());
        w.shells_gathered = 5;
        w.sold_shells = 5;
        assert_eq!(w.claim_milestone(0), 1);
        assert_eq!(w.island_stamps(), 1);
        assert_eq!(w.redeem_wardrobe(), 1);
        assert_eq!(w.island_stamps(), 0);
        assert_eq!(w.wardrobe(), 1);
        assert_eq!(w.redeem_wardrobe(), 3);
        assert_eq!(w.cycle_outfit(), 0);
        assert!(w.enter_cottage());
        for next in [2, 3, 4, 1, 2] {
            assert_eq!(w.cycle_outfit(), next);
            assert_eq!(World::load(&w.save()).unwrap(), w);
        }
        assert_eq!(w.island_stamps(), 0);
        assert_eq!(w.balance(), 200);
    }
    #[test]
    fn pocket_upgrade_is_atomic_and_allows_thirty_real_slots() {
        use crate::{Pickup, TILE, crafting::Craft, pockets::Item};
        let mut w = World::new(42);
        assert_eq!(w.pockets.capacity(), 20);
        assert!(!w.pocket_upgrade_owned());
        assert_eq!(w.redeem_pocket_upgrade(), 2);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_rod(), Craft::Built);
        assert_eq!(w.redeem_pocket_upgrade(), 4);
        w.shells_gathered = 5;
        w.sold_shells = 5;
        w.fish_caught = 3;
        w.sold_fish = 3;
        assert_eq!(w.claim_milestone(0), 1);
        assert_eq!(w.claim_milestone(1), 1);
        assert_eq!(w.island_stamps(), 2);
        assert!(!w.pockets.insert(Item::Fish, 20));
        assert_eq!(w.redeem_pocket_upgrade(), 1);
        assert!(w.pocket_upgrade_owned());
        assert_eq!(w.pockets.capacity(), 30);
        assert_eq!(w.redeem_pocket_upgrade(), 3);
        assert_eq!(w.island_stamps(), 0);
        assert_eq!(w.redeem_wardrobe(), 4);
        assert!(w.pockets.insert(Item::Fish, 29));
        w.fish_caught += 29;
        assert_eq!(w.pockets.slot(29), Some((Item::Fish, 1)));
        assert_eq!(w.pockets.slot(30), None);
        assert!(!w.pockets.insert(Item::Fish, 1));
        assert_eq!(World::load(&w.save()).unwrap(), w);
    }
}
