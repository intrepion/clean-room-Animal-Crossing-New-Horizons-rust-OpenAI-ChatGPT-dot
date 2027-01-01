//! Fixed-step native client clock. The platform supplies elapsed monotonic nanoseconds;
//! the shared simulation always receives bounded integer input and runs exactly 60 Hz.
use driftwillow_world::World;
const SECOND: u64 = 1_000_000_000;
pub const MAX_ELAPSED_NS: u64 = 100_000_000;
#[derive(Default)]
pub struct Driver {
    phase: u64,
}
impl Driver {
    pub fn reset(&mut self) {
        self.phase = 0;
    }
    /// Keep fractional tick phase without rounding 1/60 second to an integer nanosecond.
    /// A long frame can advance at most six ticks. The platform resets on pause/focus loss.
    pub fn advance(&mut self, w: &mut World, elapsed_ns: u64, dx: i32, dz: i32, run: bool) -> u32 {
        self.phase += elapsed_ns.min(MAX_ELAPSED_NS) * 60;
        let ticks = self.phase / SECOND;
        self.phase %= SECOND;
        for _ in 0..ticks {
            w.step(dx, dz, run);
        }
        ticks as u32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_sixty_hz_partition_equivalence_and_stall_cap() {
        let mut a = World::new(42);
        let mut b = a.clone();
        let mut clock = Driver::default();
        let mut total = 0;
        for i in 1..=60 {
            let elapsed = i * SECOND / 60 - (i - 1) * SECOND / 60;
            total += clock.advance(&mut a, elapsed, 100, 0, false);
        }
        assert_eq!(total, 60);
        for _ in 0..60 {
            b.step(100, 0, false);
        }
        assert_eq!(a, b);
        assert_eq!(clock.advance(&mut a, u64::MAX, 0, 0, false), 6);
        for _ in 0..6 {
            b.step(0, 0, false);
        }
        assert_eq!(a, b);
        assert_eq!(clock.advance(&mut a, SECOND / 120, 0, 100, false), 0);
        clock.reset();
        assert_eq!(clock.advance(&mut a, SECOND / 120, 0, 100, false), 0);
        assert_eq!(a, b);
        assert_eq!(clock.advance(&mut a, SECOND / 120 + 2, 0, 100, false), 1);
        b.step(0, 100, false);
        assert_eq!(a, b);
    }
}
