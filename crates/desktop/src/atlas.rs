//! Read-only island atlas; tile classification comes from the authoritative world.
use crate::{Color, Mesh, hud::glyph};
use driftwillow_world::{Feature, Ground, SIZE, TILE, World};

type Coord = (i32, i32);
const SIDE: usize = SIZE as usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Tile {
    Sea,
    Sand,
    Grass,
    Earth,
    StonePath,
    Boardwalk,
    Tree,
    Rock,
    Shell,
    Cottage,
    Twig,
    Alder,
    Mira,
    Garden,
    Sapling,
    Bench,
    Lantern,
    Fence,
    Pier,
}
impl Tile {
    fn of(w: &World, x: i32, z: i32) -> Self {
        match w.cell(x, z).feature {
            Feature::Tree => Self::Tree,
            Feature::Stone => Self::Rock,
            Feature::Shell => Self::Shell,
            Feature::House => Self::Cottage,
            Feature::Twig => Self::Twig,
            Feature::Resident => {
                if w.resident_at(x, z) == 2 {
                    Self::Mira
                } else {
                    Self::Alder
                }
            }
            Feature::Garden => Self::Garden,
            Feature::Sapling => Self::Sapling,
            Feature::Bench => Self::Bench,
            Feature::Lantern => Self::Lantern,
            Feature::Fence => Self::Fence,
            Feature::Empty => match w.path_style(x, z) {
                1 => Self::Earth,
                2 => Self::StonePath,
                3 => Self::Boardwalk,
                _ => match w.cell(x, z).ground {
                    Ground::Sea => Self::Sea,
                    Ground::Sand => Self::Sand,
                    Ground::Grass => Self::Grass,
                    Ground::Pier => Self::Pier,
                },
            },
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Sea => "SEA",
            Self::Sand => "BEACH",
            Self::Grass => "GRASS",
            Self::Earth => "EARTH PATH",
            Self::StonePath => "STONE PATH",
            Self::Boardwalk => "BOARDWALK",
            Self::Tree => "TREE",
            Self::Rock => "ROCK",
            Self::Shell => "SHELL",
            Self::Cottage => "COTTAGE",
            Self::Twig => "TWIG",
            Self::Alder => "ALDER FINCH",
            Self::Mira => "MIRA SEDGE",
            Self::Garden => "GARDEN",
            Self::Sapling => "SAPLING",
            Self::Bench => "BENCH",
            Self::Lantern => "LANTERN",
            Self::Fence => "CEDAR FENCE",
            Self::Pier => "NORTHLIGHT PIER",
        }
    }
    fn color(self) -> Color {
        match self {
            Self::Sea => [0.25, 0.53, 0.65],
            Self::Sand => [0.87, 0.77, 0.54],
            Self::Grass => [0.48, 0.66, 0.40],
            Self::Earth => [0.74, 0.57, 0.37],
            Self::StonePath => [0.64, 0.68, 0.64],
            Self::Boardwalk => [0.6, 0.38, 0.23],
            Self::Tree => [0.20, 0.40, 0.23],
            Self::Rock => [0.52, 0.53, 0.53],
            Self::Shell => [0.95, 0.75, 0.68],
            Self::Cottage => [0.84, 0.32, 0.22],
            Self::Twig => [0.51, 0.28, 0.14],
            Self::Alder => [0.36, 0.28, 0.68],
            Self::Mira => [0.20, 0.30, 0.76],
            Self::Garden => [0.86, 0.36, 0.63],
            Self::Sapling => [0.31, 0.52, 0.18],
            Self::Bench => [0.65, 0.40, 0.23],
            Self::Lantern => [0.94, 0.82, 0.22],
            Self::Fence => [0.64, 0.42, 0.26],
            Self::Pier => [0.66, 0.45, 0.29],
        }
    }
}
fn clamp((x, z): Coord) -> Coord {
    (x.clamp(0, SIZE - 1), z.clamp(0, SIZE - 1))
}
fn index((x, z): Coord) -> usize {
    (z * SIZE + x) as usize
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Atlas {
    tiles: [Tile; SIDE * SIDE],
    player: Coord,
    selected: Coord,
}
impl Atlas {
    pub fn player(w: &World) -> Coord {
        clamp((w.x.div_euclid(TILE), w.z.div_euclid(TILE)))
    }
    pub fn moved((x, z): Coord, (dx, dz): Coord) -> Coord {
        clamp((x + dx, z + dz))
    }
    pub fn new(w: &World, selected: Coord) -> Self {
        Self {
            tiles: std::array::from_fn(|i| Tile::of(w, (i % SIDE) as i32, (i / SIDE) as i32)),
            player: Self::player(w),
            selected: clamp(selected),
        }
    }
    pub fn lines(self) -> [String; 3] {
        let (x, z) = self.selected;
        [
            "ISLAND ATLAS  N UP".into(),
            format!(
                "{} {} / {}  YOU {} / {}",
                self.tiles[index(self.selected)].name(),
                x + 1,
                z + 1,
                self.player.0 + 1,
                self.player.1 + 1
            ),
            "ARROWS INSPECT  M / ESC CLOSE".into(),
        ]
    }
    pub fn mesh(self, width: u32, height: u32) -> Mesh {
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let lines = self.lines();
        let cols = lines.iter().map(String::len).max().unwrap_or(0) as f32;
        // Center a square map with three text rows. Even a tiny window stays clipped safely.
        let scale = (w / (cols * 6. + 8.)).min(h / (160. + 36.)).min(4.);
        let size = 160. * scale;
        let left = (w - size) / 2.;
        let top = (h - (size + 36. * scale)) / 2.;
        let tile = size / SIZE as f32;
        let mut mesh = Mesh::default();
        let mut rect = |x: f32, y: f32, rw: f32, rh: f32, color: Color| {
            let l = 2. * x / w - 1.;
            let r = 2. * (x + rw) / w - 1.;
            let t = 1. - 2. * y / h;
            let b = 1. - 2. * (y + rh) / h;
            mesh.quad([[l, t, 0.], [r, t, 0.], [r, b, 0.], [l, b, 0.]], color);
        };
        rect(0., 0., w, h, [0.075, 0.13, 0.11]);
        // Consolidate adjacent equal tiles into one opaque quad per run.
        for z in 0..SIDE {
            let mut start = 0;
            while start < SIDE {
                let kind = self.tiles[z * SIDE + start];
                let mut end = start + 1;
                while end < SIDE {
                    if self.tiles[z * SIDE + end] != kind {
                        break;
                    }
                    end += 1;
                }
                rect(
                    left + start as f32 * tile,
                    top + z as f32 * tile,
                    (end - start) as f32 * tile,
                    tile,
                    kind.color(),
                );
                start = end;
            }
        }
        let marker = |p: Coord| (left + p.0 as f32 * tile, top + p.1 as f32 * tile);
        let (x, z) = marker(self.player);
        rect(
            x + tile * 0.25,
            z + tile * 0.25,
            tile * 0.5,
            tile * 0.5,
            [1., 1., 1.],
        );
        let (x, z) = marker(self.selected);
        for (dx, dz, w, h) in [
            (0., 0., 1., 0.14),
            (0., 0.86, 1., 0.14),
            (0., 0., 0.14, 1.),
            (0.86, 0., 0.14, 1.),
        ] {
            rect(
                x + dx * tile,
                z + dz * tile,
                w * tile,
                h * tile,
                [0.06, 0.08, 0.04],
            );
        }
        for (line, text) in lines.iter().enumerate() {
            let start = (w - text.len() as f32 * 6. * scale) / 2.;
            for (column, ch) in text.bytes().enumerate() {
                for (row, bits) in glyph(ch).into_iter().enumerate() {
                    for bit in 0..5 {
                        if bits & (1 << (4 - bit)) != 0 {
                            rect(
                                start + (column as f32 * 6. + bit as f32) * scale,
                                top + size + (3. + line as f32 * 10. + row as f32) * scale,
                                scale,
                                scale,
                                [0.92, 0.95, 0.82],
                            );
                        }
                    }
                }
            }
        }
        mesh
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn northlight_pier_has_distinct_original_atlas_tile() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(Tile::of(&w, 15, 0), Tile::Sea);
        assert_eq!(w.build_pier(), 1);
        for x in [15, 16] {
            let tile = Tile::of(&w, x, 0);
            assert_eq!(tile, Tile::Pier);
            assert_eq!(tile.name(), "NORTHLIGHT PIER");
            assert_eq!(tile.color(), [0.66, 0.45, 0.29]);
        }
        assert!(Atlas::new(&w, (15, 0)).lines()[1].contains("NORTHLIGHT PIER"));
    }
    #[test]
    fn fence_atlas_has_original_label_and_color() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.buy_fence_kit(), 1);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let target = w.fence_target();
        assert_eq!(w.change_fence(target, 0, 1), 1);
        let tile = Tile::of(&w, 16, 15);
        assert_eq!(tile, Tile::Fence);
        assert_eq!(tile.name(), "CEDAR FENCE");
        assert_eq!(tile.color(), [0.64, 0.42, 0.26]);
    }

    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn atlas_uses_actual_island_and_never_changes_save() {
        let mut w = World::new(42);
        let before = w.clone();
        let a = Atlas::new(&w, Atlas::player(&w));
        assert_eq!(w, before);
        assert_eq!(a.player, a.selected);
        for z in 0..SIZE {
            for x in 0..SIZE {
                assert_eq!(a.tiles[index((x, z))], Tile::of(&w, x, z));
            }
        }
        assert_eq!(Atlas::moved((0, 0), (-1, -1)), (0, 0));
        assert_eq!(Atlas::moved((31, 31), (1, 1)), (31, 31));
        assert_eq!(Atlas::moved((10, 4), (1, -1)), (11, 3));
        assert_eq!(Atlas::new(&w, (-5, 50)).selected, (0, 31));
        assert!(a.lines()[1].contains("YOU"));
        w.step(100, 0, true);
        let b = Atlas::new(&w, (0, 31));
        assert_ne!(a, b);
        for (width, height) in [(0, 0), (256, 192), (1280, 720), (320, 720)] {
            let mesh = a.mesh(width, height);
            assert_eq!(mesh.bytes, a.mesh(width, height).bytes);
            let mut hud = crate::hud::Hud::new(
                &w,
                driftwillow_world::calendar::CivilTime::default_epoch(),
                crate::View::Island,
                false,
                false,
            );
            hud.atlas = Some(a);
            assert_eq!(mesh.bytes, hud.mesh(width, height).bytes);
            assert_ne!(mesh.bytes, b.mesh(width, height).bytes);
            for vertex in mesh.bytes.as_chunks::<{ crate::STRIDE }>().0 {
                for c in vertex[..12].as_chunks::<4>().0 {
                    assert!((-1.00001..=1.00001).contains(&f32::from_ne_bytes(*c)));
                }
            }
        }
        let names = [
            Tile::Sea,
            Tile::Sand,
            Tile::Grass,
            Tile::Earth,
            Tile::StonePath,
            Tile::Boardwalk,
            Tile::Tree,
            Tile::Rock,
            Tile::Shell,
            Tile::Cottage,
            Tile::Twig,
            Tile::Alder,
            Tile::Mira,
            Tile::Garden,
            Tile::Sapling,
            Tile::Bench,
            Tile::Lantern,
        ];
        assert_eq!(
            names
                .map(Tile::name)
                .into_iter()
                .collect::<BTreeSet<_>>()
                .len(),
            17
        );
        assert_eq!(
            names
                .map(|t| t.color().map(f32::to_bits))
                .into_iter()
                .collect::<BTreeSet<_>>()
                .len(),
            17
        );
    }
    #[test]
    fn real_saved_landscape_and_neighbor_markers() {
        let paths = [
            include_str!("../../../web/tests/fixtures/dw33-earth.hex"),
            include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex"),
            include_str!("../../../web/tests/fixtures/dw29-sapling.hex"),
            include_str!("../../../web/tests/fixtures/dw30-potted.hex"),
            include_str!("../../../web/tests/fixtures/dw34-boardwalk.hex"),
            include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex"),
            include_str!("../../../web/tests/fixtures/dw42-mira-greeting.hex"),
            include_str!("../../../web/tests/fixtures/dw50-lantern.hex"),
        ];
        for s in paths {
            let mut w = World::load_hex(s.trim()).unwrap();
            let _ = Atlas::new(&w, (0, 0));
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, -1);
            w.toggle_path_mode();
            for style in 1..=3 {
                w.select_path_material(style);
                w.path_action();
                let a = Atlas::new(&w, (16, 15));
                assert_eq!(a.tiles[index((16, 15))], Tile::of(&w, 16, 15));
            }
        }
    }
}
