//! Frozen fence review: compute reachability only when selection changes,
//! never when an unchanged menu is redrawn.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FencePanel {
    pub target: u32,
    pub expected: u32,
    pub desired: u32,
    pub result: u32,
    pub stock: u32,
}
impl FencePanel {
    pub fn new(w: &World, target: u32, expected: u32, desired: u32, result: u32) -> Self {
        Self {
            target,
            expected,
            desired,
            result,
            stock: w.fence_stock(),
        }
    }
    pub fn current(w: &World) -> (u32, u32) {
        let target = w.fence_target();
        if target == 0 {
            return (0, 0);
        }
        let tile = (target - 1) as i32;
        (target, w.fence_style_at(tile % 32, tile / 32))
    }
    pub fn moved(self, delta: i32) -> u32 {
        (self.desired as i32 + delta).rem_euclid(3) as u32
    }
    pub fn lines(self) -> Vec<String> {
        let tile = self.target.saturating_sub(1);
        let mut lines = vec![
            "CEDAR FENCE - F3 OR ESC CLOSE".into(),
            format!(
                "COLUMN {} ROW {}  STOCK {}/8",
                tile % 32 + 1,
                tile / 32 + 1,
                self.stock
            ),
        ];
        for (id, name) in ["LIFT FENCE", "EAST-WEST", "NORTH-SOUTH"]
            .into_iter()
            .enumerate()
        {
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
        lines.push(
            match self.result {
                1 => "ENTER APPLY",
                2 => "ENTER LIFT",
                3 => "TILE BLOCKED",
                4 => "NO STOCK",
                5 => "TARGET CHANGED",
                6 => "WOULD DISCONNECT LAND",
                7 => "INVALID FINISH",
                _ => "UP/DOWN SELECT",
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
    fn all_preview_codes_display_and_current_absent() {
        let w = World::new(42);
        assert_eq!(FencePanel::current(&w), (0, 0));
        for result in 0..8 {
            let panel = FencePanel::new(&w, 1, 0, 2, result);
            assert_eq!(panel.moved(1), 0);
            assert_eq!(panel.lines().len(), 6);
        }
    }
}
