//! Original island resident and deterministic local-context dialogue selector.
use super::{
    Action, World,
    calendar::{CivilTime, Phase},
    weather::Weather,
};
pub const ALDER_POSITION: (i32, i32) = (18, 14);
impl World {
    pub fn alder_friendship(&self) -> u16 {
        self.alder_friendship
    }
    /// First greeting per local gameplay day earns one point; time rollback cannot duplicate it.
    pub fn greet_alder(&mut self) -> u32 {
        if self.interact() != Action::Resident || self.daily_key == 0 {
            return 0;
        }
        if self.alder_chat_day == self.daily_key {
            return 2;
        }
        self.alder_chat_day = self.daily_key;
        if self.alder_friendship == 100 {
            return 3;
        }
        self.alder_friendship += 1;
        1
    }
    /// One consensual shell gift after greeting, per gameplay day.
    /// 1=accepted, 2=already donated, 3=none, 4=not greeting/nearby, 5=max friendship.
    fn gift_gate(&self) -> u32 {
        if self.interact() != Action::Resident
            || self.daily_key == 0
            || self.alder_chat_day != self.daily_key
        {
            return 4;
        }
        if self.alder_gift_day == self.daily_key {
            return 2;
        }
        if self.alder_friendship == 100 {
            return 5;
        }
        0
    }
    pub fn gift_alder_shell(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_shells) + u64::from(self.gifted_shells)
            >= u64::from(self.shells_gathered)
            || !self.pockets.remove_shell()
        {
            return 3;
        }
        self.gifted_shells += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 2).min(100);
        1
    }
    /// A sunpear and a shell compete for the same one-gift-per-day slot.
    pub fn gift_alder_fruit(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_fruit) + u64::from(self.gifted_fruit) + u64::from(self.fruit_planted)
            >= u64::from(self.fruit_gathered)
            || !self.pockets.remove_fruit()
        {
            return 3;
        }
        self.gifted_fruit += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 3).min(100);
        1
    }
    /// Gift a home-grown dawnbell without crediting the sale ledger.
    pub fn gift_alder_flower(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_flowers)
            + u64::from(self.gifted_flowers)
            + u64::from(self.flowers_planted)
            >= u64::from(self.flowers_gathered)
            || self.pockets.flowers() == 0
        {
            return 3;
        }
        self.pockets.remove_flower();
        self.gifted_flowers += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 4).min(100);
        1
    }
    /// 0 is unavailable (not facing the resident); 1–6 select original dialogue.
    pub fn resident_line(&self, time: CivilTime) -> u32 {
        if self.interact() != Action::Resident {
            return 0;
        }
        match self.weather(time) {
            Weather::Rain => 1,
            Weather::Snow => 2,
            _ => match time.phase() {
                Phase::Dawn => 3,
                Phase::Day => 4,
                Phase::Dusk => 5,
                Phase::Night => 6,
            },
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_is_adjacent_and_context_appropriate() {
        let mut w = World::new(42);
        let time = CivilTime::default_epoch();
        assert_eq!(w.resident_line(time), 0);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.interact(), Action::Resident);
        let mut seen = [false; 7];
        for m in [1, 7] {
            for d in 1..=28 {
                for h in (0..24).step_by(3) {
                    let t = CivilTime::new(2027, m, d, h, 0).unwrap();
                    let line = w.resident_line(t);
                    seen[line as usize] = true;
                    if w.weather(t) == Weather::Snow {
                        assert_eq!(line, 2);
                    }
                }
            }
        }
        assert!(seen[1..].iter().all(|x| *x));
    }
    #[test]
    fn friendship_once_per_gameplay_day_and_save() {
        let mut w = World::new(42);
        assert_eq!(w.greet_alder(), 0);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.greet_alder(), 0);
        let t = |d, h| CivilTime::new(2027, 1, d, h, 0).unwrap();
        w.refresh_day(t(1, 5));
        assert_eq!(w.greet_alder(), 1);
        assert_eq!(w.greet_alder(), 2);
        w.refresh_day(t(2, 4));
        assert_eq!(w.greet_alder(), 2);
        w.refresh_day(t(2, 5));
        assert_eq!(w.greet_alder(), 1);
        assert_eq!(w.alder_friendship(), 2);
        w.refresh_day(t(1, 5));
        assert_eq!(w.greet_alder(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.alder_friendship = 100;
        w.refresh_day(t(3, 5));
        assert_eq!(w.greet_alder(), 3);
        assert_eq!(w.alder_friendship(), 100);
    }
    #[test]
    fn explicit_daily_gift_consumes_shell_preserves_coins() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_shell(), 4);
        let t = |d| CivilTime::new(2027, 1, d, 5, 0).unwrap();
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.gift_alder_shell(), 4);
        w.refresh_day(t(1));
        assert_eq!(w.gift_alder_shell(), 4);
        w.greet_alder();
        assert_eq!(w.gift_alder_shell(), 3);
        let (x, z) = (0..crate::SIZE)
            .flat_map(|x| (0..crate::SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == crate::Feature::Shell)
            .unwrap();
        w.x = x * 1000 + 500;
        w.z = z * 1000 + 500;
        w.pickup();
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.gift_alder_shell(), 1);
        assert_eq!(w.alder_friendship(), 3);
        assert_eq!(w.pockets.count(), 0);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_shell(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(t(2));
        w.greet_alder();
        w.alder_friendship = 100;
        assert_eq!(w.gift_alder_shell(), 5);
        w.alder_friendship = 4;
        w.shells_gathered += 1;
        assert_eq!(w.gift_alder_shell(), 3);
    }

    #[test]
    fn flower_gift_requires_a_real_harvest_and_shares_daily_limit() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_flower(), 4);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.greet_alder();
        assert_eq!(w.gift_alder_flower(), 3);
        w.flowers_gathered = 1;
        assert_eq!(w.gift_alder_flower(), 3);
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.gift_alder_flower(), 1);
        assert_eq!(w.alder_friendship(), 5);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.x = 13500;
        w.z = 14250;
        assert_eq!(w.sell_flower(), crate::economy::Sale::Empty);
    }

    #[test]
    fn fruit_gift_competes_with_shell_and_keeps_coins() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_fruit(), 4);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.greet_alder();
        assert_eq!(w.gift_alder_fruit(), 3);
        w.fruit_gathered = 1;
        assert_eq!(w.gift_alder_fruit(), 3);
        w.pockets.insert(crate::pockets::Item::Sunpear, 1);
        assert_eq!(w.gift_alder_fruit(), 1);
        assert_eq!(w.alder_friendship(), 4);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_shell(), 2);
        assert_eq!(w.gift_alder_fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
}
