//! Original Northlight Catch Day: monthly pier fishing, seasonal pennants,
//! and one checked fictional-coin reward. No external time or services.
use super::{
    TILE, World,
    calendar::{CivilTime, day_ordinal},
};
pub const OPEN_MINUTE: u32 = 480;
pub const CLOSE_MINUTE: u32 = 1020;
pub const REWARD: u64 = 120;
pub const GOAL: u32 = 3;
pub const PENNANT_COLORS: [u32; 4] = [0x365E80, 0xC46B79, 0xD4A743, 0x77568A];
pub(super) const RECORD_BYTES: usize = 11;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ledger {
    day: u32,
    catches: u8,
    claimed: bool,
    pennants: u8,
    completed: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Review {
    pub day: u32,
    pub on_pier: bool,
    pub catches: u32,
    pub claimed: bool,
    pub pennants: u32,
    pub completed: u32,
}
pub fn is_catch_day(day: u32) -> bool {
    day != 0
        && CivilTime::valid_day_key(day)
        && (15..=21).contains(&(day % 100))
        && (day_ordinal(day) + 1).is_multiple_of(7)
}
fn season_bit(day: u32) -> u8 {
    1 << match day / 100 % 100 {
        3..=5 => 1,
        6..=8 => 2,
        9..=11 => 3,
        _ => 0,
    }
}
impl World {
    pub fn catch_day_open(&self, t: CivilTime) -> u32 {
        if self.north_pier()
            && is_catch_day(self.daily_key)
            && t.gameplay_day() == self.daily_key
            && (OPEN_MINUTE..CLOSE_MINUTE).contains(&t.minute_of_day())
        {
            self.daily_key
        } else {
            0
        }
    }
    pub fn on_north_pier(&self) -> bool {
        self.room().is_none() && self.pier_at(self.x.div_euclid(TILE), self.z.div_euclid(TILE))
    }
    /// Read-only, scoped to the adopted day. Historical pennants are always visible.
    pub fn catch_day_review(&self, t: CivilTime) -> Review {
        let day = self.catch_day_open(t);
        let current = day != 0 && self.catch_day.day == day;
        Review {
            day,
            on_pier: self.on_north_pier(),
            catches: if current {
                u32::from(self.catch_day.catches)
            } else {
                0
            },
            claimed: current && self.catch_day.claimed,
            pennants: u32::from(self.catch_day.pennants),
            completed: self.catch_day.completed,
        }
    }
    pub(super) fn record_pier_catch(&mut self, t: CivilTime) {
        let day = self.catch_day_open(t);
        if day == 0 || !self.on_north_pier() {
            return;
        }
        if self.catch_day.day != day {
            self.catch_day.day = day;
            self.catch_day.catches = 0;
            self.catch_day.claimed = false;
        }
        self.catch_day.catches = (self.catch_day.catches + 1).min(GOAL as u8);
    }
    /// 0 closed, 1 claimed, 2 unfinished, 3 already claimed, 4 stale or not on pier.
    pub fn claim_catch_day(&mut self, t: CivilTime, expected: u32) -> u32 {
        let r = self.catch_day_review(t);
        if r.day == 0 {
            return 0;
        }
        if r.day != expected || !r.on_pier {
            return 4;
        }
        if r.claimed {
            return 3;
        }
        if r.catches < GOAL {
            return 2;
        }
        self.catch_day.claimed = true;
        self.catch_day.completed += 1;
        self.catch_day.pennants |= season_bit(r.day);
        1
    }
    pub fn catch_day_pennants(&self) -> u32 {
        u32::from(self.catch_day.pennants)
    }
    pub fn catch_day_rewards(&self) -> u32 {
        self.catch_day.completed
    }
    pub(super) fn encode_catch_day(&self) -> [u8; RECORD_BYTES] {
        let mut b = [0; RECORD_BYTES];
        b[..4].copy_from_slice(&self.catch_day.day.to_le_bytes());
        b[4] = self.catch_day.catches;
        b[5] = u8::from(self.catch_day.claimed);
        b[6] = self.catch_day.pennants;
        b[7..].copy_from_slice(&self.catch_day.completed.to_le_bytes());
        b
    }
    pub(super) fn decode_catch_day(&mut self, b: [u8; RECORD_BYTES]) -> bool {
        let claimed = match b[5] {
            0 => false,
            1 => true,
            _ => return false,
        };
        let r = Ledger {
            day: u32::from_le_bytes(b[..4].try_into().unwrap()),
            catches: b[4],
            claimed,
            pennants: b[6],
            completed: u32::from_le_bytes(b[7..].try_into().unwrap()),
        };
        if r.day == 0 {
            return r == Ledger::default();
        }
        if !self.north_pier()
            || !self.has_rod()
            || !is_catch_day(r.day)
            || r.day > self.daily_key
            || !(1..=GOAL as u8).contains(&r.catches)
            || r.pennants > 15
        {
            return false;
        }
        let months = (r.day / 10000 - 1) * 12 + r.day / 100 % 100;
        let possible = months - u32::from(!r.claimed);
        let lifetime = u64::from(self.fish_caught)
            + u64::from(self.moonstripe_caught)
            + u64::from(self.copperwake_caught);
        let necessary = u64::from(r.completed) * u64::from(GOAL)
            + if r.claimed { 0 } else { u64::from(r.catches) };
        if r.completed > possible
            || r.pennants.count_ones() > r.completed
            || (r.completed == 0) != (r.pennants == 0)
            || necessary > lifetime
        {
            return false;
        }
        if r.claimed
            && (r.catches != GOAL as u8 || r.completed == 0 || r.pennants & season_bit(r.day) == 0)
        {
            return false;
        }
        self.catch_day = r;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::fishing::FishAction;
    fn land(w: &mut World, t: CivilTime) {
        assert_eq!(w.fish_action_at(t), FishAction::Cast);
        for _ in 0..250 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action_at(t), FishAction::Landed);
    }
    #[test]
    fn calendar_is_third_sunday_and_obeys_adopted_clock() {
        assert!(!is_catch_day(0));
        assert!(!is_catch_day(20270230));
        assert!(!is_catch_day(20270110));
        assert!(!is_catch_day(20270116));
        assert!(is_catch_day(20270117));
        assert!(is_catch_day(20270221));
        assert!(is_catch_day(20271219));
        for (key, bit) in [(20270117, 1), (20270418, 2), (20270718, 4), (20271017, 8)] {
            assert_eq!(season_bit(key), bit);
        }
        let mut w = World::new(42);
        let t = CivilTime::new(2027, 1, 17, 8, 0).unwrap();
        assert_eq!(w.claim_catch_day(t, 20270117), 0);
        w.refresh_day(t);
        assert_eq!(w.catch_day_open(t), 0);
    }
    #[test]
    fn earned_catch_day_reward_can_fund_exact_balance_bench_and_reload() {
        let mut w = World::new(42);
        let t = CivilTime::new(2027, 1, 17, 8, 0).unwrap();
        w.refresh_day(t);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == crate::Feature::Shell && w.sold_shells < 8 {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), crate::Pickup::Collected);
                    w.x = 13500;
                    w.z = 14250;
                    w.facing = (0, -1);
                    assert_eq!(w.sell_shell(), crate::economy::Sale::Sold);
                }
            }
        }
        assert_eq!(w.balance(), 320);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 500;
            assert_eq!(w.pickup(), crate::Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_rod(), crate::crafting::Craft::Built);
        assert_eq!(w.build_pier(), 1);
        assert_eq!(w.balance(), 80);
        w.x = 15500;
        w.z = 500;
        w.facing = (0, -1);
        assert_eq!(w.toggle_rod(), 1);
        for _ in 0..3 {
            land(&mut w, t);
        }
        assert_eq!(w.claim_catch_day(t, 20270117), 1);
        assert_eq!(w.balance(), 200);
        w.toggle_rod();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_bench(), 1);
        assert_eq!(w.balance(), 0);
        let saved = w.save();
        assert_eq!(World::load(&saved).unwrap().save(), saved);
    }
    #[test]
    fn real_pier_catches_only_count_during_event_and_one_reward_survives_reload() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert!(w.has_rod());
        assert_eq!(w.build_pier(), 1);
        let cash = w.balance();
        let t = CivilTime::new(2027, 1, 17, 8, 0).unwrap();
        let earlier = CivilTime::new(2027, 1, 17, 7, 59).unwrap();
        assert_eq!(w.catch_day_open(t), 0);
        w.refresh_day(t);
        assert_eq!(w.catch_day_open(earlier), 0);
        assert_eq!(w.catch_day_open(t), 20270117);
        assert_eq!(w.claim_catch_day(t, 20270117), 4);
        w.x = 15500;
        w.z = 500;
        w.facing = (0, -1);
        assert_eq!(w.toggle_rod(), 1);
        assert!(w.on_north_pier());
        assert_eq!(w.claim_catch_day(t, 20270116), 4);
        assert_eq!(w.claim_catch_day(t, 20270117), 2);
        land(&mut w, earlier);
        assert_eq!(w.catch_day_review(t).catches, 0);
        // Ordinary shore catches never count, despite being on the same island day.
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        land(&mut w, t);
        assert_eq!(w.catch_day_review(t).catches, 0);
        w.x = 15500;
        w.z = 500;
        w.facing = (0, -1);
        for i in 1..=3 {
            land(&mut w, t);
            assert_eq!(w.catch_day_review(t).catches, i);
        }
        w.toggle_rod();
        let saved = w.save_hex();
        let mut w = World::load_hex(&saved).unwrap();
        assert_eq!(w.claim_catch_day(t, 20270117), 1);
        assert_eq!(w.balance(), cash + REWARD);
        assert_eq!(w.claim_catch_day(t, 20270117), 3);
        assert_eq!(w.catch_day_review(t).pennants, 1);
        assert_eq!(World::load(&w.save()).unwrap(), w);
        let next = CivilTime::new(2027, 2, 21, 8, 0).unwrap();
        w.refresh_day(next);
        assert_eq!(w.catch_day_review(t).day, 0);
        assert_eq!(w.catch_day_review(next).catches, 0);
        assert_eq!(w.catch_day_review(next).completed, 1);
        w.toggle_rod();
        land(&mut w, next);
        assert_eq!(w.catch_day_review(next).catches, 1);
        w.toggle_rod();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert!(!w.catch_day_review(next).on_pier);
    }
    #[test]
    fn released_full_pocket_bite_does_not_count_toward_catch_day() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.build_pier(), 1);
        let early = CivilTime::new(2027, 1, 17, 7, 59).unwrap();
        let event = CivilTime::new(2027, 1, 17, 8, 0).unwrap();
        w.refresh_day(early);
        w.x = 15500;
        w.z = 500;
        w.facing = (0, -1);
        assert_eq!(w.toggle_rod(), 1);
        // Fill the pockets by actual retained catches before the event, leaving two slots.
        while w.pockets.used() < w.pockets.capacity() - 2 {
            land(&mut w, early);
        }
        assert_eq!(w.pockets.used(), w.pockets.capacity() - 2);
        land(&mut w, event);
        land(&mut w, event);
        assert_eq!(w.catch_day_review(event).catches, 2);
        assert_eq!(w.pockets.used(), w.pockets.capacity());
        let cash = w.balance();
        let lifetime = w.fish_caught();
        assert_eq!(w.fish_action_at(event), FishAction::Cast);
        while w.fishing().status() == 1 {
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action_at(event), FishAction::FullReleased);
        assert_eq!(w.fish_caught(), lifetime + 1);
        assert_eq!(w.catch_day_review(event).catches, 2);
        assert_eq!(w.claim_catch_day(event, 20270117), 2);
        assert_eq!(w.balance(), cash);
        // A released retained fish frees one real slot. The next retained catch earns the reward.
        assert_eq!(w.release_fish(crate::pockets::Item::Fish as u32), 1);
        land(&mut w, event);
        assert_eq!(w.catch_day_review(event).catches, 3);
        w.toggle_rod();
        let mut w = World::load_hex(&w.save_hex()).unwrap();
        assert_eq!(w.claim_catch_day(event, 20270117), 1);
        assert_eq!(w.balance(), cash + REWARD);
        let mut w = World::load_hex(&w.save_hex()).unwrap();
        assert_eq!(w.claim_catch_day(event, 20270117), 3);
        assert_eq!(w.balance(), cash + REWARD);
    }
    #[test]
    fn invalid_event_records_never_load() {
        let mut w = World::new(42);
        assert!(w.decode_catch_day([0; RECORD_BYTES]));
        let mut b = [0; RECORD_BYTES];
        b[5] = 2;
        assert!(!w.decode_catch_day(b));
        b[5] = 1;
        assert!(!w.decode_catch_day(b));
        // Reuse real funded pier and explicit captured count instead of inflating lifetime catches.
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.build_pier(), 1);
        let t = CivilTime::new(2027, 1, 17, 8, 0).unwrap();
        w.refresh_day(t);
        w.x = 15500;
        w.z = 500;
        w.facing = (0, -1);
        w.toggle_rod();
        for _ in 0..3 {
            land(&mut w, t);
        }
        w.toggle_rod();
        assert_eq!(w.claim_catch_day(t, 20270117), 1);
        let valid = w.encode_catch_day();
        assert!(w.decode_catch_day(valid));
        let mut bad = valid;
        bad[4] = 4;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[6] = 16;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[7..].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[6] = 0;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[4] = 2;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[6] = 2;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[..4].copy_from_slice(&20270221u32.to_le_bytes());
        assert!(!w.decode_catch_day(bad));
        let mut no_pier = w.clone();
        no_pier.north_pier = false;
        assert!(!no_pier.decode_catch_day(valid));
        let mut no_catch = w.clone();
        no_catch.fish_caught = 0;
        no_catch.moonstripe_caught = 0;
        no_catch.copperwake_caught = 0;
        assert!(!no_catch.decode_catch_day(valid));
        let mut no_rod = w.clone();
        no_rod.pockets = crate::pockets::Pockets::default();
        assert!(!no_rod.decode_catch_day(valid));
        bad = valid;
        bad[..4].copy_from_slice(&20270116u32.to_le_bytes());
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[6] = 3;
        assert!(!w.decode_catch_day(bad));
        bad = valid;
        bad[6] = 0;
        bad[7..].fill(0);
        assert!(!w.decode_catch_day(bad));
        let mut unpaid = w.clone();
        unpaid.sold_shells = 0;
        unpaid.sold_fish = 0;
        unpaid.sold_moonstripe = 0;
        unpaid.copperwake_sold = 0;
        assert_eq!(
            World::load(&unpaid.save()),
            Err(crate::save::SaveError::CatchDay)
        );
    }
}
