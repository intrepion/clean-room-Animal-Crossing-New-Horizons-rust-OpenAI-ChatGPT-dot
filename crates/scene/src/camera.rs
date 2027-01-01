//! Shared platform-neutral frame parameters for the original rolling camera.
use crate::{View, avatar::anchor, clock::Visual, oriented_uniform, room::camera};
use driftwillow_world::World;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFrame {
    pub sky: [f32; 3],
    pub terrain: [u8; 64],
    pub actor: [u8; 64],
}
pub fn frame(world: &World, view: View, width: u32, height: u32, visual: Visual) -> CameraFrame {
    let avatar = anchor(world);
    if world.room().is_some() {
        CameraFrame {
            sky: [0.14, 0.19, 0.17],
            terrain: oriented_uniform(camera(world, width, height, [0., 0., 0.]), (0, 1)),
            actor: oriented_uniform(camera(world, width, height, avatar.position), avatar.facing),
        }
    } else {
        let center = [world.x as f32 / 1000., world.z as f32 / 1000.];
        CameraFrame {
            sky: visual.sky,
            terrain: oriented_uniform(
                view.lit_uniform(width, height, center, [0., 0., 0.], visual.ambient),
                (0, 1),
            ),
            actor: oriented_uniform(
                view.lit_uniform(width, height, center, avatar.position, visual.ambient),
                avatar.facing,
            ),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::calendar::CivilTime;
    fn values(bytes: [u8; 64]) -> [f32; 16] {
        std::array::from_fn(|i| f32::from_ne_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap()))
    }
    #[test]
    fn projection_observes_real_movement_views_room_and_lighting() {
        let mut w = World::new(42);
        let noon = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let visual = Visual::at(&w, noon);
        let start = frame(&w, View::Island, 720, 1280, visual);
        assert_eq!(start.sky, visual.sky);
        assert_eq!(&values(start.actor)[8..11], &anchor(&w).position);
        for v in [View::Vista, View::Overhead] {
            assert_ne!(frame(&w, v, 720, 1280, visual).terrain, start.terrain);
        }
        w.step(100, 0, false);
        let moved = frame(&w, View::Island, 720, 1280, visual);
        assert_ne!(moved.terrain, start.terrain);
        assert_ne!(moved.actor, start.actor);
        let midnight = CivilTime::new(2027, 1, 1, 0, 0).unwrap();
        let dark = frame(&w, View::Island, 720, 1280, Visual::at(&w, midnight));
        assert_ne!(dark.sky, moved.sky);
        assert_ne!(dark.terrain, moved.terrain);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        let indoor = frame(&w, View::Island, 360, 800, visual);
        assert_eq!(values(indoor.terrain)[11], 1.0);
        assert_eq!(
            indoor,
            frame(&w, View::Overhead, 360, 800, Visual::at(&w, midnight))
        );
        assert_ne!(
            indoor.terrain,
            frame(&w, View::Island, 1280, 720, visual).terrain
        );
    }
}
