//! Original island flourishing review. A read-only, current-state guide with
//! five equally weighted measures. Earned coins and cosmetic identity never count.
use super::{World, garden::Plot};

pub const NAMES: [&str; 5] = [
    "Growing spaces",
    "Welcoming paths",
    "Neighbors",
    "Nature exhibits",
    "Island care",
];
pub const SUGGESTIONS: [&str; 5] = [
    "Grow blooming dawnbells and mature sunpear trees.",
    "Place a bench, a lantern, paths, and cedar fences.",
    "Get to know Alder and invite and befriend Mira.",
    "Donate each of the six distinct specimens to the cottage collection.",
    "Complete daily care, trails, fishing events, and Mira's errands.",
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandReview {
    pub measures: [u32; 5],
    pub total: u32,
    pub rating: u32,
}
impl IslandReview {
    pub fn from_measures(measures: [u32; 5]) -> Self {
        let measures = measures.map(|n| n.min(20));
        let total = measures.iter().sum();
        Self {
            measures,
            total,
            rating: (total / 20 + 1).min(5),
        }
    }
    /// Version, rating, total, then the five measures. No persistent state.
    pub fn words(self) -> [u32; 8] {
        [
            1,
            self.rating,
            self.total,
            self.measures[0],
            self.measures[1],
            self.measures[2],
            self.measures[3],
            self.measures[4],
        ]
    }
}
pub fn measure_name(index: u32) -> Option<&'static str> {
    NAMES.get(index as usize).copied()
}
pub fn suggestion(index: u32) -> Option<&'static str> {
    SUGGESTIONS.get(index as usize).copied()
}
impl World {
    /// Computed only on review, never per frame. Bounded by the island arrays.
    pub fn island_review(&self) -> IslandReview {
        let blooms = self.garden.iter().filter(|&&p| p == Plot::Bloom).count()
            + self
                .custom_garden
                .iter()
                .filter(|&&p| p == Plot::Bloom as u8)
                .count();
        let mature = self.orchard.iter().filter(|&&stage| stage >= 4).count();
        let growing = 2 * (blooms + mature) as u32;
        let paths = self
            .paths
            .iter()
            .filter(|&&style| style != 0)
            .count()
            .min(6) as u32;
        let fences = self.fences.iter().filter(|&&code| code != 0).count().min(4) as u32;
        let welcoming = 5 * u32::from(self.bench_location() != 0)
            + 5 * u32::from(self.lantern_location() != 0)
            + paths
            + fences;
        let neighbors =
            u32::from(self.alder_friendship().min(10)) + u32::from(self.mira_friendship().min(10));
        let exhibits = self.collection_mask().count_ones();
        let nature = 3 * exhibits + 2 * u32::from(exhibits == 6);
        let care = self.care_rewards().saturating_mul(2).min(10)
            + 2 * self.trail_badges().count_ones()
            + self.mira_errands().min(2)
            + 2 * self.catch_day_pennants().count_ones();
        IslandReview::from_measures([growing, welcoming, neighbors, nature, care])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rating_thresholds_and_catalog_are_bounded() {
        for total in 0u32..=100 {
            let measures = std::array::from_fn(|i| total.saturating_sub(i as u32 * 20).min(20));
            let review = IslandReview::from_measures(measures);
            assert_eq!(review.total, total);
            assert_eq!(review.rating, (total / 20 + 1).min(5));
            assert_eq!(review.words()[3..], measures);
        }
        assert_eq!(
            IslandReview::from_measures([u32::MAX; 5]).words(),
            [1, 5, 100, 20, 20, 20, 20, 20]
        );
        for i in 0..5 {
            assert!(!measure_name(i).unwrap().is_empty());
            assert!(!suggestion(i).unwrap().is_empty());
        }
        assert_eq!(measure_name(5), None);
        assert_eq!(suggestion(u32::MAX), None);
    }
    #[test]
    fn measures_use_actual_island_state_not_money_or_appearance() {
        let mut w = World::new(42);
        let before = w.save();
        assert_eq!(w.island_review().words(), [1, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(w.save(), before);
        w.garden[0] = Plot::Bloom;
        w.custom_garden[1] = Plot::Bloom as u8;
        w.orchard[2] = 4;
        w.bench_location = 15;
        w.lantern_location = 20;
        w.paths[..8].fill(1);
        w.fences[..6].fill(1);
        w.alder_friendship = 15;
        w.mira_friendship = 5;
        w.fossil_donated = true;
        w.insect_donated = true;
        w.moth_donated = true;
        w.fish_donations = 3;
        w.copperwake_donated = true;
        assert_eq!(w.island_review().measures, [6, 20, 15, 20, 0]);
        w.bench_location = 0;
        w.garden[0] = Plot::Empty;
        w.paths.fill(0);
        assert_eq!(w.island_review().measures, [4, 9, 15, 20, 0]);
        w.sold_shells = 100;
        w.appearance = 804;
        assert_eq!(w.island_review().measures, [4, 9, 15, 20, 0]);
    }
    #[test]
    fn seasonal_fishing_event_opens_an_additional_path_to_flourishing() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let before = w.island_review();
        let time = crate::calendar::CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        assert_eq!(w.claim_catch_day(time, 20270117), 1);
        let after = w.island_review();
        assert_eq!(after.measures[..4], before.measures[..4]);
        assert_eq!(after.measures[4], before.measures[4] + 2);
        assert_eq!(after.total, before.total + 2);
        let saved = w.save();
        assert_eq!(World::load(&saved).unwrap().island_review(), after);
        assert_eq!(w.claim_catch_day(time, 20270117), 3);
        assert_eq!(w.island_review(), after);
        // Additional paths are alternatives, not a way to exceed the twenty-point measure.
        w.care.claims = 10;
        for (month, day) in [(1, 23), (3, 6), (6, 5), (9, 4)] {
            let date = crate::calendar::CivilTime::new(2027, month, day, 12, 0).unwrap();
            w.refresh_day(date);
            for (i, (x, z)) in crate::trail::STATIONS.into_iter().enumerate() {
                w.x = x * crate::TILE + 500;
                w.z = z * crate::TILE + 500;
                assert_eq!(
                    w.stamp_trail(date, date.date_key(), i as u32 + 1),
                    if i == 3 { 2 } else { 1 }
                );
            }
        }
        assert_eq!(w.island_review().measures[4], 20);
    }
    #[test]
    fn real_portable_island_review_is_read_only_and_reload_exact() {
        let fixture = include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex").trim();
        let bytes: Vec<u8> = fixture
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
            .collect();
        let mut w = World::load(&bytes).unwrap();
        let before = w.save();
        let review = w.island_review();
        assert_eq!(w.save(), before);
        assert_eq!(World::load(&before).unwrap().island_review(), review);
        assert_eq!(w.donate_fossil(), 1);
        let after = w.island_review();
        assert_eq!(after.measures[3], review.measures[3] + 3);
        assert_eq!(after.total, review.total + 3);
        assert_eq!(World::load(&w.save()).unwrap().island_review(), after);
    }
}
