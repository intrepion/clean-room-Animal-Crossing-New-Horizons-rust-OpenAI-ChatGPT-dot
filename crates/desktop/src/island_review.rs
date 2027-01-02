//! Shared score snapshot formatted for the native raw-wgpu HUD.
use driftwillow_world::island_review::{IslandReview, NAMES, SUGGESTIONS};
pub fn lines(review: IslandReview) -> Vec<String> {
    let mut lines = vec![
        "ISLAND FLOURISHING - F10 OR ESC CLOSE".into(),
        format!(
            "{} / 5 STARS - {} / 100 POINTS",
            review.rating, review.total
        ),
    ];
    for (i, score) in review.measures.into_iter().enumerate() {
        lines.push(format!(
            "{} - {} / 20",
            NAMES[i].to_ascii_uppercase(),
            score
        ));
        lines.push(if score == 20 {
            "FLOURISHING!".into()
        } else {
            SUGGESTIONS[i].to_ascii_uppercase()
        });
    }
    lines.push("TAB REFRESH - NO COINS OR SAVE CHANGES".into());
    lines
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_panel_is_bounded_and_actionable() {
        let panel = lines(IslandReview::from_measures([20, 0, 8, 0, 0]));
        assert_eq!(panel.len(), 13);
        assert_eq!(panel[1], "2 / 5 STARS - 28 / 100 POINTS");
        assert_eq!(panel[3], "FLOURISHING!");
        assert!(panel[5].contains("BENCH"));
        assert!(panel[7].contains("ALDER"));
        assert!(panel.iter().all(|l| l.is_ascii()));
        assert!(panel.iter().all(|l| l.len() < 80));
    }
}
