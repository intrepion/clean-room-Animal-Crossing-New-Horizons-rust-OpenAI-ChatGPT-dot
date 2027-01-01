//! One daily, explicitly accepted neighbor errand. Rewards are derived from completed deliveries.
use super::World;
pub const SHELL_ERRAND_REWARD: u64 = 100;
pub const TWIG_ERRAND_REWARD: u64 = 80;
impl World {
    pub fn mira_errands(&self) -> u32 {
        self.mira_errands
    }
    pub(super) fn shell_disposed(&self) -> u64 {
        u64::from(self.sold_shells)
            + u64::from(self.gifted_shells)
            + u64::from(self.mira_errands - self.mira_twig_errands)
    }
    pub(super) fn mira_reward_total(&self) -> u64 {
        u64::from(self.mira_errands - self.mira_twig_errands) * SHELL_ERRAND_REWARD
            + u64::from(self.mira_twig_errands) * TWIG_ERRAND_REWARD
    }
    pub fn mira_errand_kind(&self) -> u32 {
        if self.mira_errand_status() == 0 {
            return 0;
        }
        if self.mira_errand_accepted == self.daily_key {
            return u32::from(self.mira_errand_kind);
        }
        if self.daily_key % 2 == 1 { 1 } else { 2 }
    }
    pub fn mira_errand_reward(&self) -> u32 {
        match self.mira_errand_kind() {
            1 => SHELL_ERRAND_REWARD as u32,
            2 => TWIG_ERRAND_REWARD as u32,
            _ => 0,
        }
    }
    /// 0 unavailable, 1 offered, 2 accepted, 3 completed today.
    pub fn mira_errand_status(&self) -> u32 {
        if self.facing_resident() != 2
            || self.daily_key == 0
            || self.mira_chat_day != self.daily_key
        {
            return 0;
        }
        if self.mira_errand_completed == self.daily_key {
            return 3;
        }
        if self.mira_errand_accepted == self.daily_key {
            return 2;
        }
        1
    }
    pub fn accept_mira_errand(&mut self) -> u32 {
        if self.mira_errand_status() != 1 {
            return 2;
        }
        self.mira_errand_kind = self.mira_errand_kind() as u8;
        self.mira_errand_accepted = self.daily_key;
        1
    }
    /// 1 delivered, 2 no active errand, 3 no retained shell.
    pub fn complete_mira_errand(&mut self) -> u32 {
        if self.mira_errand_status() != 2 {
            return 2;
        }
        if self.mira_errands == u32::MAX {
            return 3;
        }
        if self.mira_errand_kind == 1 {
            if self.shell_disposed() >= u64::from(self.shells_gathered)
                || !self.pockets.remove_shell()
            {
                return 3;
            }
        } else {
            if !self.pockets.remove_material(super::pockets::Item::Twig, 1) {
                return 3;
            }
            self.mira_twig_errands += 1;
        }
        self.mira_errands += 1;
        self.mira_errand_completed = self.daily_key;
        self.mira_friendship = (self.mira_friendship + 2).min(100);
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calendar::CivilTime, pockets::Item};
    #[test]
    fn explicit_daily_errand_is_atomic_and_rewards_once() {
        let mut w = World::new(42);
        assert_eq!(w.mira_errand_status(), 0);
        assert_eq!(w.accept_mira_errand(), 2);
        assert_eq!(w.complete_mira_errand(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        assert_eq!(w.invite_mira(), 1);
        let i = i32::from(w.mira_site()) - 1;
        w.x = i % 32 * 1000 + 500;
        w.z = i / 32 * 1000 + 1250;
        w.facing = (0, -1);
        assert_eq!(w.mira_errand_status(), 0);
        let t = |day| CivilTime::new(2027, 1, day, 5, 0).unwrap();
        w.refresh_day(t(1));
        assert_eq!(w.mira_errand_status(), 0);
        assert_eq!(w.greet_mira(), 1);
        assert_eq!(w.mira_errand_status(), 1);
        assert_eq!(w.complete_mira_errand(), 2);
        assert_eq!(w.accept_mira_errand(), 1);
        assert_eq!(w.accept_mira_errand(), 2);
        assert_eq!(w.mira_errand_status(), 2);
        assert_eq!(w.complete_mira_errand(), 3);
        w.shells_gathered += 1;
        assert_eq!(w.complete_mira_errand(), 3);
        assert!(w.pockets.insert(Item::Shell, 1));
        assert_eq!(w.complete_mira_errand(), 1);
        assert_eq!(w.balance(), 120);
        assert_eq!(w.mira_errands(), 1);
        assert_eq!(w.mira_friendship(), 3);
        assert_eq!(w.mira_errand_status(), 3);
        assert_eq!(w.complete_mira_errand(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(t(2));
        w.greet_mira();
        assert_eq!(w.mira_errand_status(), 1);
        assert_eq!(w.accept_mira_errand(), 1);
        w.refresh_day(t(3));
        w.greet_mira();
        assert_eq!(w.complete_mira_errand(), 2);
        assert_eq!(w.accept_mira_errand(), 1);
        assert_eq!(w.mira_errands(), 1);
        w.refresh_day(t(2));
        assert_eq!(w.mira_errand_status(), 2);
        assert_eq!(w.balance(), 120);
    }
    #[test]
    fn twig_errand_varies_by_day_and_retains_accepted_kind() {
        let mut w = World::new(42);
        assert_eq!(w.mira_errand_kind(), 0);
        assert_eq!(w.mira_errand_reward(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        assert_eq!(w.invite_mira(), 1);
        let i = i32::from(w.mira_site()) - 1;
        w.x = i % 32 * 1000 + 500;
        w.z = i / 32 * 1000 + 1250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        w.greet_mira();
        assert_eq!(w.mira_errand_kind(), 2);
        assert_eq!(w.mira_errand_reward(), 80);
        assert_eq!(w.accept_mira_errand(), 1);
        assert_eq!(w.mira_errand_kind(), 2);
        assert_eq!(w.complete_mira_errand(), 3);
        w.tree_twigs_gathered = 1;
        assert!(w.pockets.insert(Item::Twig, 1));
        assert_eq!(w.complete_mira_errand(), 1);
        assert_eq!(w.balance(), 100);
        assert_eq!(w.mira_reward_total(), 80);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(CivilTime::new(2027, 1, 3, 5, 0).unwrap());
        w.greet_mira();
        assert_eq!(w.mira_errand_kind(), 1);
        assert_eq!(w.mira_errand_reward(), 100);
        assert_eq!(w.accept_mira_errand(), 1);
        w.mira_errands = u32::MAX;
        assert_eq!(w.complete_mira_errand(), 3);
    }
}
