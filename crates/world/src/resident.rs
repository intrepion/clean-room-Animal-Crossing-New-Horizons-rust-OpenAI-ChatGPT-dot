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
}
