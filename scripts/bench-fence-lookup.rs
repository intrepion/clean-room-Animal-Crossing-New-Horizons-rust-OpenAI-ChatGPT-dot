use driftwillow_world::{Feature, Ground, World};
use std::{hint::black_box, time::Instant};
fn find_target(w: &mut World) -> u32 {
    for z in 1..31 {
        for x in 1..31 {
            let cell = w.cell(x, z);
            if cell.ground != Ground::Grass || cell.feature != Feature::Empty {
                continue;
            }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let c = w.cell(x - dx, z - dz);
                if c.ground == Ground::Sea
                    || matches!(
                        c.feature,
                        Feature::Tree
                            | Feature::Stone
                            | Feature::House
                            | Feature::Bench
                            | Feature::Sapling
                            | Feature::Lantern
                            | Feature::Fence
                    )
                {
                    continue;
                }
                w.x = (x - dx) * 1000 + 500;
                w.z = (z - dz) * 1000 + 500;
                w.facing = (dx, dz);
                let target = w.fence_target();
                if w.fence_preview(target, 0, 1) == 1 {
                    return target;
                }
            }
        }
    }
    panic!("No legal target")
}
fn scan(w: &World) -> u64 {
    let mut hash = 0u64;
    for z in 0..32 {
        for x in 0..32 {
            let c = black_box(w).cell(x, z);
            hash = hash
                .wrapping_mul(131)
                .wrapping_add(c.feature as u64 * 7 + c.ground as u64);
            if c.feature == Feature::Fence {
                hash ^= u64::from(w.fence_style_at(x, z));
            }
        }
    }
    hash
}
fn measure(name: &str, iterations: usize, mut task: impl FnMut() -> u64) {
    let expected = task();
    for _ in 0..32 {
        assert_eq!(black_box(task()), expected);
    }
    let mut samples = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let t = Instant::now();
        assert_eq!(black_box(task()), expected);
        samples.push(t.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!(
        "{name} p50_ns={} p99_ns={} checksum={expected}",
        samples[iterations / 2],
        samples[(iterations * 99 / 100).min(iterations - 1)]
    );
}
fn main() {
    let fixture = std::fs::read_to_string(std::env::args().nth(1).expect("fixture path")).unwrap();
    let mut w = World::load_hex(fixture.trim()).unwrap();
    assert_eq!(w.fence_stock(), 8);
    measure("kit_empty_1024_cells", 512, || scan(&w));
    for i in 0..8 {
        let target = find_target(&mut w);
        assert_eq!(w.change_fence(target, 0, 1 + (i % 2)), 1);
        if i == 3 {
            measure("four_fences_1024_cells", 512, || scan(&w));
            let review = find_target(&mut w);
            measure("four_fences_review", 256, || {
                u64::from(w.fence_preview(review, 0, 1))
            });
        }
    }
    measure("eight_fences_1024_cells", 512, || scan(&w));
    assert_eq!(w.fence_stock(), 0);
}
