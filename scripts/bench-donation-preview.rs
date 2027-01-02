use driftwillow_world::World;
use std::{hint::black_box, time::Instant};

const SPECIMENS: [u32; 6] = [4, 5, 10, 12, 13, 20];
#[cfg(not(optimized))]
fn review(w: &World, kind: u32) -> u32 {
    let mut copy = w.clone();
    match kind {
        4 | 5 | 20 => copy.donate_fish(kind),
        10 => copy.donate_fossil(),
        12 => copy.donate_insect(),
        13 => copy.donate_moth(),
        _ => unreachable!(),
    }
}
#[cfg(optimized)]
fn review(w: &World, kind: u32) -> u32 {
    w.donation_preview(kind)
}
fn main() {
    for (name, path) in [
        ("copperwake_counter", "web/tests/fixtures/copperwake-counter.hex"),
        ("fossil_counter", "web/tests/fixtures/dw21-fossil-counter.hex"),
        ("outdoor_copperwake", "web/tests/fixtures/copperwake-shore.hex"),
    ] {
        let document=std::fs::read_to_string(path).unwrap();
        let world=World::load_hex(document.trim()).unwrap();
        let baseline=world.save_hex();
        let mut samples=[0u64; 1024];
        let mut checksum=0u64;
        for i in 0..1056 {
            let start=Instant::now();
            let mut result=0u64;
            for _ in 0..128 {
                for kind in SPECIMENS {
                    result+=u64::from(black_box(review(black_box(&world),black_box(kind))));
                }
            }
            let elapsed=start.elapsed().as_nanos() as u64/128;
            if i>=32 {
                samples[i-32]=elapsed;
                checksum+=result;
            }
        }
        samples.sort_unstable();
        println!("{name} p50_ns={} p99_ns={} checksum={checksum}",samples[512],samples[1013]);
        assert_eq!(world.save_hex(),baseline);
    }
}
