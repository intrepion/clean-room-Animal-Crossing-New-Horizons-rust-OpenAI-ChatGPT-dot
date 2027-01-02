//! Native read-only plan for one original solid cottage furnishing.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TablePanel {
    pub expected: u32,
    pub candidate: u32,
    pub status: u32,
    width: i32,
    depth: i32,
    tiles: [u8; 64],
}
impl TablePanel {
    pub fn can_open(w: &World) -> bool {
        w.room().is_some() && w.side_table() != 0
    }
    pub fn new(w: &World, expected: u32, candidate: u32) -> Self {
        let (width, depth) = w.room_size();
        let mut tiles = [0; 64];
        for z in 0..depth {
            for x in 0..width {
                let i = (z * 8 + x) as usize;
                tiles[i] = if z == depth - 1 {
                    b'D'
                } else if w.side_table_preview(expected, 2 + i as u32) == 1 {
                    b'.'
                } else {
                    b'X'
                };
            }
        }
        Self {
            expected,
            candidate,
            status: w.side_table_preview(expected, candidate),
            width,
            depth,
            tiles,
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["ARRANGE CEDAR SIDE TABLE  -  K OR ESC CLOSE".into()];
        lines.push(if self.candidate == 1 {
            "TABLE STOWED".into()
        } else {
            format!(
                "COLUMN {} ROW {}",
                (self.candidate.saturating_sub(2) % 8) + 1,
                (self.candidate.saturating_sub(2) / 8) + 1
            )
        });
        for z in 0..self.depth {
            let mut row = String::new();
            for x in 0..self.width {
                let i = (z * 8 + x) as usize;
                row.push(if self.candidate == 2 + i as u32 {
                    'T'
                } else {
                    self.tiles[i] as char
                });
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
        lines.push("ARROWS SELECT  SPACE STOW  PAGE UP CENTER".into());
        lines.push("D DOOR  X BLOCKED  T SELECTED".into());
        lines
    }
}

#[cfg(test)]
mod access_tests {
    use super::*;
    #[test]
    fn reviewed_floor_marks_enclosing_table_and_legacy_recovery() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/corner-seat.hex").trim())
                .unwrap();
        assert_eq!(TablePanel::new(&w, 1, 18).status, 2);
        assert_eq!(TablePanel::new(&w, 1, 1).tiles[16], b'X');
        w = World::load_hex(
            include_str!("../../../web/tests/fixtures/legacy-corner-seat.hex").trim(),
        )
        .unwrap();
        assert_eq!(crate::seat::SeatPanel::new(&w, 66, 1).status, 2);
        assert_eq!(TablePanel::new(&w, 18, 1).status, 1);
        assert_eq!(w.change_side_table(18, 1), 1);
        assert_eq!(crate::seat::SeatPanel::new(&w, 66, 1).status, 1);
    }
}
