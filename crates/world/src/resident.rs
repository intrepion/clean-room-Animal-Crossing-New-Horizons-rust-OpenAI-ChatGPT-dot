//! Original island resident and deterministic local-context dialogue selector.
use super::{
    Action, World,
    calendar::{CivilTime, Phase},
    weather::Weather,
};
pub const ALDER_POSITION: (i32, i32) = (18, 14);
impl World {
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
}
