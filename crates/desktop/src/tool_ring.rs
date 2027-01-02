//! Original raw-wgpu pocket tool palette; no duplicate gameplay rules.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolPanel {
    pub cursor: u32,
    pub expected: u32,
    pub mask: u32,
    pub feedback: u32,
}
impl ToolPanel {
    pub fn new(w: &World, expected: u32, cursor: u32, feedback: u32) -> Self {
        Self {
            cursor: cursor.min(5),
            expected,
            mask: w.tool_choice_mask(),
            feedback,
        }
    }
    pub fn moved(self, offset: i32) -> u32 {
        (self.cursor as i32 + offset).rem_euclid(6) as u32
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["TOOL RING  TAB OR ESC CLOSE".into()];
        for (id, name) in [
            "HANDS",
            "TWIG ROD",
            "WATERING CAN",
            "TWIG SHOVEL",
            "TWIG NET",
            "STONE AXE",
        ]
        .iter()
        .enumerate()
        {
            let id = id as u32;
            let current = if self.expected == id {
                "ACTIVE"
            } else if self.mask & (1 << id) != 0 {
                "READY"
            } else {
                "LOCKED"
            };
            lines.push(format!(
                "{} {name:16} {current}",
                if self.cursor == id { ">" } else { " " }
            ));
        }
        lines.push(
            match self.feedback {
                3 => "CRAFT THAT TOOL FIRST",
                4 => "SELECTION CHANGED  REVIEW AGAIN",
                0 => "ARROWS CHOOSE  ENTER EQUIP",
                _ => "CHOOSE TOOLS OUTSIDE",
            }
            .into(),
        );
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        View,
        hud::Hud,
        menu::{Menu, MenuCommand},
    };
    use driftwillow_world::calendar::CivilTime;
    #[test]
    fn palette_review_displays_locks_and_equips_with_stale_guard() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mature-transplant-tree.hex").trim(),
        )
        .unwrap();
        let t = CivilTime::new(2027, 1, 7, 12, 0).unwrap();
        let p = ToolPanel::new(&w, 0, 0, 0);
        assert_eq!(p.moved(-1), 5);
        assert_eq!(p.moved(1), 1);
        assert!(
            p.lines()
                .iter()
                .any(|l| l.contains("HANDS") && l.contains("ACTIVE"))
        );
        assert!(
            p.lines()
                .iter()
                .any(|l| l.contains("STONE AXE") && l.contains("LOCKED"))
        );
        assert!(
            p.lines()
                .iter()
                .any(|l| l.contains("TWIG SHOVEL") && l.contains("READY"))
        );
        let mut m = Menu::Tools(0, 0, 0);
        m.apply(&mut w, t, MenuCommand::Left);
        assert!(matches!(m, Menu::Tools(0, 5, 0)));
        m.apply(&mut w, t, MenuCommand::Right);
        assert!(matches!(m, Menu::Tools(0, 0, 0)));
        m.apply(&mut w, t, MenuCommand::Mark);
        assert!(matches!(m, Menu::Tools(0, 0, 0)));
        for _ in 0..3 {
            m.apply(&mut w, t, MenuCommand::Down);
        }
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(m, Menu::None);
        assert_eq!(w.active_tool(), 3);
        let mut m = Menu::Tools(0, 2, 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(m, Menu::Tools(3, 2, 4));
        let mesh = m
            .overlay(Hud::new(&w, t, View::Island, false, false), &w, t)
            .mesh(480, 320);
        assert!(mesh.count() > 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert!(matches!(m, Menu::Tools(_, _, 3)));
        assert!(
            ToolPanel::new(&w, 3, 2, 3)
                .lines()
                .last()
                .unwrap()
                .contains("CRAFT")
        );
        assert_eq!(ToolPanel::new(&w, 3, 99, 9).cursor, 5);
        assert!(
            ToolPanel::new(&w, 3, 0, 9)
                .lines()
                .last()
                .unwrap()
                .contains("OUTSIDE")
        );
        m = Menu::Tools(3, 3, 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(m, Menu::None);
    }
}
