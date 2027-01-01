//! Bounded, immutable mesh observation. The owner can retain GPU buffers while moving.
use driftwillow_scene::{Mesh, STRIDE, avatar::AvatarPose, room::cottage, terrain_season};
use driftwillow_world::{World, calendar::CivilTime};
pub const MAX_TERRAIN_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_ACTOR_BYTES: usize = 128 * 1024;
pub struct Geometry {
    pub token: u64,
    terrain: Mesh,
    actor: Mesh,
    pose: AvatarPose,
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
        let pose = AvatarPose::of(world);
        let actor = pose.mesh();
        Self::bounded(terrain, actor, token, pose)
    }
    fn bounded(terrain: Mesh, actor: Mesh, token: u64, pose: AvatarPose) -> Option<Self> {
        if terrain.bytes.len() > MAX_TERRAIN_BYTES || actor.bytes.len() > MAX_ACTOR_BYTES {
            return None;
        }
        Some(Self {
            token,
            terrain,
            actor,
            pose,
        })
    }
    pub fn actor_changed(&self, world: &World) -> bool {
        AvatarPose::of(world) != self.pose
    }
    /// Update only changed buffers. A failed bounded update leaves the original snapshot intact.
    pub fn refresh(
        &mut self,
        world: &World,
        time: CivilTime,
        static_dirty: bool,
        token: u64,
    ) -> Option<u32> {
        self.refresh_with_limits(
            world,
            time,
            static_dirty,
            token,
            (MAX_TERRAIN_BYTES, MAX_ACTOR_BYTES),
        )
    }
    fn refresh_with_limits(
        &mut self,
        world: &World,
        time: CivilTime,
        static_dirty: bool,
        token: u64,
        limits: (usize, usize),
    ) -> Option<u32> {
        let pose = AvatarPose::of(world);
        let terrain = static_dirty.then(|| {
            if world.room().is_some() {
                cottage(world)
            } else {
                terrain_season(world, time.season())
            }
        });
        let actor = (pose != self.pose).then(|| pose.mesh());
        if terrain
            .as_ref()
            .map_or(self.terrain.bytes.len(), |m| m.bytes.len())
            > limits.0
            || actor
                .as_ref()
                .map_or(self.actor.bytes.len(), |m| m.bytes.len())
                > limits.1
        {
            return None;
        }
        let flags = u32::from(terrain.is_some()) | u32::from(actor.is_some()) << 1;
        if let Some(mesh) = terrain {
            self.terrain = mesh;
        }
        if let Some(mesh) = actor {
            self.actor = mesh;
        }
        self.pose = pose;
        self.token = token;
        Some(flags)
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
    fn selective_refresh_reuses_unchanged_meshes_and_rejects_small_limits() {
        let mut w = World::new(42);
        let t = CivilTime::default_epoch();
        let mut g = Geometry::prepare(&w, t, 1).unwrap();
        let static_ptr = g.bytes(1).unwrap().as_ptr();
        let actor_ptr = g.bytes(2).unwrap().as_ptr();
        assert_eq!(g.refresh(&w, t, false, 2), Some(0));
        assert_eq!(g.bytes(1).unwrap().as_ptr(), static_ptr);
        assert_eq!(g.bytes(2).unwrap().as_ptr(), actor_ptr);
        let before = g.info();
        assert_eq!(
            g.refresh_with_limits(&w, t, false, 3, (1, MAX_ACTOR_BYTES)),
            None
        );
        assert_eq!(
            g.refresh_with_limits(&w, t, false, 3, (MAX_TERRAIN_BYTES, 1)),
            None
        );
        assert_eq!(g.info(), before);
        let mut net = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(net.toggle_net(), 1);
        // The fixture's terrain differs, so replace it once, then test the pure pose transition.
        g = Geometry::prepare(&net, t, 4).unwrap();
        let static_ptr = g.bytes(1).unwrap().as_ptr();
        assert!(net.begin_net_aim());
        assert_eq!(g.refresh(&net, t, false, 5), Some(2));
        assert_eq!(g.bytes(1).unwrap().as_ptr(), static_ptr);
        assert_eq!(g.bytes(2).unwrap(), AvatarPose::of(&net).mesh().bytes);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(g.refresh(&w, t, true, 6), Some(3));
        assert_eq!(g.bytes(1).unwrap(), cottage(&w).bytes);
    }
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
                3,
                AvatarPose::of(&w)
            )
            .is_none()
        );
        assert!(
            Geometry::bounded(
                Mesh::default(),
                Mesh {
                    bytes: vec![0; MAX_ACTOR_BYTES + 1]
                },
                3,
                AvatarPose::of(&w)
            )
            .is_none()
        );
    }
}
