//! Starter cottage: a bounded, separate indoor scene, using the shared fixed step.
use super::{Action, TILE, World};
pub const WIDTH: i32 = 6;
pub const DEPTH: i32 = 5;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub x: i32,
    pub z: i32,
    pub facing: (i32, i32),
    pub resting: bool,
}
impl Room {
    pub(super) fn from_saved(x: i32, z: i32, facing: (i32, i32), layout: u8) -> Option<Self> {
        if !(180..=WIDTH * TILE - 180).contains(&x)
            || !(180..=DEPTH * TILE - 180).contains(&z)
            || !Self::passable(x, z, layout)
            || !(-1..=1).contains(&facing.0)
            || !(-1..=1).contains(&facing.1)
            || facing == (0, 0)
        {
            return None;
        }
        Some(Self {
            x,
            z,
            facing,
            resting: false,
        })
    }
    fn new() -> Self {
        Self {
            x: 3000,
            z: 4250,
            facing: (0, -1),
            resting: false,
        }
    }
    /// Furniture IDs are shared by collision and platform rendering.
    pub fn furniture(x: i32, z: i32, layout: u8) -> u32 {
        if layout == 1 {
            return match (x, z) {
                (1, 0) | (1, 1) => 1,
                (4, 0) | (4, 1) => 2,
                _ => 0,
            };
        }
        match (x, z) {
            (0, 0) | (0, 1) => 1, // bed
            (5, 0) | (5, 1) => 2, // shelves
            _ => 0,
        }
    }
    fn passable(x: i32, z: i32, layout: u8) -> bool {
        [-180, 180].into_iter().all(|dx| {
            [-180, 180].into_iter().all(|dz| {
                let tx = (x + dx).div_euclid(TILE);
                let tz = (z + dz).div_euclid(TILE);
                (0..WIDTH).contains(&tx)
                    && (0..DEPTH).contains(&tz)
                    && Self::furniture(tx, tz, layout) == 0
            })
        })
    }
    pub(super) fn walk(&mut self, dx: i32, dz: i32, facing: (i32, i32), layout: u8) {
        self.facing = facing;
        self.resting = false;
        if Self::passable(self.x + dx, self.z, layout) {
            self.x += dx;
        }
        if Self::passable(self.x, self.z + dz, layout) {
            self.z += dz;
        }
    }
    pub fn at_door(self) -> bool {
        (2500..3500).contains(&self.x) && self.z >= 4000
    }
}
impl World {
    pub fn cottage_layout(&self) -> u8 {
        self.cottage_layout
    }
    pub fn cottage_furniture(&self, x: i32, z: i32) -> u32 {
        Room::furniture(x, z, self.cottage_layout)
    }
    /// Swap to another curated furniture arrangement only if indoors and the player fits.
    pub fn arrange_cottage(&mut self, layout: u32) -> u32 {
        let Some(room) = self.room else {
            return 0;
        };
        if layout > 1 {
            return 2;
        }
        if room.resting || !Room::passable(room.x, room.z, layout as u8) {
            return 3;
        }
        self.cottage_layout = layout as u8;
        1
    }
    /// A=rest, stand, read, or report no furniture in reach. The room location
    /// stays on a safe floor tile, so standing and saving never trap the player.
    pub fn use_furniture(&mut self) -> u32 {
        let has_collection = self.collection_mask() != 0;
        let Some(room) = self.room.as_mut() else {
            return 0;
        };
        if room.resting {
            room.resting = false;
            return 2;
        }
        let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
        let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
        match Room::furniture(x, z, self.cottage_layout) {
            1 => {
                room.resting = true;
                1
            }
            2 => {
                if has_collection {
                    5
                } else {
                    3
                }
            }
            _ => 4,
        }
    }
    pub fn room(&self) -> Option<Room> {
        self.room
    }
    /// Enter from the actual cottage counter, never remotely or with an equipped rod.
    pub fn enter_cottage(&mut self) -> bool {
        if self.room.is_some()
            || self.equipped()
            || self.can_equipped()
            || self.shovel_equipped()
            || self.net_equipped()
            || self.path_mode()
            || self.interact() != Action::House
        {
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
    fn donated_collection_is_accessible_at_shelf_not_remotely() {
        let mut w = World::new(42);
        assert_eq!(w.collection_mask(), 0);
        w.fossil_donated = true;
        w.insect_donated = true;
        assert_eq!(w.collection_mask(), 12);
        assert_eq!(w.use_furniture(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        w.room = Some(Room {
            x: 5500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.context_hint(), 33);
        assert_eq!(w.use_furniture(), 5);
    }
    #[test]
    fn separate_room_collision_and_door_only_exit() {
        let mut w = World::new(42);
        assert!(!w.enter_cottage());
        assert!(!w.leave_cottage());
        assert!(!Room::passable(-1, 3000, 0));
        assert!(!Room::passable(6000, 3000, 0));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.rod_equipped = true;
        assert!(!w.enter_cottage());
        w.rod_equipped = false;
        w.shovel_equipped = true;
        assert!(!w.enter_cottage());
        w.shovel_equipped = false;
        w.path_mode = true;
        assert!(!w.enter_cottage());
        w.path_mode = false;
        w.net_equipped = true;
        assert!(!w.enter_cottage());
        w.net_equipped = false;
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

    #[test]
    fn arranging_furniture_changes_collision_and_persists_outdoors() {
        let mut w = World::new(42);
        assert_eq!(w.arrange_cottage(1), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.arrange_cottage(2), 2);
        w.room = Some(Room {
            x: 1500,
            z: 500,
            facing: (0, 1),
            resting: false,
        });
        assert_eq!(w.arrange_cottage(1), 3);
        assert_eq!(w.cottage_layout(), 0);
        w.room = Some(Room::new());
        assert_eq!(w.arrange_cottage(1), 1);
        assert_eq!(w.cottage_furniture(0, 0), 0);
        assert_eq!(w.cottage_furniture(1, 1), 1);
        assert_eq!(w.cottage_furniture(4, 1), 2);
        assert_eq!(w.cottage_furniture(3, 3), 0);
        assert!(!Room::passable(1500, 500, 1));
        assert!(Room::passable(500, 500, 1));
        assert!(w.leave_cottage());
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn bed_rest_and_books_are_reachable_and_safe() {
        let mut w = World::new(42);
        assert_eq!(w.use_furniture(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.use_furniture(), 4);
        w.room = Some(Room {
            x: 500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.use_furniture(), 1);
        assert!(w.room().unwrap().resting);
        assert_eq!(w.arrange_cottage(1), 3);
        w.step(0, 0, false);
        assert!(w.room().unwrap().resting);
        assert_eq!(w.use_furniture(), 2);
        assert!(!w.room().unwrap().resting);
        w.use_furniture();
        w.step(0, -100, false);
        assert!(!w.room().unwrap().resting);
        w.use_furniture();
        let saved = World::load(&w.save()).unwrap();
        assert!(!saved.room().unwrap().resting);
        assert_eq!(saved.room().unwrap().x, w.room().unwrap().x);
        w.room = Some(Room {
            x: 5500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.use_furniture(), 3);
    }
}
