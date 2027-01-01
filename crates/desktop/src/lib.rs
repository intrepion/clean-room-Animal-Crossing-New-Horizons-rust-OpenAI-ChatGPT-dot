//! Original native scene projection and CPU-side static mesh; no platform dependency.
use driftwillow_world::{Feature, Ground, World};
pub mod clock;
pub mod savefile;
pub const STRIDE: usize = 24;
pub type Color = [f32; 3];
#[derive(Default)]
pub struct Mesh {
    pub bytes: Vec<u8>,
}
impl Mesh {
    pub fn count(&self) -> u32 {
        (self.bytes.len() / STRIDE) as u32
    }
    fn vertex(&mut self, p: [f32; 3], c: Color) {
        for f in p.into_iter().chain(c) {
            self.bytes.extend_from_slice(&f.to_ne_bytes());
        }
    }
    fn quad(&mut self, p: [[f32; 3]; 4], c: Color) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(p[i], c);
        }
    }
    fn block(&mut self, x: f32, y: f32, z: f32, size: [f32; 3], c: Color) {
        let [w, h, d] = size;
        let [a, b, e, f] = [
            [x - w / 2., y, z - d / 2.],
            [x + w / 2., y, z - d / 2.],
            [x + w / 2., y, z + d / 2.],
            [x - w / 2., y, z + d / 2.],
        ];
        let [g, i, j, k] = [a, b, e, f].map(|[x, y, z]| [x, y + h, z]);
        for (points, shade) in [
            ([g, i, j, k], 1.),
            ([a, b, i, g], 0.78),
            ([b, e, j, i], 0.87),
            ([e, f, k, j], 0.93),
            ([f, a, g, k], 0.7),
            ([a, f, e, b], 0.65),
        ] {
            self.quad(points, c.map(|v| v * shade));
        }
    }
    pub fn feature(&mut self, x: f32, z: f32, feature: Feature) {
        match feature {
            Feature::Empty => {}
            Feature::Tree => {
                self.block(x, 0., z, [0.27, 0.92, 0.27], [0.46, 0.31, 0.21]);
                self.block(x, 0.8, z, [1.15, 0.91, 1.06], [0.34, 0.57, 0.31]);
                self.block(x, 1.68, z, [0.8, 0.35, 0.8], [0.48, 0.67, 0.39]);
            }
            Feature::Stone => self.block(x, 0., z, [0.73, 0.45, 0.65], [0.57, 0.66, 0.63]),
            Feature::Shell => self.block(x, 0., z, [0.28, 0.14, 0.24], [0.92, 0.74, 0.59]),
            Feature::House => {
                self.block(x, 0., z, [1.2, 1.1, 1.14], [0.93, 0.84, 0.62]);
                self.block(x, 1.1, z, [1.42, 0.28, 1.38], [0.76, 0.40, 0.28]);
                self.block(x, 1.38, z, [0.9, 0.22, 1.0], [0.78, 0.44, 0.31]);
                self.block(x, 0., z + 0.58, [0.32, 0.68, 0.05], [0.38, 0.59, 0.50]);
            }
            Feature::Twig => self.block(x, 0., z, [0.6, 0.09, 0.12], [0.57, 0.38, 0.24]),
            Feature::Resident => {
                self.block(x, 0., z, [0.46, 0.55, 0.4], [0.35, 0.56, 0.53]);
                self.block(x, 0.52, z, [0.63, 0.55, 0.55], [0.89, 0.8, 0.61]);
            }
            Feature::Garden => {
                self.block(x, 0., z, [0.8, 0.06, 0.8], [0.55, 0.37, 0.26]);
                self.block(x, 0.06, z, [0.12, 0.42, 0.12], [0.43, 0.66, 0.33]);
            }
            Feature::Sapling => {
                self.block(x, 0., z, [0.1, 0.52, 0.1], [0.48, 0.32, 0.21]);
                self.block(x, 0.47, z, [0.44, 0.35, 0.44], [0.42, 0.61, 0.3]);
            }
            Feature::Bench => {
                self.block(x - 0.26, 0., z, [0.08, 0.34, 0.36], [0.46, 0.32, 0.24]);
                self.block(x + 0.26, 0., z, [0.08, 0.34, 0.36], [0.46, 0.32, 0.24]);
                self.block(x, 0.32, z, [0.86, 0.12, 0.43], [0.73, 0.54, 0.37]);
            }
            Feature::Lantern => {
                self.block(x, 0., z, [0.45, 0.12, 0.45], [0.52, 0.59, 0.56]);
                self.block(x, 0.12, z, [0.15, 0.9, 0.15], [0.55, 0.39, 0.28]);
                self.block(x, 1.02, z, [0.3, 0.32, 0.3], [0.88, 0.72, 0.42]);
                self.block(x, 1.34, z, [0.4, 0.1, 0.4], [0.34, 0.44, 0.39]);
            }
        }
    }
}
pub fn terrain(world: &World) -> Mesh {
    terrain_season(world, driftwillow_world::calendar::Season::Summer)
}
pub fn terrain_season(world: &World, season: driftwillow_world::calendar::Season) -> Mesh {
    let mut mesh = Mesh::default();
    for z in -4..36 {
        for x in -4..36 {
            let cell = world.cell(x, z);
            let (y, color) = match cell.ground {
                Ground::Sea => (-0.1, [0.42, 0.69, 0.73]),
                Ground::Sand => (0., [0.88, 0.77, 0.53]),
                Ground::Grass => (
                    0.,
                    [
                        [0.82, 0.87, 0.83],
                        [0.60, 0.78, 0.51],
                        [0.48, 0.67, 0.39],
                        [0.69, 0.68, 0.44],
                    ][season as usize],
                ),
            };
            let (x, z) = (x as f32, z as f32);
            mesh.quad(
                [
                    [x, y, z],
                    [x + 1., y, z],
                    [x + 1., y, z + 1.],
                    [x, y, z + 1.],
                ],
                color,
            );
            mesh.feature(x + 0.5, z + 0.5, cell.feature);
        }
    }
    mesh
}
pub fn actor() -> Mesh {
    let mut mesh = Mesh::default();
    for x in [-0.11, 0.11] {
        mesh.block(x, 0., 0., [0.16, 0.22, 0.22], [0.33, 0.30, 0.34]);
    }
    mesh.block(0., 0.2, 0., [0.43, 0.53, 0.33], [0.87, 0.61, 0.35]);
    mesh.block(0., 0.73, 0., [0.54, 0.49, 0.53], [0.9, 0.72, 0.59]);
    mesh.block(0., 1.18, -0.035, [0.58, 0.16, 0.57], [0.4, 0.28, 0.25]);
    mesh
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Island,
    Vista,
    Overhead,
}
impl View {
    pub fn next(self) -> Self {
        match self {
            Self::Island => Self::Vista,
            Self::Vista => Self::Overhead,
            Self::Overhead => Self::Island,
        }
    }
    pub fn uniform(self, width: u32, height: u32, camera: [f32; 2], actor: [f32; 3]) -> [u8; 48] {
        self.lit_uniform(width, height, camera, actor, 1.)
    }
    pub fn lit_uniform(
        self,
        width: u32,
        height: u32,
        camera: [f32; 2],
        actor: [f32; 3],
        ambient: f32,
    ) -> [u8; 48] {
        let (pitch, distance, zoom): (f32, f32, f32) = match self {
            Self::Island => (52., 22., 1.),
            Self::Vista => (31., 27., 0.90),
            Self::Overhead => (78., 24., 0.95),
        };
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let unit = (w / 19.).max(h / 16.) * zoom;
        let angle = pitch.to_radians();
        let values = [
            camera[0],
            camera[1],
            2. * unit * distance / w,
            2. * unit * distance / h,
            angle.sin(),
            angle.cos(),
            distance,
            ambient,
            actor[0],
            actor[1],
            actor[2],
            0.,
        ];
        let mut bytes = [0; 48];
        for (dst, value) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(values) {
            *dst = value.to_ne_bytes();
        }
        bytes
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Motion {
    pub north: bool,
    pub west: bool,
    pub south: bool,
    pub east: bool,
    pub running: bool,
}
impl Motion {
    pub fn vector(&self) -> (i32, i32, bool) {
        (
            (i32::from(self.east) - i32::from(self.west)) * 100,
            (i32::from(self.south) - i32::from(self.north)) * 100,
            self.running,
        )
    }
    pub fn active(&self) -> bool {
        let (x, z, _) = self.vector();
        x != 0 || z != 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn static_mesh_is_deterministic_and_bounded() {
        let w = World::new(42);
        let a = terrain(&w);
        let b = terrain(&w);
        assert_eq!(a.bytes, b.bytes);
        assert!(a.count() > 9600);
        assert!(a.bytes.len() < 2_000_000);
        assert_eq!(actor().count(), 180);
        for season in [
            driftwillow_world::calendar::Season::Winter,
            driftwillow_world::calendar::Season::Spring,
            driftwillow_world::calendar::Season::Autumn,
        ] {
            assert_ne!(a.bytes, terrain_season(&w, season).bytes);
        }
        assert_ne!(
            View::Island.uniform(640, 480, [16., 16.], [0., 0., 0.]),
            View::Island.lit_uniform(640, 480, [16., 16.], [0., 0., 0.], 0.6)
        );
        let mut mesh = Mesh::default();
        for f in [
            Feature::Empty,
            Feature::Tree,
            Feature::Stone,
            Feature::Shell,
            Feature::House,
            Feature::Twig,
            Feature::Resident,
            Feature::Garden,
            Feature::Sapling,
            Feature::Bench,
            Feature::Lantern,
        ] {
            mesh.feature(0., 0., f);
        }
        assert!(mesh.count() > 600);
    }
    #[test]
    fn projection_presets_and_motion_follow_shared_coordinates() {
        let mut view = View::Island;
        for expected in [View::Vista, View::Overhead, View::Island] {
            let before = view.uniform(1000, 700, [16., 16.], [0., 0., 0.]);
            view = view.next();
            assert_eq!(view, expected);
            assert_ne!(before, view.uniform(1000, 700, [16., 16.], [0., 0., 0.]));
        }
        assert_ne!(view.uniform(0, 0, [0., 0.], [0., 0., 0.]), [0; 48]);
        let mut input = Motion::default();
        assert!(!input.active());
        input.east = true;
        assert!(input.active());
        input.east = false;
        input.north = true;
        assert!(input.active());
        input.east = true;
        input.running = true;
        assert_eq!(input.vector(), (100, -100, true));
        let mut w = World::new(42);
        let (x, z, run) = input.vector();
        w.step(x, z, run);
        assert!(w.x > 16000);
        assert!(w.z < 16500);
    }
}
