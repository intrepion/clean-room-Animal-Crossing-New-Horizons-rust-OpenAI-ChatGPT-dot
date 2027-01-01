//! Starter cottage: a bounded, separate indoor scene, using the shared fixed step.
use super::{Action, TILE, World};
pub const WIDTH: i32 = 6;
pub const DEPTH: i32 = 5;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub x: i32,
    pub z: i32,
    pub facing: (i32, i32),
}
impl Room {
    pub(super) fn from_saved(x: i32, z: i32, facing: (i32, i32)) -> Option<Self> {
        if !(180..=WIDTH * TILE - 180).contains(&x)
            || !(180..=DEPTH * TILE - 180).contains(&z)
            || !Self::passable(x, z)
            || !(-1..=1).contains(&facing.0)
            || !(-1..=1).contains(&facing.1)
            || facing == (0, 0)
        {
            return None;
        }
        Some(Self { x, z, facing })
    }
    fn new() -> Self {
        Self {
            x: 3000,
            z: 4250,
            facing: (0, -1),
        }
    }
    /// Furniture IDs are shared by collision and platform rendering.
    pub fn furniture(x: i32, z: i32) -> u32 {
        match (x, z) {
            (0, 0) | (0, 1) => 1, // bed
            (5, 0) | (5, 1) => 2, // shelves
            _ => 0,
        }
    }
    fn passable(x: i32, z: i32) -> bool {
        [-180, 180].into_iter().all(|dx| {
            [-180, 180].into_iter().all(|dz| {
                let tx = (x + dx).div_euclid(TILE);
                let tz = (z + dz).div_euclid(TILE);
                (0..WIDTH).contains(&tx) && (0..DEPTH).contains(&tz) && Self::furniture(tx, tz) == 0
            })
        })
    }
    pub(super) fn walk(&mut self, dx: i32, dz: i32, facing: (i32, i32)) {
        self.facing = facing;
        if Self::passable(self.x + dx, self.z) {
            self.x += dx;
        }
        if Self::passable(self.x, self.z + dz) {
            self.z += dz;
        }
    }
    pub fn at_door(self) -> bool {
        (2500..3500).contains(&self.x) && self.z >= 4000
    }
}
impl World {
    pub fn room(&self) -> Option<Room> {
        self.room
    }
    /// Enter from the actual cottage counter, never remotely or with an equipped rod.
    pub fn enter_cottage(&mut self) -> bool {
        if self.room.is_some() || self.equipped() || self.interact() != Action::House {
            return false;
        }
        self.room = Some(Room::new());
        true
    }
    pub fn leave_cottage(&mut self) -> bool {
        if !self.room.is_some_and(Room::at_door) {
            return false;
        }
        self.room = None;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_room_collision_and_door_only_exit() {
        let mut w = World::new(42);
        assert!(!w.enter_cottage());
        assert!(!w.leave_cottage());
        assert!(!Room::passable(-1, 3000));
        assert!(!Room::passable(6000, 3000));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.rod_equipped = true;
        assert!(!w.enter_cottage());
        w.rod_equipped = false;
        let before = w.clone();
        assert!(w.enter_cottage());
        assert!(!w.enter_cottage());
        assert_eq!(w.interact(), Action::Nothing);
        assert_eq!(w.pickup(), crate::Pickup::Nothing);
        assert_eq!(w.toggle_rod(), 0);
        for _ in 0..60 {
            w.step(0, -100, true);
        }
        assert!(!w.leave_cottage());
        assert_eq!(w.room().unwrap().z, 250);
        for _ in 0..80 {
            w.step(-100, 0, true);
        }
        assert!(w.room().unwrap().x >= 1180);
        for _ in 0..80 {
            w.step(100, 0, true);
        }
        assert!(w.room().unwrap().x <= 4820);
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.room().unwrap().z <= 4820);
        for _ in 0..80 {
            w.step(-100, 0, true);
            if w.room().unwrap().at_door() {
                break;
            }
        }
        assert!(w.leave_cottage());
        assert_eq!((w.x, w.z, w.facing), (before.x, before.z, before.facing));
        let mut loaded = World::load(&w.save()).unwrap();
        assert!(loaded.enter_cottage());
        assert_eq!(World::load(&loaded.save()).unwrap(), loaded);
    }
}
