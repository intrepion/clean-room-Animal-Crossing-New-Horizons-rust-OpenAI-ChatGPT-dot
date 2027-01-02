//! Platform-independent original terrain, avatar, cabin, and rolling projection.
use driftwillow_world::{Feature, Ground, World};
pub mod avatar;
pub mod camera;
pub mod clock;
pub mod room;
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
    /// Emit a colored quad in the shared vertex format.
    pub fn quad(&mut self, p: [[f32; 3]; 4], c: Color) {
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
    pub fn bench(&mut self, x: f32, z: f32, orientation: u8) {
        let [c, s] = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]][usize::from(orientation & 3)];
        for ([dx, y, dz], [w, h, d], color) in [
            ([-0.29, 0., 0.], [0.10, 0.34, 0.38], [0.40, 0.31, 0.26]),
            ([0.29, 0., 0.], [0.10, 0.34, 0.38], [0.40, 0.31, 0.26]),
            ([-0.29, 0.34, -0.16], [0.08, 0.34, 0.08], [0.47, 0.34, 0.27]),
            ([0.29, 0.34, -0.16], [0.08, 0.34, 0.08], [0.47, 0.34, 0.27]),
            ([0., 0.32, 0.], [0.85, 0.10, 0.44], [0.73, 0.54, 0.38]),
            ([0., 0.54, -0.17], [0.85, 0.13, 0.08], [0.83, 0.65, 0.47]),
        ] {
            self.block(
                x + dx * c - dz * s,
                y,
                z + dx * s + dz * c,
                if s == 0. { [w, h, d] } else { [d, h, w] },
                color,
            );
        }
    }
    pub fn fence(&mut self, x: f32, z: f32, style: u32) {
        for ([dx, y, dz], [w, h, d], color) in [
            ([-0.38, 0., 0.], [0.12, 0.85, 0.12], [0.59, 0.38, 0.22]),
            ([0.38, 0., 0.], [0.12, 0.85, 0.12], [0.59, 0.38, 0.22]),
            ([0., 0.28, 0.], [0.82, 0.13, 0.09], [0.77, 0.55, 0.33]),
            ([0., 0.58, 0.], [0.82, 0.13, 0.09], [0.77, 0.55, 0.33]),
        ] {
            if style == 2 {
                self.block(x - dz, y, z + dx, [d, h, w], color);
            } else {
                self.block(x + dx, y, z + dz, [w, h, d], color);
            }
        }
    }
    /// Original tideglass stone inlays, flat and non-solid.
    pub fn trail_marker(&mut self, x: f32, z: f32) {
        let teal = [75. / 255., 155. / 255., 145. / 255.];
        let brass = [217. / 255., 173. / 255., 98. / 255.];
        for (dx, dz, w, d, color) in [
            (-0.32, -0.32, 0.18, 0.18, teal),
            (0.32, -0.32, 0.18, 0.18, teal),
            (-0.32, 0.32, 0.18, 0.18, teal),
            (0.32, 0.32, 0.18, 0.18, teal),
            (0., -0.39, 0.22, 0.07, brass),
            (0., 0.39, 0.22, 0.07, brass),
            (-0.39, 0., 0.07, 0.22, brass),
            (0.39, 0., 0.07, 0.22, brass),
        ] {
            let x = x + dx;
            let z = z + dz;
            self.quad(
                [
                    [x - w / 2., 0.03, z - d / 2.],
                    [x + w / 2., 0.03, z - d / 2.],
                    [x + w / 2., 0.03, z + d / 2.],
                    [x - w / 2., 0.03, z + d / 2.],
                ],
                color,
            );
        }
    }
    /// Original facade-mounted postbox; never adds a solid gameplay tile.
    pub fn mailbox(&mut self, x: f32, z: f32) {
        for ([dx, y, dz], [w, h, d], color) in [
            ([-0.38, 0.31, 0.65], [0.27, 0.24, 0.16], [82., 126., 121.]),
            ([-0.38, 0.55, 0.65], [0.30, 0.05, 0.18], [142., 178., 161.]),
            ([-0.38, 0.46, 0.74], [0.19, 0.035, 0.025], [40., 62., 57.]),
            ([-0.38, 0.36, 0.74], [0.10, 0.04, 0.025], [231., 186., 117.]),
        ] {
            self.block(x + dx, y, z + dz, [w, h, d], color.map(|v| v / 255.));
        }
    }
    pub fn cottage(&mut self, x: f32, z: f32, finish: u32) {
        // Four original weathered roof colors. Geometry and collision remain unchanged.
        let (lower, upper) = match finish {
            1 => ([0.35, 0.52, 0.61], [0.45, 0.62, 0.69]),
            2 => ([0.39, 0.53, 0.34], [0.51, 0.65, 0.44]),
            3 => ([0.57, 0.42, 0.59], [0.67, 0.54, 0.69]),
            _ => ([0.76, 0.40, 0.28], [0.78, 0.44, 0.31]),
        };
        self.block(x, 0., z, [1.2, 1.1, 1.14], [0.93, 0.84, 0.62]);
        self.block(x, 1.1, z, [1.42, 0.28, 1.38], lower);
        self.block(x, 1.38, z, [0.9, 0.22, 1.0], upper);
        self.block(x, 0., z + 0.58, [0.32, 0.68, 0.05], [0.38, 0.59, 0.50]);
        self.mailbox(x, z);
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
            Feature::House => self.cottage(x, z, 0),
            Feature::Fence => self.fence(x, z, 1),
            Feature::Twig => self.block(x, 0., z, [0.6, 0.09, 0.12], [0.57, 0.38, 0.24]),
            Feature::Resident => {
                self.block(x, 0., z, [0.46, 0.55, 0.4], [0.35, 0.56, 0.53]);
                self.block(x, 0.52, z, [0.63, 0.55, 0.55], [0.89, 0.8, 0.61]);
            }
            Feature::Garden => {
                self.block(x, 0., z, [0.8, 0.06, 0.8], [0.55, 0.37, 0.26]);
            }
            Feature::Sapling => {
                self.block(x, 0., z, [0.1, 0.52, 0.1], [0.48, 0.32, 0.21]);
                self.block(x, 0.47, z, [0.44, 0.35, 0.44], [0.42, 0.61, 0.3]);
            }
            Feature::Bench => self.bench(x, z, 0),
            Feature::Lantern => {
                self.block(x, 0., z, [0.45, 0.12, 0.45], [0.52, 0.59, 0.56]);
                self.block(x, 0.12, z, [0.15, 0.9, 0.15], [0.55, 0.39, 0.28]);
                self.block(x, 1.02, z, [0.3, 0.32, 0.3], [0.88, 0.72, 0.42]);
                self.block(x, 1.34, z, [0.4, 0.1, 0.4], [0.34, 0.44, 0.39]);
            }
        }
    }
}
/// Visual-only facts derived from the authoritative tile, never from invented inventory.
#[derive(Default)]
struct Detail {
    path: u8,
    hole: bool,
    buried: bool,
    branch: bool,
    timber: bool,
    stone: bool,
    fruit: u32,
    insect: u32,
    garden: u32,
    cultivar: u32,
    resident: u32,
    lit: bool,
}
impl Detail {
    fn at(world: &World, x: i32, z: i32) -> Self {
        Self {
            path: world.path_style(x, z),
            hole: world.hole_at(x, z),
            buried: world.buried_at(x, z),
            branch: world.tree_drop(x, z) == 1,
            timber: world.wood_drop(x, z),
            stone: world.rock_drop(x, z),
            fruit: world.fruit_status(x, z),
            insect: world.insect_kind(x, z),
            garden: world.garden_at(x, z),
            cultivar: world.cultivar_at(x, z),
            resident: world.resident_at(x, z),
            lit: world.lantern_at(x, z) & world.lantern_lit(),
        }
    }
    fn ground(&self, base: Color) -> Color {
        match self.path {
            1 => [0.74, 0.57, 0.37],
            2 => [0.64, 0.68, 0.64],
            3 => [0.66, 0.44, 0.28],
            _ => base,
        }
    }
    fn draw(&self, m: &mut Mesh, x: f32, z: f32) {
        if self.hole {
            m.block(x, 0.01, z, [0.76, 0.03, 0.72], [0.31, 0.23, 0.17]);
        }
        if self.buried {
            m.block(x, 0.015, z, [0.42, 0.02, 0.055], [0.5, 0.35, 0.24]);
            m.block(x, 0.016, z, [0.055, 0.02, 0.42], [0.5, 0.35, 0.24]);
        }
        if self.branch {
            m.block(
                x - 0.25,
                0.03,
                z + 0.25,
                [0.47, 0.065, 0.10],
                [0.53, 0.35, 0.24],
            );
        }
        if self.timber {
            m.block(
                x + 0.3,
                0.03,
                z + 0.33,
                [0.45, 0.13, 0.15],
                [0.71, 0.53, 0.34],
            );
        }
        if self.stone {
            m.block(
                x + 0.32,
                0.03,
                z + 0.4,
                [0.22, 0.17, 0.2],
                [0.72, 0.76, 0.71],
            );
        }
        match self.fruit {
            1 => {
                for [dx, dy, dz] in [[-0.35, 1.25, 0.48], [0.31, 1.46, 0.49], [0.01, 1.15, 0.51]] {
                    m.block(x + dx, dy, z + dz, [0.16, 0.18, 0.16], [0.94, 0.66, 0.24]);
                }
            }
            3 => m.block(
                x + 0.24,
                0.03,
                z + 0.3,
                [0.2, 0.19, 0.2],
                [0.94, 0.66, 0.24],
            ),
            _ => {}
        }
        match self.insect {
            1 => m.block(x, 0.55, z + 0.15, [0.13, 0.21, 0.12], [0.2, 0.51, 0.44]),
            2 => {
                m.block(x, 0.55, z + 0.15, [0.24, 0.19, 0.06], [0.81, 0.58, 0.30]);
                m.block(x, 0.52, z + 0.19, [0.04, 0.24, 0.04], [0.41, 0.29, 0.22]);
            }
            _ => {}
        }
        if self.garden >= 2 {
            m.block(x, 0.06, z, [0.1, 0.36, 0.1], [0.32, 0.62, 0.32]);
            if self.garden == 4 {
                let color = match self.cultivar {
                    1 => [0.953, 0.875, 0.631],
                    2 => [0.745, 0.604, 0.804],
                    3 => [0.569, 0.788, 0.702],
                    _ => [0.957, 0.769, 0.678],
                };
                m.block(x, 0.42, z, [0.28, 0.18, 0.26], color);
            }
        }
        if self.resident == 2 {
            for dx in [-0.17, 0.17] {
                m.block(x + dx, 1.02, z, [0.14, 0.44, 0.15], [0.81, 0.56, 0.39]);
            }
            m.block(x, 0.17, z + 0.04, [0.49, 0.36, 0.42], [0.59, 0.45, 0.68]);
        }
        if self.lit {
            m.block(x, 1.055, z, [0.32, 0.27, 0.32], [1.0, 0.82, 0.40]);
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
                Ground::Pier => (0., [0.66, 0.45, 0.29]),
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
            let detail = Detail::at(world, x, z);
            let color = detail.ground(color);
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
            if cell.ground == Ground::Pier {
                for o in [0.24, 0.49, 0.74] {
                    mesh.quad(
                        [
                            [x, 0.02, z + o],
                            [x + 1., 0.02, z + o],
                            [x + 1., 0.02, z + o + 0.03],
                            [x, 0.02, z + o + 0.03],
                        ],
                        [0.43, 0.27, 0.17],
                    );
                }
                continue;
            }
            if cell.feature == Feature::Bench {
                mesh.bench(x + 0.5, z + 0.5, world.bench_orientation());
            } else if cell.feature == Feature::House {
                mesh.cottage(x + 0.5, z + 0.5, world.roof_finish());
            } else if cell.feature == Feature::Fence {
                mesh.fence(x + 0.5, z + 0.5, world.fence_style_at(x as i32, z as i32));
            } else {
                mesh.feature(x + 0.5, z + 0.5, cell.feature);
            }
            detail.draw(&mut mesh, x + 0.5, z + 0.5);
        }
    }
    for (x, z) in driftwillow_world::trail::STATIONS {
        mesh.trail_marker(x as f32 + 0.5, z as f32 + 0.5);
    }
    mesh
}
pub fn actor() -> Mesh {
    actor_for(0)
}
pub fn actor_for(outfit: u8) -> Mesh {
    actor_body(
        outfit,
        false,
        driftwillow_world::appearance::Appearance::default(),
    )
}
fn actor_body(
    outfit: u8,
    seated: bool,
    appearance: driftwillow_world::appearance::Appearance,
) -> Mesh {
    let [skin, hair, eyes] = appearance.palette().map(|rgb| {
        [
            ((rgb >> 16) & 255) as f32 / 255.,
            ((rgb >> 8) & 255) as f32 / 255.,
            (rgb & 255) as f32 / 255.,
        ]
    });

    let (coat, boots) = match outfit {
        2 => ([0.47, 0.61, 0.40], [0.28, 0.35, 0.33]),
        3 => ([0.72, 0.42, 0.50], [0.39, 0.31, 0.42]),
        4 => ([0.45, 0.54, 0.73], [0.27, 0.27, 0.33]),
        _ => ([0.87, 0.61, 0.35], [0.33, 0.30, 0.34]),
    };
    let mut mesh = Mesh::default();
    for x in [-0.11, 0.11] {
        if seated {
            mesh.block(x, -0.05, 0.22, [0.16, 0.18, 0.36], boots);
            mesh.block(x, -0.16, 0.36, [0.16, 0.16, 0.20], boots);
        } else {
            mesh.block(x, 0., 0., [0.16, 0.22, 0.22], boots);
        }
    }
    let y = |h: f32| h - if seated { 0.19 } else { 0. };
    mesh.block(0., y(0.2), 0., [0.43, 0.53, 0.33], coat);
    mesh.block(0., y(0.73), 0., [0.54, 0.49, 0.53], skin);
    mesh.block(0., y(1.18), -0.035, [0.58, 0.16, 0.57], hair);
    // Small, original facial landmarks on local +Z; camera uniform rotates them
    // with the authoritative facing without rebuilding vertex buffers.
    for x in [-0.115, 0.115] {
        mesh.block(x, y(0.97), 0.269, [0.065, 0.075, 0.025], eyes);
        mesh.block(
            x * 1.55,
            y(0.88),
            0.268,
            [0.075, 0.045, 0.02],
            [0.82, 0.49, 0.39],
        );
    }
    mesh.block(0., y(0.9), 0.29, [0.075, 0.055, 0.06], skin);
    mesh.block(
        0.,
        y(0.82),
        0.268,
        [0.075, 0.025, 0.025],
        [0.47, 0.27, 0.24],
    );
    mesh.block(0., y(1.17), 0.3, [0.6, 0.07, 0.18], hair);
    match appearance.style {
        1 => mesh.block(-0.13, y(1.30), 0.08, [0.32, 0.10, 0.38], hair),
        2 => {
            for x in [-0.19, 0., 0.19] {
                mesh.block(x, y(1.31), -0.04, [0.23, 0.12, 0.28], hair);
            }
        }
        3 => mesh.block(0., y(1.34), -0.20, [0.25, 0.24, 0.25], hair),
        _ => {}
    }

    mesh
}
/// Original held-net geometry with distinct carry and brace silhouettes.
pub fn actor_net(outfit: u8, equipped: bool, aiming: bool) -> Mesh {
    actor_net_appearance(
        outfit,
        equipped,
        aiming,
        driftwillow_world::appearance::Appearance::default(),
    )
}
fn actor_net_appearance(
    outfit: u8,
    equipped: bool,
    aiming: bool,
    appearance: driftwillow_world::appearance::Appearance,
) -> Mesh {
    let mut mesh = actor_body(outfit, false, appearance);
    if equipped {
        let (x, y, z) = if aiming {
            (0.46, 0.96, 0.26)
        } else {
            (0.45, 0.55, 0.)
        };
        mesh.block(x, y - 0.4, z, [0.07, 0.72, 0.07], [0.55, 0.39, 0.26]);
        for dx in [-0.21, 0.21] {
            mesh.block(x + dx, y + 0.26, z, [0.055, 0.44, 0.06], [0.34, 0.63, 0.52]);
        }
        for dy in [0.24, 0.68] {
            mesh.block(x, y + dy, z, [0.47, 0.055, 0.06], [0.34, 0.63, 0.52]);
        }
        mesh.block(
            x,
            y + 0.42,
            z - 0.055,
            [0.34, 0.24, 0.04],
            [0.65, 0.78, 0.72],
        );
    }
    mesh
}
/// Extend the existing projection with a local model orientation. The world
/// terrain uses identity; the avatar uses the authoritative eight-way facing.
pub fn oriented_uniform(base: [u8; 48], facing: (i32, i32)) -> [u8; 64] {
    let (dx, dz) = (facing.0.clamp(-1, 1) as f32, facing.1.clamp(-1, 1) as f32);
    let length = (dx * dx + dz * dz).sqrt();
    let (cos, sin) = if length == 0. {
        (1., 0.)
    } else {
        (dz / length, dx / length)
    };
    let mut bytes = [0; 64];
    bytes[..48].copy_from_slice(&base);
    bytes[48..52].copy_from_slice(&cos.to_ne_bytes());
    bytes[52..56].copy_from_slice(&sin.to_ne_bytes());
    bytes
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
    fn northlight_pier_emits_original_plank_bands_only_on_two_water_tiles() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        let before = terrain(&w);
        assert_eq!(w.build_pier(), 1);
        let after = terrain(&w);
        assert_eq!(after.count(), before.count() + 36);
        assert_ne!(after.bytes, before.bytes);
        assert_eq!(terrain(&World::load(&w.save()).unwrap()).bytes, after.bytes);
    }
    #[test]
    fn model_rotation_uses_only_two_bounded_uniform_values() {
        let base = View::Island.uniform(256, 192, [0., 0.], [0., 0., 0.]);
        for x in -1..=1 {
            for z in -1..=1 {
                let bytes = oriented_uniform(base, (x, z));
                assert_eq!(&bytes[..48], &base);
                let c = f32::from_ne_bytes(bytes[48..52].try_into().unwrap());
                let s = f32::from_ne_bytes(bytes[52..56].try_into().unwrap());
                assert!((c * c + s * s - 1.).abs() < 0.0001);
            }
        }
        assert_eq!(
            oriented_uniform(base, (0, 0)),
            oriented_uniform(base, (0, 1))
        );
        assert_ne!(
            oriented_uniform(base, (1, 0)),
            oriented_uniform(base, (-1, 0))
        );
    }
    #[test]
    fn original_held_net_differs_without_touching_terrain() {
        assert_eq!(actor_net(0, false, false).bytes, actor_for(0).bytes);
        let carried = actor_net(0, true, false);
        let braced = actor_net(0, true, true);
        assert_eq!(carried.count(), braced.count());
        assert_ne!(carried.bytes, braced.bytes);
    }
    #[test]
    fn static_mesh_is_deterministic_and_bounded() {
        let w = World::new(42);
        let a = terrain(&w);
        let b = terrain(&w);
        assert_eq!(a.bytes, b.bytes);
        assert!(a.count() > 9600);
        assert!(a.bytes.len() < 2_000_000);
        assert_eq!(actor().count(), 432);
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
            Feature::Fence,
        ] {
            mesh.feature(0., 0., f);
        }
        assert!(mesh.count() > 600);
    }
    #[test]
    fn native_fence_render_follows_shared_orientation_and_restores_exactly() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.buy_fence_kit(), 1);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let t = w.fence_target();
        let empty = terrain(&w);
        assert_eq!(w.change_fence(t, 0, 1), 1);
        let horizontal = terrain(&w);
        assert!(horizontal.count() > empty.count());
        assert_eq!(w.change_fence(t, 1, 2), 1);
        let vertical = terrain(&w);
        assert_eq!(vertical.count(), horizontal.count());
        assert_ne!(vertical.bytes, horizontal.bytes);
        assert_eq!(
            terrain(&World::load(&w.save()).unwrap()).bytes,
            vertical.bytes
        );
        assert_eq!(w.change_fence(t, 2, 0), 2);
        assert_eq!(terrain(&w).bytes, empty.bytes);
    }
    #[test]
    fn original_native_trail_inlays_have_exact_static_geometry() {
        let mut w = World::new(42);
        let t = driftwillow_world::calendar::CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        w.refresh_day(t);
        let original = terrain(&w);
        for (i, (x, z)) in driftwillow_world::trail::STATIONS.into_iter().enumerate() {
            let mut marker = Mesh::default();
            marker.trail_marker(x as f32 + 0.5, z as f32 + 0.5);
            assert_eq!(marker.count(), 48);
            assert!(
                original
                    .bytes
                    .windows(marker.bytes.len())
                    .any(|b| b == marker.bytes)
            );
            w.x = x * 1000 + 500;
            w.z = z * 1000 + 500;
            assert_eq!(
                w.stamp_trail(t, 20270102, i as u32 + 1),
                if i == 3 { 2 } else { 1 }
            );
        }
        assert_eq!(terrain(&w).bytes, original.bytes);
        assert_eq!(
            terrain(&World::load(&w.save()).unwrap()).bytes,
            original.bytes
        );
    }
    #[test]
    fn original_native_mailbox_is_static_through_exact_read_and_restore() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/mail-counter.hex").trim())
                .unwrap();
        let mut mailbox = Mesh::default();
        mailbox.mailbox(13.5, 13.5);
        assert_eq!(mailbox.count(), 144);
        let original = terrain(&w);
        assert!(
            original
                .bytes
                .windows(mailbox.bytes.len())
                .any(|x| x == mailbox.bytes)
        );
        let card = w.postcard(0).unwrap();
        assert_eq!(w.read_postcard(card.day, u32::from(card.kind)), 1);
        assert_eq!(terrain(&w).bytes, original.bytes);
        assert_eq!(
            terrain(&World::load(&w.save()).unwrap()).bytes,
            original.bytes
        );
    }
    #[test]
    fn native_cottage_repaint_changes_only_roof_vertex_colors() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.buy_cottage_expansion(), 1);
        let original = terrain(&w);
        for design in 1..=3 {
            assert_eq!(w.change_roof_finish(design - 1, design), 1);
            let painted = terrain(&w);
            assert_eq!(painted.count(), original.count());
            assert_ne!(painted.bytes, original.bytes);
            for (a, b) in painted
                .bytes
                .as_chunks::<24>()
                .0
                .iter()
                .zip(original.bytes.as_chunks::<24>().0)
            {
                assert_eq!(&a[..12], &b[..12]);
            }
            assert_eq!(
                terrain(&World::load(&w.save()).unwrap()).bytes,
                painted.bytes
            );
        }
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
    #[test]
    fn four_original_cultivars_have_distinct_geometry_colors_and_same_bounds() {
        let mut meshes = Vec::new();
        for cultivar in 0..4 {
            let mut mesh = Mesh::default();
            Detail {
                garden: 4,
                cultivar,
                ..Detail::default()
            }
            .draw(&mut mesh, 1., 2.);
            for previous in &meshes {
                let previous: &Mesh = previous;
                assert_eq!(mesh.count(), previous.count());
                assert_ne!(mesh.bytes, previous.bytes);
            }
            meshes.push(mesh);
        }
        let mut w = World::new(42);
        w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 14500;
        w.z = 16250;
        w.facing = (0, 1);
        assert_eq!(w.plant_cultivar(1), 1);
        assert_eq!(w.tend_garden(), 2);
        w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        let detail = Detail::at(&w, 14, 17);
        assert_eq!(detail.cultivar, 1);
        assert_eq!(detail.garden, 4);
        let actual = terrain(&w);
        let copy = terrain(&World::load(&w.save()).unwrap());
        assert_eq!(actual.bytes, copy.bytes);
    }
    #[test]
    fn native_details_reflect_visible_inventory_state_and_loaded_outfit() {
        let mut empty = Mesh::default();
        Detail::default().draw(&mut empty, 0., 0.);
        assert_eq!(empty.count(), 0);
        let mut all = Mesh::default();
        let mut detail = Detail {
            path: 1,
            hole: true,
            buried: true,
            branch: true,
            timber: true,
            stone: true,
            fruit: 1,
            insect: 1,
            garden: 4,
            cultivar: 0,
            resident: 2,
            lit: true,
        };
        detail.draw(&mut all, 0., 0.);
        assert!(all.count() > 500);
        let before = all.count();
        detail.fruit = 3;
        detail.insect = 2;
        detail.garden = 2;
        detail.draw(&mut all, 1., 1.);
        assert!(all.count() > before);
        for path in [1, 2, 3] {
            detail.path = path;
            assert_ne!(detail.ground([0., 0., 0.]), [0., 0., 0.]);
        }
        assert_eq!(Detail::default().ground([0.1, 0.2, 0.3]), [0.1, 0.2, 0.3]);
        let base = actor();
        for outfit in 2..=4 {
            let m = actor_for(outfit);
            assert_eq!(m.count(), base.count());
            assert_ne!(m.bytes, base.bytes);
        }
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw50-lantern.hex").trim())
                .unwrap();
        let unlit = terrain(&w);
        assert_eq!(w.toggle_lantern(), 1);
        let lit = terrain(&w);
        assert!(lit.count() > unlit.count());
        let mut bench = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex").trim(),
        )
        .unwrap();
        let first = terrain(&bench);
        for _ in 0..3 {
            assert!(bench.rotate_bench());
            assert_ne!(terrain(&bench).bytes, first.bytes);
        }
    }
}
