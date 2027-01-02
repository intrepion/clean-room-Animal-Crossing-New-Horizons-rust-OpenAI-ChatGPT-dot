//! Original daily island care menu; review day is frozen until refresh.
use driftwillow_world::{World, daily_care::CareBoard};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarePanel {
    pub board: Option<CareBoard>,
    pub expected_day: u32,
}
impl CarePanel {
    pub fn new(w: &World, expected_day: u32) -> Self {
        Self {
            board: w.care_board(),
            expected_day,
        }
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec!["DAILY ISLAND CARE - F2 OR ESC CLOSE".into()];
        let Some(board) = self.board else {
            lines.push("NEXT BOARD ARRIVES AT 5 AM".into());
            return lines;
        };
        lines.push(format!("ISLAND DAY {}", board.day));
        lines.push(format!("COLLECT SHELLS    {} / 2", board.shells));
        lines.push(format!("GREET ALDER      {} / 1", u32::from(board.greeted)));
        let name = match board.kind {
            1 => "GATHER BRANCH",
            2 => "CATCH FISH",
            3 => "GATHER STONE",
            4 => "GATHER WOOD",
            5 => "CATCH INSECT",
            _ => "ISLAND TASK",
        };
        lines.push(format!("{name:17} {} / 1", board.activity));
        lines.push(format!("{} DAILY REWARDS EARNED", board.claims));
        lines.push(if board.day != self.expected_day {
            "DAY CHANGED - TAB REVIEW".into()
        } else if board.claimed {
            "REWARD CLAIMED".into()
        } else if board.complete() {
            "ENTER CLAIM 40 COINS".into()
        } else {
            "FINISH ALL THREE GOALS".into()
        });
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_daily_goal_labels_and_stale_review_render() {
        assert!(
            CarePanel::new(&World::new(42), 0)
                .lines()
                .iter()
                .any(|l| l.contains("5 AM"))
        );
        for (kind, label) in [
            (1, "GATHER BRANCH"),
            (2, "CATCH FISH"),
            (3, "GATHER STONE"),
            (4, "GATHER WOOD"),
            (5, "CATCH INSECT"),
            (6, "ISLAND TASK"),
        ] {
            let board = CareBoard {
                day: 20270101,
                kind,
                shells: 2,
                greeted: true,
                activity: 1,
                claimed: false,
                claims: 0,
            };
            let panel = CarePanel {
                board: Some(board),
                expected_day: 20270101,
            };
            assert!(panel.lines().iter().any(|l| l.contains(label)));
            assert!(panel.lines().iter().any(|l| l.contains("ENTER CLAIM")));
            assert!(
                CarePanel {
                    expected_day: 20270102,
                    ..panel
                }
                .lines()
                .iter()
                .any(|l| l.contains("DAY CHANGED"))
            );
        }
    }
}
