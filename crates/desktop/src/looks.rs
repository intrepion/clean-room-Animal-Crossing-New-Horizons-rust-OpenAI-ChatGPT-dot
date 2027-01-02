//! Reviewed explorer appearance choices in the native desktop HUD.
use driftwillow_world::{
    World,
    appearance::{Appearance, option_name},
};
const GROUPS: [&str; 4] = ["SKIN TONE", "HAIR COLOR", "EYE COLOR", "HAIR STYLE"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LooksPanel {
    expected: u16,
    desired: u16,
    cursor: usize,
    available: bool,
}
impl LooksPanel {
    pub fn new(w: &World, expected: u16, desired: u16, cursor: usize) -> Self {
        Self {
            expected,
            desired,
            cursor: cursor.min(3),
            available: w.appearance_available(),
        }
    }
    pub fn cursor(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(4) as usize
    }
    pub fn adjusted(self, delta: i32) -> u16 {
        let mut a = Appearance::decode(self.desired).unwrap_or_default();
        let (value, count) = match self.cursor {
            0 => (&mut a.skin, 5),
            1 => (&mut a.hair, 5),
            2 => (&mut a.eyes, 3),
            _ => (&mut a.style, 4),
        };
        *value = (i32::from(*value) + delta).rem_euclid(count) as u8;
        a.encode().unwrap_or_default()
    }
    pub fn lines(self) -> Vec<String> {
        let a = Appearance::decode(self.desired).unwrap_or_default();
        let mut lines = vec!["EXPLORER APPEARANCE - F9 OR ESC CLOSE".into()];
        for (i, value) in [a.skin, a.hair, a.eyes, a.style].into_iter().enumerate() {
            lines.push(format!(
                "{} {}: {}",
                if i == self.cursor { "-" } else { " " },
                GROUPS[i],
                option_name(i as u32, value.into())
                    .unwrap_or("")
                    .to_ascii_uppercase()
            ));
        }
        lines.push(
            if self.available {
                "FREE - NO GAMEPLAY ADVANTAGE"
            } else {
                "VISIT YOUR COTTAGE FIRST"
            }
            .into(),
        );
        lines.push("UP DOWN SELECT - LEFT RIGHT CHANGE".into());
        lines.push(
            if self.available && self.expected != self.desired {
                "ENTER APPLY LOOK"
            } else {
                "TAB REVIEW CURRENT LOOK"
            }
            .into(),
        );
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_groups_wrap_and_review_is_read_only() {
        let mut w = World::new(42);
        let before = w.save_hex();
        let unavailable = LooksPanel::new(&w, 0, 0, 0);
        assert!(
            unavailable
                .lines()
                .iter()
                .any(|l| l == "VISIT YOUR COTTAGE FIRST")
        );
        assert_eq!(unavailable.cursor(-1), 3);
        assert_eq!(w.save_hex(), before);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        for (i, expected) in [4, 4 << 3, 2 << 6, 3 << 8].into_iter().enumerate() {
            let p = LooksPanel::new(&w, 0, 0, i);
            let code = p.adjusted(-1);
            assert_eq!(code, expected);
            let selected = LooksPanel::new(&w, 0, code, i);
            assert!(selected.lines().iter().any(|l| l == "ENTER APPLY LOOK"));
            assert_eq!(selected.adjusted(1), 0);
        }
        assert!(
            LooksPanel::new(&w, 0, 0, 0)
                .lines()
                .iter()
                .any(|l| l == "TAB REVIEW CURRENT LOOK")
        );
    }
}
