//! One daily, explicitly accepted neighbor errand. Rewards are derived from completed deliveries.
use super::World;
pub const SHELL_ERRAND_REWARD: u64 = 100;
pub const TWIG_ERRAND_REWARD: u64 = 80;
pub const STONE_ERRAND_REWARD: u64 = 90;
pub const WOOD_ERRAND_REWARD: u64 = 110;
pub const fn errand_name(kind: u32) -> Option<&'static str> {
    match kind {
        1 => Some("shell"),
        2 => Some("twig"),
        3 => Some("stone"),
        4 => Some("wood"),
        _ => None,
    }
}

impl World {
    pub fn mira_errands(&self) -> u32 {
        self.mira_errands
    }
    pub(super) fn mira_shell_errands(&self) -> u32 {
        self.mira_errands
            - self.mira_twig_errands
            - self.mira_stone_errands
            - self.mira_wood_errands
    }
    pub(super) fn shell_disposed(&self) -> u64 {
        u64::from(self.sold_shells)
            + u64::from(self.gifted_shells)
            + u64::from(self.mira_shell_errands())
    }
    pub(super) fn mira_reward_total(&self) -> u64 {
        u64::from(self.mira_shell_errands()) * SHELL_ERRAND_REWARD
            + u64::from(self.mira_twig_errands) * TWIG_ERRAND_REWARD
            + u64::from(self.mira_stone_errands) * STONE_ERRAND_REWARD
            + u64::from(self.mira_wood_errands) * WOOD_ERRAND_REWARD
    }
    pub fn mira_errand_kind(&self) -> u32 {
        if self.mira_errand_status() == 0 {
            return 0;
        }
        if self.mira_errand_accepted == self.daily_key {
            return u32::from(self.mira_errand_kind);
        }
        match self.daily_key % 100 {
            7 | 21 if self.pockets.has_shovel() => 3,
            14 | 28 if self.pockets.has_axe() => 4,
            _ => {
                if self.daily_key % 2 == 1 {
                    1
                } else {
                    2
                }
            }
        }
    }
    pub fn mira_errand_reward(&self) -> u32 {
        match self.mira_errand_kind() {
            1 => SHELL_ERRAND_REWARD as u32,
            2 => TWIG_ERRAND_REWARD as u32,
            3 => STONE_ERRAND_REWARD as u32,
            4 => WOOD_ERRAND_REWARD as u32,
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
    /// Accept or deliver only the exact reviewed day, status, and requested material.
    pub fn reviewed_mira_errand(&mut self, day: u32, expected: u32, kind: u32) -> u32 {
        if self.daily_key() != day
            || self.mira_errand_status() != expected
            || self.mira_errand_kind() != kind
        {
            return 2;
        }
        match expected {
            1 => self.accept_mira_errand(),
            2 => self.complete_mira_errand(),
            _ => 2,
        }
    }
    pub fn accept_mira_errand(&mut self) -> u32 {
        if self.mira_errand_status() != 1 {
            return 2;
        }
        self.mira_errand_kind = self.mira_errand_kind() as u8;
        self.mira_errand_accepted = self.daily_key;
        1
    }
    /// 1 delivered, 2 no active errand, 3 no retained requested item.
    pub fn complete_mira_errand(&mut self) -> u32 {
        if self.mira_errand_status() != 2 {
            return 2;
        }
        if self.mira_errands == u32::MAX {
            return 3;
        }
        use super::pockets::Item;
        match self.mira_errand_kind {
            1 => {
                if self.shell_disposed() >= u64::from(self.shells_gathered)
                    || !self.pockets.remove_shell()
                {
                    return 3;
                }
            }
            2 => {
                if !self.pockets.remove_material(Item::Twig, 1) {
                    return 3;
                }
                self.mira_twig_errands += 1;
            }
            3 => {
                if !self.pockets.remove_material(Item::Stone, 1) {
                    return 3;
                }
                self.mira_stone_errands += 1;
            }
            4 => {
                if !self.pockets.remove_material(Item::Wood, 1) {
                    return 3;
                }
                self.mira_wood_errands += 1;
            }
            _ => return 2,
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
    fn stale_material_review_rejects_changed_day_status_and_kind() {
        for (fixture, kind) in [
            (
                include_str!("../../../web/tests/fixtures/mira-stone-request.hex"),
                3,
            ),
            (
                include_str!("../../../web/tests/fixtures/mira-wood-request.hex"),
                4,
            ),
        ] {
            let mut w = World::load_hex(fixture.trim()).unwrap();
            let day = w.daily_key();
            let before = w.save_hex();
            assert_eq!(w.reviewed_mira_errand(day - 1, 1, kind), 2);
            assert_eq!(w.reviewed_mira_errand(day, 2, kind), 2);
            assert_eq!(w.reviewed_mira_errand(day, 1, 1), 2);
            assert_eq!(w.save_hex(), before);
            assert_eq!(w.reviewed_mira_errand(day, 1, kind), 1);
            let accepted = w.save_hex();
            assert_eq!(w.reviewed_mira_errand(day, 1, kind), 2);
            assert_eq!(w.save_hex(), accepted);
            assert_eq!(w.reviewed_mira_errand(day, 2, kind), 1);
            assert_eq!(w.reviewed_mira_errand(day, 3, kind), 2);
            assert_eq!(World::load(&w.save()).unwrap(), w);
        }
    }
    #[test]
    fn material_errands_unlock_with_tools_and_conserve_each_lifetime_ledger() {
        for (fixture, day, kind, reward, item) in [
            (
                include_str!("../../../web/tests/fixtures/dw46-stone.hex"),
                7,
                3,
                90,
                Item::Stone,
            ),
            (
                include_str!("../../../web/tests/fixtures/dw48-wood.hex"),
                14,
                4,
                110,
                Item::Wood,
            ),
        ] {
            let mut w = World::load_hex(fixture.trim()).unwrap();
            w.sold_shells = 13;
            w.shells_gathered = 13;
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert_eq!(w.buy_cottage_expansion(), 1);
            assert_eq!(w.invite_mira(), 1);
            let site = i32::from(w.mira_site()) - 1;
            w.x = site % 32 * 1000 + 500;
            w.z = site / 32 * 1000 + 1250;
            w.facing = (0, -1);
            let time = CivilTime::new(2027, 1, day, 12, 0).unwrap();
            w.refresh_day(time);
            w.greet_mira();
            assert_eq!(w.mira_errand_kind(), kind);
            assert_eq!(w.mira_errand_reward(), reward);
            assert_eq!(w.accept_mira_errand(), 1);
            let held = w.pockets;
            let cash = w.balance();
            let accepted = w.save_hex();
            assert_eq!(World::load_hex(&accepted).unwrap(), w);
            let mut wrong_day = w.clone();
            wrong_day.mira_errand_accepted -= 1;
            assert_eq!(
                World::load(&wrong_day.save()),
                Err(crate::save::SaveError::Errand)
            );

            assert!(w.pockets.remove_material(item, 1));
            assert_eq!(w.complete_mira_errand(), 3);
            w.pockets = held;
            assert_eq!(w.complete_mira_errand(), 1);
            assert_eq!(w.balance(), cash + u64::from(reward));
            assert_eq!(w.mira_errands(), 1);
            assert_eq!(w.mira_shell_errands(), 0);
            assert_eq!(w.shell_disposed(), 13);
            assert_eq!(w.complete_mira_errand(), 2);
            assert_eq!(World::load(&w.save()).unwrap(), w);
        }
        let mut w = World::new(42);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert_eq!(w.invite_mira(), 1);
        let site = i32::from(w.mira_site()) - 1;
        w.x = site % 32 * 1000 + 500;
        w.z = site / 32 * 1000 + 1250;
        w.facing = (0, -1);
        for (day, kind) in [(7, 1), (14, 2)] {
            w.refresh_day(CivilTime::new(2027, 1, day, 12, 0).unwrap());
            w.greet_mira();
            assert_eq!(w.mira_errand_kind(), kind);
        }
        for (kind, name) in [(1, "shell"), (2, "twig"), (3, "stone"), (4, "wood")] {
            assert_eq!(errand_name(kind), Some(name));
        }
        assert_eq!(errand_name(5), None);
        let old = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex").trim(),
        )
        .unwrap();
        for kind in [3, 4] {
            let mut wrong_tool = old.clone();
            wrong_tool.mira_errand_kind = kind;
            assert_eq!(
                World::load(&wrong_tool.save()),
                Err(crate::save::SaveError::Errand)
            );
        }

        assert_eq!(w.accept_mira_errand(), 1);
        w.mira_errand_kind = 5;
        assert_eq!(w.complete_mira_errand(), 2);
    }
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
