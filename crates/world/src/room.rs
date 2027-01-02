//! Starter cottage: a bounded, separate indoor scene, using the shared fixed step.
use super::{Action, TILE, World};
pub const WIDTH: i32 = 6;
pub const DEPTH: i32 = 5;
pub const EXPANSION_COST: u64 = 500;
pub const DECOR_COST: u64 = 180;
pub const RUG_COST: u64 = 80;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub x: i32,
    pub z: i32,
    pub facing: (i32, i32),
    pub resting: bool,
}
impl Room {
    pub(super) fn from_saved(x: i32, z: i32, facing: (i32, i32), layout: u8) -> Option<Self> {
        let (width, depth) = Self::size(layout);
        if !(180..=width * TILE - 180).contains(&x)
            || !(180..=depth * TILE - 180).contains(&z)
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
    fn new(layout: u8) -> Self {
        let (width, depth) = Self::size(layout);
        Self {
            x: width * TILE / 2,
            z: depth * TILE - 750,
            facing: (0, -1),
            resting: false,
        }
    }
    pub fn size(layout: u8) -> (i32, i32) {
        if layout >= 2 { (8, 7) } else { (WIDTH, DEPTH) }
    }
    /// Furniture IDs are shared by collision and platform rendering.
    pub fn furniture(x: i32, z: i32, layout: u8) -> u32 {
        let (width, _) = Self::size(layout);
        let offset = i32::from(layout & 1);
        if layout >= 2 && x == width / 2 && z == 0 {
            return 3;
        }
        if (0..2).contains(&z) {
            if x == offset {
                return 1;
            }
            if x == width - 1 - offset {
                return 2;
            }
        }
        0
    }
    fn passable(x: i32, z: i32, layout: u8) -> bool {
        let (width, depth) = Self::size(layout);
        [-180, 180].into_iter().all(|dx| {
            [-180, 180].into_iter().all(|dz| {
                let tx = (x + dx).div_euclid(TILE);
                let tz = (z + dz).div_euclid(TILE);
                (0..width).contains(&tx)
                    && (0..depth).contains(&tz)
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
    pub fn at_door(self, layout: u8) -> bool {
        let (width, depth) = Self::size(layout);
        let center = width * TILE / 2;
        (center - 500..center + 500).contains(&self.x) && self.z >= (depth - 1) * TILE
    }
}
impl World {
    /// 0 not owned, 1 tidegrass, 2 sunset, 3 storm.
    pub fn woven_rug(&self) -> u8 {
        self.woven_rug
    }
    /// 1 purchased, 2 not at counter, 3 already owned, 4 insufficient coins.
    pub fn buy_woven_rug(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.woven_rug != 0 {
            return 3;
        }
        if self.balance() < RUG_COST {
            return 4;
        }
        self.woven_rug = 1;
        1
    }
    /// A reviewed design change never spends coins or changes collision.
    /// 1 changed, 0 unavailable, 2 invalid design, 3 stale review.
    pub fn change_woven_rug(&mut self, expected: u32, design: u32) -> u32 {
        if self.room.is_none() || self.woven_rug == 0 {
            return 0;
        }
        if !(1..=3).contains(&design) {
            return 2;
        }
        if expected != u32::from(self.woven_rug) {
            return 3;
        }
        self.woven_rug = design as u8;
        1
    }
    /// 0 unowned, 1 original palette, 2 sea-glass, 3 evening ochre.
    pub fn room_decor(&self) -> u8 {
        self.room_decor
    }
    pub fn buy_decor(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.room_decor != 0 {
            return 3;
        }
        if self.balance() < DECOR_COST {
            return 4;
        }
        self.room_decor = 1;
        1
    }
    pub fn cycle_room_decor(&mut self) -> u32 {
        if self.room.is_none() || self.room_decor == 0 {
            return 0;
        }
        self.room_decor = self.room_decor % 3 + 1;
        u32::from(self.room_decor)
    }
    pub fn cottage_expanded(&self) -> bool {
        self.cottage_expanded
    }
    pub fn room_layout(&self) -> u8 {
        self.cottage_layout + 2 * u8::from(self.cottage_expanded)
    }
    pub fn room_size(&self) -> (i32, i32) {
        Room::size(self.room_layout())
    }
    pub fn buy_cottage_expansion(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.cottage_expanded {
            return 3;
        }
        if self.balance() < EXPANSION_COST {
            return 4;
        }
        self.cottage_expanded = true;
        1
    }
    pub fn cottage_layout(&self) -> u8 {
        self.cottage_layout
    }
    pub fn cottage_furniture(&self, x: i32, z: i32) -> u32 {
        Room::furniture(x, z, self.room_layout())
    }
    /// Swap to another curated furniture arrangement only if indoors and the player fits.
    pub fn arrange_cottage(&mut self, layout: u32) -> u32 {
        let Some(room) = self.room else {
            return 0;
        };
        if layout > 1 {
            return 2;
        }
        if room.resting
            || !Room::passable(
                room.x,
                room.z,
                layout as u8 + 2 * u8::from(self.cottage_expanded),
            )
        {
            return 3;
        }
        self.cottage_layout = layout as u8;
        1
    }
    /// A=rest, stand, read, or report no furniture in reach. The room location
    /// stays on a safe floor tile, so standing and saving never trap the player.
    pub fn use_furniture(&mut self) -> u32 {
        let has_collection = self.collection_mask() != 0;
        let layout = self.room_layout();
        let Some(room) = self.room.as_mut() else {
            return 0;
        };
        if room.resting {
            room.resting = false;
            return 2;
        }
        let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
        let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
        match Room::furniture(x, z, layout) {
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
            3 => 6,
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
            || self.axe_equipped()
            || self.path_mode()
            || self.interact() != Action::House
        {
            return false;
        }
        self.room = Some(Room::new(self.room_layout()));
        true
    }
    pub fn leave_cottage(&mut self) -> bool {
        if !self
            .room
            .is_some_and(|room| room.at_door(self.room_layout()))
        {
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
            if w.room().unwrap().at_door(0) {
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
        w.room = Some(Room::new(0));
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
    #[test]
    fn cottage_expansion_purchases_actual_floor_space_and_preserves_it() {
        let mut w = World::new(42);
        assert_eq!(w.buy_cottage_expansion(), 2);
        assert_eq!(w.room_size(), (6, 5));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_cottage_expansion(), 4);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert!(w.cottage_expanded());
        assert_eq!(w.balance(), 20);
        assert_eq!(w.buy_cottage_expansion(), 3);
        assert_eq!(w.room_size(), (8, 7));
        assert!(w.enter_cottage());
        assert_eq!((w.room().unwrap().x, w.room().unwrap().z), (4000, 6250));
        assert!(w.leave_cottage());
        assert!(w.enter_cottage());
        for _ in 0..55 {
            w.step(100, 0, false);
        }
        assert!(w.room().unwrap().x > 6000);
        assert!(!w.leave_cottage());
        let copy = World::load(&w.save()).unwrap();
        assert_eq!(copy, w);
        assert_eq!(w.cottage_furniture(7, 0), 2);
        assert_eq!(w.arrange_cottage(1), 1);
        assert_eq!(w.cottage_furniture(6, 0), 2);
    }
    #[test]
    fn woven_rug_costs_real_coins_once_and_reviewed_patterns_do_not_move_the_player() {
        let mut w = World::new(42);
        assert_eq!(w.buy_woven_rug(), 2);
        assert_eq!(w.change_woven_rug(0, 1), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_woven_rug(), 4);
        assert!(w.enter_cottage());
        assert_eq!(w.change_woven_rug(0, 1), 0);
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.balance(), 80);
        assert_eq!(w.buy_woven_rug(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.buy_woven_rug(), 3);
        assert_eq!(w.change_woven_rug(1, 2), 0);
        assert!(w.enter_cottage());
        let position = w.room();
        assert_eq!(w.change_woven_rug(1, 0), 2);
        assert_eq!(w.change_woven_rug(1, 4), 2);
        assert_eq!(w.change_woven_rug(2, 3), 3);
        for design in [2, 3, 1] {
            assert_eq!(w.change_woven_rug(u32::from(w.woven_rug()), design), 1);
            assert_eq!(w.woven_rug(), design as u8);
            assert_eq!(w.balance(), 0);
            assert_eq!(w.room(), position);
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
        }
        assert_eq!(w.stored_material(1), 1);
    }
    #[test]
    fn decor_kit_uses_earned_coins_and_applies_without_altering_layout() {
        let mut w = World::new(42);
        assert_eq!(w.buy_decor(), 2);
        assert_eq!(w.cycle_room_decor(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_decor(), 4);
        w.sold_shells = 5;
        w.shells_gathered = 5;
        assert!(w.enter_cottage());
        assert_eq!(w.cycle_room_decor(), 0);
        assert!(w.leave_cottage());
        assert_eq!(w.buy_decor(), 1);
        assert_eq!(w.balance(), 20);
        assert_eq!(w.buy_decor(), 3);
        assert_eq!(w.cycle_room_decor(), 0);
        assert!(w.enter_cottage());
        let room = w.room();
        for style in [2, 3, 1, 2] {
            assert_eq!(w.cycle_room_decor(), style);
            assert_eq!(w.room_decor(), style as u8);
            assert_eq!(w.room(), room);
        }
        assert_eq!(World::load(&w.save()), Ok(w));
    }
}
