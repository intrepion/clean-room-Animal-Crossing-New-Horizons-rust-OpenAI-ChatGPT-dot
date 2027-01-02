//! Native raw-wgpu Northlight Catch Day review, using the shared live ledger.
use driftwillow_world::{World, calendar::CivilTime, catch_day::Review};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatchDayPanel {
    review: Review,
    expected: u32,
    feedback: u32,
    built: bool,
}
impl CatchDayPanel {
    pub fn new(w: &World, t: CivilTime, expected: u32, feedback: u32) -> Self {
        Self {
            review: w.catch_day_review(t),
            expected,
            feedback,
            built: w.north_pier(),
        }
    }
    pub fn lines(self) -> Vec<String> {
        let r = self.review;
        let status = if !self.built {
            "BUILD NORTHLIGHT PIER FIRST"
        } else if r.day == 0 {
            "CLOSED - THIRD SUNDAY"
        } else if r.claimed {
            "REWARD CLAIMED"
        } else if !r.on_pier {
            "WALK ONTO THE PIER"
        } else {
            "OPEN AT THE PIER"
        };
        let mut lines = vec![
            "NORTHLIGHT CATCH DAY - F11 OR ESC CLOSE".into(),
            "THIRD SUNDAY 08:00-17:00".into(),
            status.into(),
            format!("{} / 3 FISH - 120 COINS", r.catches),
        ];
        for (i, name) in ["WINTER", "SPRING", "SUMMER", "AUTUMN"].iter().enumerate() {
            lines.push(format!(
                "{name} PENNANT {}",
                if r.pennants & (1 << i) != 0 {
                    "COLLECTED"
                } else {
                    "LOCKED"
                }
            ));
        }
        lines.push(format!("{} COMPLETED CATCH DAYS", r.completed));
        lines.push(
            match self.feedback {
                1 => "REWARD AND PENNANT RECORDED",
                2 => "LAND THREE FISH FIRST",
                3 => "ALREADY CLAIMED",
                4 => "REVIEW CHANGED OR NOT ON PIER",
                _ => "KEEP YOUR FISH",
            }
            .into(),
        );
        lines.push(
            if r.day != 0 && r.day == self.expected && r.on_pier && r.catches == 3 && !r.claimed {
                "ENTER CLAIM REWARD"
            } else {
                "TAB REFRESH REVIEW"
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
    fn native_catch_day_panel_reads_actual_pier_reward() {
        let t = CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        let mut w = World::new(42);
        assert!(
            CatchDayPanel::new(&w, t, 0, 0)
                .lines()
                .iter()
                .any(|l| l == "BUILD NORTHLIGHT PIER FIRST")
        );
        w = World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
            .unwrap();
        let before = w.save_hex();
        let panel = CatchDayPanel::new(&w, t, 20270117, 0);
        assert!(panel.lines().iter().any(|l| l == "ENTER CLAIM REWARD"));
        assert_eq!(w.save_hex(), before);
        assert!(
            CatchDayPanel::new(&w, t, 20270116, 4)
                .lines()
                .iter()
                .any(|l| l == "TAB REFRESH REVIEW")
        );
        let mut away = w.clone();
        away.x = 13500;
        away.z = 14250;
        assert!(
            CatchDayPanel::new(&away, t, 20270117, 0)
                .lines()
                .iter()
                .any(|l| l == "WALK ONTO THE PIER")
        );
        let mut unfinished = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(unfinished.build_pier(), 1);
        unfinished.refresh_day(t);
        unfinished.x = 15500;
        unfinished.z = 500;
        assert!(
            CatchDayPanel::new(&unfinished, t, 20270117, 0)
                .lines()
                .iter()
                .any(|l| l == "TAB REFRESH REVIEW")
        );
        assert_eq!(w.claim_catch_day(t, 20270117), 1);
        let finished = CatchDayPanel::new(&w, t, 20270117, 1).lines();
        assert!(finished.iter().any(|l| l == "WINTER PENNANT COLLECTED"));
        assert!(finished.iter().any(|l| l == "REWARD CLAIMED"));
        assert!(
            CatchDayPanel::new(&w, CivilTime::new(2027, 1, 18, 12, 0).unwrap(), 0, 0)
                .lines()
                .iter()
                .any(|l| l == "CLOSED - THIRD SUNDAY")
        );
        w.x = 13500;
        w.z = 14250;
        for code in [2, 3, 4] {
            assert!(!CatchDayPanel::new(&w, t, 20270117, code).lines().is_empty());
        }
    }
}
