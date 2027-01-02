//! Read-only preview of a real original rug footprint, using the shared World.
use driftwillow_world::{World, room::RugPlacement};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RugPanel {
    pub expected: u32,
    pub candidate: u32,
    pub status: u32,
    pub pose: Option<RugPlacement>,
    width: i32,
    depth: i32,
    cells: [u8; 64],
}
impl RugPanel {
    pub fn can_open(w: &World) -> bool {
        w.room().is_some() && w.woven_rug() != 0
    }
    pub fn new(w: &World, expected: u32, candidate: u32) -> Self {
        let (width, depth) = w.room_size();
        let mut cells = [0; 64];
        for z in 0..depth {
            for x in 0..width {
                cells[(z * 8 + x) as usize] = u8::from(w.cottage_furniture(x, z) != 0);
            }
        }
        Self {
            expected,
            candidate,
            status: w.rug_pose_preview(expected, candidate),
            pose: w.preview_rug_placement(candidate),
            width,
            depth,
            cells,
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["ARRANGE WOVEN RUG  -  Y OR ESC CLOSE".into()];
        let detail = match self.pose {
            Some(p) => {
                let (w, d) = p.footprint();
                format!(
                    "COLUMN {} ROW {}  {}X{} {}",
                    p.x + 1,
                    p.z + 1,
                    w,
                    d,
                    if p.turned { "ROTATED" } else { "STRAIGHT" }
                )
            }
            None => "RUG STOWED".into(),
        };
        lines.push(detail);
        let mut row = String::new();
        for z in 0..self.depth {
            row.clear();
            for x in 0..self.width {
                let covered = self.pose.is_some_and(|p| {
                    let (w, d) = p.footprint();
                    (p.x..p.x + w).contains(&(x as u32)) && (p.z..p.z + d).contains(&(z as u32))
                });
                row.push(if z == self.depth - 1 {
                    'D'
                } else if covered {
                    'R'
                } else if self.cells[(z * 8 + x) as usize] != 0 {
                    'F'
                } else {
                    '.'
                });
                row.push(' ');
            }
            lines.push(row.clone());
        }
        lines.push(
            match self.status {
                1 => "READY - ENTER APPLY",
                2 => "DOES NOT FIT",
                3 => "ARRANGEMENT CHANGED",
                _ => "UNAVAILABLE",
            }
            .into(),
        );
        lines.push("ARROWS MOVE  TAB ROTATE  SPACE STOW".into());
        lines.push("PAGE UP CENTER  D DOOR  F FURNITURE".into());
        lines
    }
}
