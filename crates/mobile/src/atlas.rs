//! One bounded, read-only north-up atlas observation, preserving the legacy tile ABI.
use driftwillow_world::{Feature, SIZE, World};
pub const TILE_COUNT: usize = (SIZE * SIZE) as usize;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtlasReview {
    pub outdoor_x: i32,
    pub outdoor_z: i32,
    pub indoors: bool,
    pub day: u32,
    pub bench_location: u32,
    pub lantern_location: u32,
    pub tiles: [u32; TILE_COUNT],
}
/// Bits 0..6 legacy ground/feature; 7..8 path; 9..11 orchard stage;
/// 12..13 resident ID; 14..15 bench facing; 16 lantern lit.
pub fn tile(w: &World, x: i32, z: i32) -> Option<u32> {
    if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
        return None;
    }
    let cell = w.cell(x, z);
    let mut word = cell.ground as u32
        | ((cell.feature as u32) << 3)
        | (u32::from(w.path_style(x, z)) << 7)
        | (u32::from(w.orchard_stage(x, z)) << 9)
        | (w.resident_at(x, z) << 12);
    if cell.feature == Feature::Bench {
        word |= u32::from(w.bench_orientation()) << 14;
    }
    if cell.feature == Feature::Lantern {
        word |= u32::from(w.lantern_lit()) << 16;
    }
    Some(word)
}
impl AtlasReview {
    pub fn of(w: &World) -> Self {
        Self {
            outdoor_x: w.x,
            outdoor_z: w.z,
            indoors: w.room().is_some(),
            day: w.daily_key(),
            bench_location: u32::from(w.bench_location()),
            lantern_location: u32::from(w.lantern_location()),
            tiles: std::array::from_fn(|i| {
                tile(w, (i % SIZE as usize) as i32, (i / SIZE as usize) as i32)
                    .expect("bounded tile")
            }),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atlas_includes_real_path_resident_orchard_and_furniture_states() {
        let cases = [
            include_str!("../../../web/tests/fixtures/dw34-boardwalk.hex"),
            include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex"),
            include_str!("../../../web/tests/fixtures/dw42-mira-greeting.hex"),
            include_str!("../../../web/tests/fixtures/dw50-lantern.hex"),
            include_str!("../../../web/tests/fixtures/dw36-cottage.hex"),
            include_str!("../../../web/tests/fixtures/dw29-sapling.hex"),
        ];
        let mut paths = false;
        let mut bench = false;
        let mut mira = false;
        let mut lantern = false;
        let mut indoor = false;
        for fixture in cases {
            let w = World::load_hex(fixture.trim()).unwrap();
            assert_eq!(tile(&w, -1, 0), None);
            assert_eq!(tile(&w, 0, 32), None);
            let before = w.clone();
            let a = AtlasReview::of(&w);
            assert_eq!((a.outdoor_x, a.outdoor_z), (w.x, w.z));
            assert_eq!(a.indoors, w.room().is_some());
            indoor |= a.indoors;
            assert_eq!(a.bench_location, u32::from(w.bench_location()));
            assert_eq!(a.lantern_location, u32::from(w.lantern_location()));
            for z in 0..SIZE {
                for x in 0..SIZE {
                    let word = a.tiles[(z * SIZE + x) as usize];
                    let c = w.cell(x, z);
                    assert_eq!(word & 127, c.ground as u32 | ((c.feature as u32) << 3));
                    assert_eq!((word >> 7) & 3, u32::from(w.path_style(x, z)));
                    assert_eq!((word >> 9) & 7, u32::from(w.orchard_stage(x, z)));
                    assert_eq!((word >> 12) & 3, w.resident_at(x, z));
                    paths |= (word >> 7) & 3 == 3;
                    mira |= (word >> 12) & 3 == 2;
                    if c.feature == Feature::Bench {
                        bench = true;
                        assert_eq!((word >> 14) & 3, u32::from(w.bench_orientation()));
                    }
                    if c.feature == Feature::Lantern {
                        lantern = true;
                        assert_eq!((word >> 16) & 1, u32::from(w.lantern_lit()));
                    }
                }
            }
            assert_eq!(w, before);
        }
        assert_eq!([paths, bench, mira, lantern, indoor], [true; 5]);
    }
}
