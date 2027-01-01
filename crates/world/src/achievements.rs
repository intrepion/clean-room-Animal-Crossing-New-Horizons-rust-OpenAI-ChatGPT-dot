//! Original island milestones derived solely from the validated lifetime ledger.
use super::World;
pub const TARGETS: [u32; 10] = [5, 3, 3, 3, 3, 1, 2, 5, 5, 2];
pub fn milestone_target(id: u32) -> u32 {
    TARGETS.get(id as usize).copied().unwrap_or(0)
}
impl World {
    pub fn milestone_progress(&self, id: u32) -> u32 {
        match id {
            0 => self.shells_gathered(),
            1 => self.fish_caught().saturating_add(self.moonstripe_caught()),
            2 => self.flowers_gathered(),
            3 => self.fruit_planted(),
            4 => self.collection_mask().count_ones(),
            5 => u32::from(self.cottage_expanded()),
            6 => u32::from(self.alder_friendship() > 0) + u32::from(self.mira_friendship() > 0),
            7 => self.stones_gathered(),
            8 => self.wood_gathered(),
            9 => self.mira_errands(),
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
}
