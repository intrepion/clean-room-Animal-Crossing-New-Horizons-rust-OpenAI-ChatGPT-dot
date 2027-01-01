//! Bounded, immutable mesh observation. The owner can retain GPU buffers while moving.
use driftwillow_scene::{Mesh, STRIDE, avatar::AvatarPose, room::cottage, terrain_season};
use driftwillow_world::{World, calendar::CivilTime};
pub const MAX_TERRAIN_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_ACTOR_BYTES: usize = 128 * 1024;
pub struct Geometry {
    pub token: u64,
    terrain: Mesh,
    actor: Mesh,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeometryInfo {
    pub token: u64,
    pub terrain_bytes: usize,
    pub actor_bytes: usize,
}
impl Geometry {
    pub fn prepare(world: &World, time: CivilTime, token: u64) -> Option<Self> {
        let terrain = if world.room().is_some() {
            cottage(world)
        } else {
            terrain_season(world, time.season())
        };
        let actor = AvatarPose::of(world).mesh();
        Self::bounded(terrain, actor, token)
    }
    fn bounded(terrain: Mesh, actor: Mesh, token: u64) -> Option<Self> {
        if terrain.bytes.len() > MAX_TERRAIN_BYTES || actor.bytes.len() > MAX_ACTOR_BYTES {
            return None;
        }
        Some(Self {
            token,
            terrain,
            actor,
        })
    }
    pub fn info(&self) -> GeometryInfo {
        GeometryInfo {
            token: self.token,
            terrain_bytes: self.terrain.bytes.len(),
            actor_bytes: self.actor.bytes.len(),
        }
    }
    pub fn bytes(&self, kind: u32) -> Option<&[u8]> {
        match kind {
            1 => Some(&self.terrain.bytes),
            2 => Some(&self.actor.bytes),
            _ => None,
        }
    }
}
pub const VERTEX_STRIDE: usize = STRIDE;
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::calendar::CivilTime;
    #[test]
    fn bounded_world_and_cottage_are_exact_shared_meshes() {
        let mut w = World::new(42);
        let time = CivilTime::default_epoch();
        let initial = Geometry::prepare(&w, time, 1).unwrap();
        assert_eq!(
            initial.bytes(1).unwrap(),
            terrain_season(&w, time.season()).bytes
        );
        assert_eq!(initial.bytes(2).unwrap(), AvatarPose::of(&w).mesh().bytes);
        assert_eq!(initial.info().terrain_bytes % VERTEX_STRIDE, 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        let indoor = Geometry::prepare(&w, time, 2).unwrap();
        assert_eq!(indoor.bytes(1).unwrap(), cottage(&w).bytes);
        assert_ne!(initial.bytes(1), indoor.bytes(1));
        assert_eq!(indoor.bytes(0), None);
        assert!(
            Geometry::bounded(
                Mesh {
                    bytes: vec![0; MAX_TERRAIN_BYTES + 1]
                },
                Mesh::default(),
                3
            )
            .is_none()
        );
        assert!(
            Geometry::bounded(
                Mesh::default(),
                Mesh {
                    bytes: vec![0; MAX_ACTOR_BYTES + 1]
                },
                3
            )
            .is_none()
        );
    }
}
