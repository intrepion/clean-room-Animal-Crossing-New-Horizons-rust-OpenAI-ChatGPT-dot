//! Read-only two-tile plan. Every selectable anchor uses the shared simulation.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeatPanel {
    pub expected: u32,
    pub candidate: u32,
    pub status: u32,
    width: i32,
    depth: i32,
    tiles: [u8; 64],
}
impl SeatPanel {
    pub fn can_open(w: &World) -> bool {
        w.room().is_some_and(|r| !r.resting) && w.window_seat() != 0
    }
    pub fn new(w: &World, expected: u32, candidate: u32) -> Self {
        let (width, depth) = w.room_size();
        let offset = if candidate >= 66 { 64 } else { 0 };
        let mut tiles = [0; 64];
        for z in 0..depth {
            for x in 0..width {
                let i = (z * 8 + x) as usize;
                tiles[i] = if z == depth - 1 {
                    b'D'
                } else if w.window_seat_preview(expected, 2 + i as u32 + offset) == 1 {
                    b'.'
                } else {
                    b'X'
                };
            }
        }
        Self {
            expected,
            candidate,
            status: w.window_seat_preview(expected, candidate),
            width,
            depth,
            tiles,
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["ARRANGE WINDOW SEAT - Z OR ESC CLOSE".into()];
        let n = self.candidate.saturating_sub(2);
        let turned = self.candidate >= 66;
        let (px, pz) = ((n % 8) as i32, ((n / 8) % 8) as i32);
        lines.push(if self.candidate == 1 {
            "SEAT STOWED".into()
        } else {
            format!(
                "COLUMN {} ROW {} {}",
                px + 1,
                pz + 1,
                if turned { "VERTICAL" } else { "HORIZONTAL" }
            )
        });
        for z in 0..self.depth {
            let mut row = String::new();
            for x in 0..self.width {
                let i = (z * 8 + x) as usize;
                let selected = self.candidate >= 2
                    && ((x == px && z == pz)
                        || (x == px + i32::from(!turned) && z == pz + i32::from(turned)));
                row.push(if selected { 'S' } else { self.tiles[i] as char });
                row.push(' ');
            }
            lines.push(row);
        }
        lines.push(
            match self.status {
                1 => "READY - ENTER APPLY",
                2 => "POSITION BLOCKED",
                3 => "ARRANGEMENT CHANGED",
                _ => "UNAVAILABLE",
            }
            .into(),
        );
        lines.push("ARROWS SELECT  TAB ROTATE  SPACE STOW".into());
        lines.push("PAGE UP CENTER  D DOOR  X BLOCKED  S SEAT".into());
        lines
    }
}
