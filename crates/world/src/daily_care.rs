//! An original daily island-care board. Goals restart only on forward civil
//! gameplay days, and lifetime reward totals are conserved in the save.
use super::{World, calendar::day_ordinal, mix};
pub const REWARD: u64 = 40;
pub(super) const RECORD_BYTES: usize = 14;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ledger {
    pub kind: u8,
    pub claimed: bool,
    pub shells: u32,
    pub activity: u32,
    pub claims: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CareBoard {
    pub day: u32,
    pub kind: u32,
    pub shells: u32,
    pub greeted: bool,
    pub activity: u32,
    pub claimed: bool,
    pub claims: u32,
}
impl CareBoard {
    pub fn complete(self) -> bool {
        self.shells >= 2 && self.greeted && self.activity >= 1
    }
}
impl Ledger {
    pub(super) fn encode(self) -> [u8; RECORD_BYTES] {
        let mut bytes = [0; RECORD_BYTES];
        bytes[0] = self.kind;
        bytes[1] = u8::from(self.claimed);
        bytes[2..6].copy_from_slice(&self.shells.to_le_bytes());
        bytes[6..10].copy_from_slice(&self.activity.to_le_bytes());
        bytes[10..14].copy_from_slice(&self.claims.to_le_bytes());
        bytes
    }
    pub(super) fn decode(bytes: [u8; RECORD_BYTES]) -> Option<Self> {
        if bytes[1] > 1 {
            return None;
        }
        let at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        Some(Self {
            kind: bytes[0],
            claimed: bytes[1] == 1,
            shells: at(2),
            activity: at(6),
            claims: at(10),
        })
    }
}
impl World {
    fn care_count(&self, kind: u8) -> u32 {
        match kind {
            1 => self.tree_twigs_gathered,
            2 => self
                .fish_caught
                .saturating_add(self.moonstripe_caught)
                .saturating_add(self.copperwake_caught),
            3 => self.stones_gathered,
            4 => self.wood_gathered,
            5 => self.insects_caught.saturating_add(self.moths_caught),
            _ => 0,
        }
    }
    pub(super) fn begin_care_day(&mut self) {
        let mut eligible = [1, 0, 0, 0, 0];
        let mut n = 1;
        for (kind, ready) in [
            (2, self.has_rod()),
            (3, self.has_shovel()),
            (4, self.has_axe()),
            (5, self.has_net()),
        ] {
            if ready {
                eligible[n] = kind;
                n += 1;
            }
        }
        let kind = eligible[(mix(self.seed ^ self.daily_key) as usize) % n];
        self.care = Ledger {
            kind,
            claimed: false,
            shells: self.shells_gathered,
            activity: self.care_count(kind),
            claims: self.care.claims,
        };
    }
    pub fn care_board(&self) -> Option<CareBoard> {
        if self.care.kind == 0 {
            return None;
        }
        Some(CareBoard {
            day: self.daily_key,
            kind: u32::from(self.care.kind),
            shells: self.shells_gathered.saturating_sub(self.care.shells).min(2),
            greeted: self.alder_chat_day == self.daily_key,
            activity: self
                .care_count(self.care.kind)
                .saturating_sub(self.care.activity)
                .min(1),
            claimed: self.care.claimed,
            claims: self.care.claims,
        })
    }
    /// 0 not available, 1 reward claimed, 2 unfinished, 3 already claimed, 4 stale day.
    pub fn claim_care_reward(&mut self, expected_day: u32) -> u32 {
        let Some(board) = self.care_board() else {
            return 0;
        };
        if expected_day != board.day {
            return 4;
        }
        if board.claimed {
            return 3;
        }
        if !board.complete() {
            return 2;
        }
        self.care.claimed = true;
        self.care.claims += 1;
        1
    }
    pub fn care_rewards(&self) -> u32 {
        self.care.claims
    }
    pub(super) fn valid_care(&self) -> bool {
        if self.care.kind == 0 {
            return self.care == Ledger::default();
        }
        if self.daily_key == 0
            || self.care.shells > self.shells_gathered
            || self.care.activity > self.care_count(self.care.kind)
        {
            return false;
        }
        if self.care.claims > self.shells_gathered / 2
            || self.care.claims > day_ordinal(self.daily_key) + 1
        {
            return false;
        }
        let earned_kind = match self.care.kind {
            1 => true,
            2 => self.has_rod(),
            3 => self.has_shovel(),
            4 => self.has_axe(),
            5 => self.has_net(),
            _ => return false,
        };
        earned_kind
            && (!self.care.claimed
                || (self.care.claims > 0 && self.care_board().is_some_and(CareBoard::complete)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::CivilTime;
    fn day(n: u32) -> CivilTime {
        CivilTime::new(2027, 1, n, 5, 0).unwrap()
    }
    #[test]
    fn forward_days_freeze_goals_and_reward_only_once() {
        let mut w = World::new(42);
        assert_eq!(w.care_board(), None);
        assert_eq!(w.claim_care_reward(0), 0);
        assert_eq!(w.care_rewards(), 0);
        w.refresh_day(day(1));
        assert_eq!(w.care_board().unwrap().kind, 1);
        assert_eq!(w.claim_care_reward(20270101), 2);
        assert_eq!(w.claim_care_reward(20270102), 4);
        w.shells_gathered = 2;
        w.alder_chat_day = 20270101;
        w.alder_friendship = 1;
        w.tree_twigs_gathered = 1;
        assert!(w.pockets.insert(crate::pockets::Item::Shell, 2));
        assert!(w.pockets.insert(crate::pockets::Item::Twig, 1));
        let board = w.care_board().unwrap();
        assert!(board.complete());
        let coins = w.balance();
        assert_eq!(w.claim_care_reward(board.day), 1);
        assert_eq!(w.balance(), coins + REWARD);
        assert_eq!(w.claim_care_reward(board.day), 3);
        assert_eq!(w.care_rewards(), 1);
        assert!(w.valid_care());
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert!(!w.refresh_day(day(1)));
        assert!(w.refresh_day(day(2)));
        let next = w.care_board().unwrap();
        assert!(!next.complete());
        assert_eq!(next.claims, 1);
        assert!(!next.claimed);
        assert_eq!(next.shells, 0);
        assert_eq!(w.claim_care_reward(board.day), 4);
        assert!(!w.refresh_day(day(1)));
        assert_eq!(w.balance(), coins + REWARD);
        assert!(w.refresh_day(day(5)));
        assert_eq!(w.care_rewards(), 1);
    }
    #[test]
    fn available_tools_choose_only_achievable_daily_bonus_and_counts() {
        let mut found = [false; 5];
        for seed in 0..128 {
            let mut w = World::new(seed);
            w.pockets = crate::pockets::Pockets::from_validated_harvest(
                0,
                0,
                (true, false, true, true, true, false),
                0,
                0,
                0,
                (0, 0, 0, 0, 0, 0, 0),
            )
            .unwrap();
            w.refresh_day(day(1));
            let kind = w.care.kind;
            found[(kind - 1) as usize] = true;
            assert!(w.valid_care());
            w.tree_twigs_gathered = 3;
            w.fish_caught = 1;
            w.moonstripe_caught = 2;
            w.stones_gathered = 3;
            w.wood_gathered = 3;
            w.insects_caught = 2;
            w.moths_caught = 1;
            assert_eq!(w.care_count(kind), 3);
            assert_eq!(w.care_board().unwrap().activity, 1);
        }
        assert_eq!(found, [true; 5]);
        assert_eq!(World::new(42).care_count(0), 0);
    }
    #[test]
    fn malformed_daily_records_reject() {
        let mut w = World::new(42);
        assert!(w.valid_care());
        w.care.claims = 1;
        assert!(!w.valid_care());
        w.care = Ledger::default();
        w.refresh_day(day(1));
        let good = w.care;
        assert_eq!(Ledger::decode(good.encode()), Some(good));
        let mut raw = good.encode();
        raw[1] = 2;
        assert_eq!(Ledger::decode(raw), None);
        for bad in [
            Ledger { kind: 6, ..good },
            Ledger { shells: 1, ..good },
            Ledger {
                activity: 1,
                ..good
            },
            Ledger { claims: 1, ..good },
            Ledger {
                claimed: true,
                ..good
            },
            Ledger { kind: 2, ..good },
            Ledger { kind: 3, ..good },
            Ledger { kind: 4, ..good },
            Ledger { kind: 5, ..good },
        ] {
            w.care = bad;
            assert!(!w.valid_care());
        }
        w.care = Ledger {
            claimed: true,
            claims: 1,
            ..good
        };
        w.shells_gathered = 2;
        assert!(!w.valid_care());
        w.alder_chat_day = w.daily_key;
        assert!(!w.valid_care());
        w.care = good;
        w.daily_key = 0;
        assert!(!w.valid_care());
        w.daily_key = 20270101;
        w.shells_gathered = u32::MAX;
        w.care.claims = u32::MAX / 2;
        assert!(!w.valid_care());
    }
}
