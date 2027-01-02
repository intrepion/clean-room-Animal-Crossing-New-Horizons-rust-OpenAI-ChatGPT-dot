//! Original roof finish review, independent of OS input and rendering.
use driftwillow_world::World;
const NAMES: [&str; 4] = ["CLAY", "SEAGLASS", "JUNIPER", "DUSK PLUM"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoofPanel {
    expected: u32,
    desired: u32,
}
impl RoofPanel {
    pub fn can_open(w: &World) -> bool {
        w.cottage_expanded() && w.context_hint() == 6
    }
    pub fn new(expected: u32, desired: u32) -> Self {
        Self {
            expected: expected.min(3),
            desired: desired.min(3),
        }
    }
    pub fn moved(self, delta: i32) -> u32 {
        (self.desired as i32 + delta).rem_euclid(4) as u32
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "COTTAGE ROOF - H OR ESC CLOSE".into(),
            "FREE WITH EXPANSION".into(),
        ];
        for (id, name) in NAMES.iter().enumerate() {
            lines.push(format!(
                "{} {name:12} {}",
                if id as u32 == self.desired { ">" } else { " " },
                if id as u32 == self.expected {
                    "CURRENT"
                } else {
                    ""
                }
            ));
        }
        lines.push("UP/DOWN SELECT  ENTER APPLY".into());
        lines
    }
}
