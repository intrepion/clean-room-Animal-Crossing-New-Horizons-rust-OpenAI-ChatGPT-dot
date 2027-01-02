//! Read-only actor state and render anchor. A resting avatar can be drawn on
//! furniture without moving the authoritative, collision-safe saved position.
use super::{Mesh, actor_net_appearance};
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvatarPose {
    pub outfit: u8,
    pub appearance: driftwillow_world::appearance::Appearance,
    pub tool: u32,
    pub aiming: bool,
    pub seated: bool,
}
impl AvatarPose {
    pub fn of(w: &World) -> Self {
        Self {
            outfit: w.wardrobe(),
            appearance: w.appearance(),
            tool: w.active_tool(),
            aiming: w.net_aiming(),
            seated: w.bench_resting() || w.room().is_some_and(|r| r.resting),
        }
    }
    pub fn mesh(self) -> Mesh {
        if self.seated {
            return super::actor_body(self.outfit, true, self.appearance);
        }
        if self.tool == 4 {
            return actor_net_appearance(self.outfit, true, self.aiming, self.appearance);
        }
        let mut mesh = super::actor_body(self.outfit, false, self.appearance);
        match self.tool {
            1 => {
                mesh.block(0.44, 0.18, 0.04, [0.055, 1.52, 0.055], [0.58, 0.37, 0.24]);
                mesh.block(0.44, 0.53, 0.13, [0.15, 0.18, 0.13], [0.41, 0.54, 0.52]);
                mesh.block(0.44, 1.69, 0.1, [0.02, 0.06, 0.26], [0.74, 0.72, 0.51]);
            }
            2 => {
                mesh.block(0.43, 0.37, 0.16, [0.30, 0.27, 0.26], [0.43, 0.65, 0.67]);
                mesh.block(0.43, 0.68, 0.16, [0.23, 0.05, 0.12], [0.36, 0.49, 0.49]);
                mesh.block(0.43, 0.53, 0.38, [0.08, 0.08, 0.35], [0.42, 0.61, 0.61]);
                mesh.block(0.43, 0.54, 0.58, [0.14, 0.1, 0.08], [0.69, 0.76, 0.69]);
            }
            3 => {
                mesh.block(0.45, 0.18, 0.02, [0.075, 1.19, 0.075], [0.54, 0.35, 0.23]);
                mesh.block(0.45, 0.03, 0.02, [0.30, 0.37, 0.11], [0.60, 0.68, 0.65]);
            }
            5 => {
                mesh.block(0.45, 0.22, 0.05, [0.09, 0.98, 0.09], [0.50, 0.31, 0.21]);
                mesh.block(0.54, 1.10, 0.05, [0.36, 0.27, 0.18], [0.57, 0.62, 0.60]);
            }
            _ => {}
        }
        mesh
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub position: [f32; 3],
    pub facing: (i32, i32),
}
pub fn anchor(w: &World) -> Anchor {
    if let Some(r) = w.room() {
        if r.resting {
            let x = (r.x + r.facing.0 * 750).div_euclid(1000);
            let z = (r.z + r.facing.1 * 750).div_euclid(1000);
            return Anchor {
                position: [
                    x as f32 + 0.5,
                    if w.cottage_furniture(x, z) == 5 {
                        0.52
                    } else {
                        0.61
                    },
                    z as f32 + 0.5,
                ],
                facing: (-r.facing.0, -r.facing.1),
            };
        }
        return Anchor {
            position: [r.x as f32 / 1000., 0., r.z as f32 / 1000.],
            facing: r.facing,
        };
    }
    if w.bench_resting() {
        let loc = i32::from(w.bench_location()) - 2;
        let face = w.bench_front();
        return Anchor {
            position: [
                (loc % 32) as f32 + 0.5 + 0.06 * face.0 as f32,
                0.42,
                (loc / 32) as f32 + 0.5 + 0.06 * face.1 as f32,
            ],
            facing: face,
        };
    }
    Anchor {
        position: [w.x as f32 / 1000., 0., w.z as f32 / 1000.],
        facing: w.facing,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_appearance_changes_actor_only_across_tools_and_seated_pose() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        let base = AvatarPose::of(&w);
        let terrain = super::super::terrain(&w);
        for style in 0..4 {
            let previous = w.appearance_code();
            let appearance = driftwillow_world::appearance::Appearance {
                skin: 4,
                hair: 2,
                eyes: 1,
                style,
            };
            assert_eq!(
                w.change_appearance(u32::from(previous), u32::from(appearance.encode().unwrap())),
                1
            );
            let pose = AvatarPose::of(&w);
            assert_ne!(pose, base);
            assert_ne!(pose.mesh().bytes, base.mesh().bytes);
            for tool in 1..=5 {
                assert_ne!(
                    AvatarPose { tool, ..pose }.mesh().bytes,
                    AvatarPose { tool, ..base }.mesh().bytes
                );
            }
            assert_ne!(
                AvatarPose {
                    seated: true,
                    ..pose
                }
                .mesh()
                .bytes,
                AvatarPose {
                    seated: true,
                    ..base
                }
                .mesh()
                .bytes
            );
            assert_eq!(super::super::terrain(&w).bytes, terrain.bytes);
            assert_eq!(AvatarPose::of(&World::load(&w.save()).unwrap()), pose);
        }
    }
    #[test]
    fn tools_and_seat_are_data_driven() {
        let w = World::new(42);
        let pose = AvatarPose::of(&w);
        assert_eq!(anchor(&w).position[1], 0.);
        let hands = pose.mesh();
        for tool in 1..=5 {
            assert_ne!(AvatarPose { tool, ..pose }.mesh().bytes, hands.bytes);
        }
        let seated = AvatarPose {
            seated: true,
            ..pose
        }
        .mesh();
        assert_ne!(seated.bytes, hands.bytes);
        let mut bench = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex").trim(),
        )
        .unwrap();
        let before = anchor(&bench);
        for _ in 0..30 {
            if bench.bench_resting() {
                break;
            }
            bench.step(0, -100, false);
        }
        assert!(bench.bench_resting());
        assert!(AvatarPose::of(&bench).seated);
        assert_eq!(anchor(&bench).position[1], 0.42);
        assert_ne!(anchor(&bench), before);
        assert_eq!(anchor(&bench).facing, bench.bench_front());
        let mut room =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw36-cottage.hex").trim())
                .unwrap();
        let a = anchor(&room);
        assert_eq!(a.position[1], 0.);
        for _ in 0..22 {
            room.step(-100, 0, false);
        }
        for _ in 0..34 {
            room.step(0, -100, false);
        }
        assert_eq!(room.use_furniture(), 1);
        assert_eq!(anchor(&room).position[1], 0.61);
        assert!(AvatarPose::of(&room).seated);
        assert_eq!(room.use_furniture(), 2);
        assert!(!AvatarPose::of(&room).seated);
        assert_eq!(anchor(&room).position[1], 0.);
    }
}
