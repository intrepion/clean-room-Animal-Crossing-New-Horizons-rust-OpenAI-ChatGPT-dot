//! Reproducible frame-time report helpers. Measurements are wall-clock durations,
//! not hardware GPU timestamps or presentation latency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub median_us: u64,
    p95_us: u64,
    p99_us: u64,
    max_us: u64,
    pub samples: usize,
}
impl Stats {
    pub fn from_microseconds(mut samples: Vec<u64>) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        samples.sort_unstable();
        let q = |percent: usize| samples[(samples.len() * percent).div_ceil(100) - 1];
        Some(Self {
            median_us: q(50),
            p95_us: q(95),
            p99_us: q(99),
            max_us: q(100),
            samples: samples.len(),
        })
    }
    pub fn line(self, label: &str) -> String {
        format!(
            "{label}: n={} median_us={} p95_us={} p99_us={} max_us={}",
            self.samples, self.median_us, self.p95_us, self.p99_us, self.max_us
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_nearest_rank_percentiles_and_empty() {
        assert_eq!(Stats::from_microseconds(vec![]), None);
        let one = Stats::from_microseconds(vec![5]).unwrap();
        assert_eq!(
            (one.median_us, one.p95_us, one.p99_us, one.max_us),
            (5, 5, 5, 5)
        );
        let many = Stats::from_microseconds((1..=100).rev().collect()).unwrap();
        assert_eq!(
            (
                many.median_us,
                many.p95_us,
                many.p99_us,
                many.max_us,
                many.samples
            ),
            (50, 95, 99, 100, 100)
        );
        assert!(many.line("gpu command completion").contains("p99_us=99"));
    }
}
