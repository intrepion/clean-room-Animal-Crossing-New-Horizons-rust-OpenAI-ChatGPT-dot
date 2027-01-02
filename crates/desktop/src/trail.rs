//! Raw-wgpu Tideglass Trail review. No UI-only stamps or geometry changes.
use driftwillow_world::{
    World,
    calendar::CivilTime,
    trail::{STATION_NAMES, STATIONS, TrailReview},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrailPanel {
    review: TrailReview,
    day: u32,
    station: u32,
    feedback: u32,
}
impl TrailPanel {
    pub fn new(w: &World, t: CivilTime, day: u32, station: u32, feedback: u32) -> Self {
        Self {
            review: w.trail_review(t),
            day,
            station,
            feedback,
        }
    }
    pub fn current(w: &World, t: CivilTime) -> (u32, u32) {
        let r = w.trail_review(t);
        (r.open_day, r.station)
    }
    pub fn lines(self) -> Vec<String> {
        let r = self.review;
        let mut lines = vec![
            "TIDEGLASS TRAIL - F7 OR ESC CLOSE".into(),
            "SATURDAYS 05:00-22:00".into(),
        ];
        lines.push(if r.open_day == 0 {
            "CLOSED".into()
        } else if r.visits == 15 {
            "TRAIL COMPLETE".into()
        } else {
            format!("{} / 4 SHORES", r.visits.count_ones())
        });
        for (i, (&(x, z), name)) in STATIONS.iter().zip(STATION_NAMES).enumerate() {
            lines.push(format!(
                "{} {} C{} R{} {}",
                if r.station == i as u32 + 1 { "-" } else { " " },
                name.to_ascii_uppercase(),
                x + 1,
                z + 1,
                if r.visits & (1 << i) != 0 {
                    "STAMPED"
                } else {
                    "OPEN"
                }
            ));
        }
        let seasonal = ["WINTER", "SPRING", "SUMMER", "AUTUMN"];
        lines.push(format!(
            "KEEPSAKES {}/4 - {} COMPLETE",
            r.badges.count_ones(),
            r.completed
        ));
        for (i, name) in seasonal.into_iter().enumerate() {
            lines.push(format!(
                "{name} {}",
                if r.badges & (1 << i) != 0 {
                    "COLLECTED"
                } else {
                    "LOCKED"
                }
            ));
        }
        lines.push(
            match self.feedback {
                1 => "SHORE STAMPED",
                2 => "TRAIL COMPLETE - KEEPSAKE RECORDED",
                3 => "ALREADY STAMPED",
                4 => "REVIEW CHANGED",
                _ => "WALK TO A SHORE INLAY",
            }
            .into(),
        );
        lines.push(
            if r.open_day != 0
                && r.open_day == self.day
                && r.station == self.station
                && r.station != 0
                && r.visits & (1 << (r.station - 1)) == 0
            {
                "ENTER STAMP CURRENT SHORE"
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
    fn trail_panel_shows_authoritative_review_and_keepsakes() {
        let mut w = World::new(42);
        let t = CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        assert!(
            TrailPanel::new(&w, t, 0, 0, 0)
                .lines()
                .iter()
                .any(|l| l == "CLOSED")
        );
        w.refresh_day(t);
        assert!(
            TrailPanel::new(&w, t, 20270102, 0, 0)
                .lines()
                .iter()
                .any(|l| l == "TAB REFRESH REVIEW")
        );
        let (x, z) = STATIONS[0];
        w.x = x * 1000 + 500;
        w.z = z * 1000 + 500;
        assert!(
            TrailPanel::new(&w, t, 20270102, 2, 0)
                .lines()
                .iter()
                .any(|l| l == "TAB REFRESH REVIEW")
        );
        for (i, (x, z)) in STATIONS.into_iter().enumerate() {
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 500;
            let (day, station) = TrailPanel::current(&w, t);
            let lines = TrailPanel::new(&w, t, day, station, 0).lines();
            assert!(lines.iter().any(|l| l == "ENTER STAMP CURRENT SHORE"));
            assert_eq!(w.stamp_trail(t, day, station), if i == 3 { 2 } else { 1 });
            assert!(
                TrailPanel::new(&w, t, day, station, if i == 3 { 2 } else { 1 })
                    .lines()
                    .iter()
                    .any(|l| l.contains("STAMPED"))
            );
        }
        let lines = TrailPanel::new(&w, t, 20270102, 4, 2).lines();
        assert!(lines.iter().any(|l| l == "WINTER COLLECTED"));
        for code in [3, 4] {
            assert!(!TrailPanel::new(&w, t, 0, 0, code).lines().is_empty());
        }
    }
}
