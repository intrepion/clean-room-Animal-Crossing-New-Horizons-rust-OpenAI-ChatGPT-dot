//! Bounded home chest for harvested materials. Transfers conserve the material ledger.
use super::{TILE, World, pockets::Item, room::Room};
pub const STORAGE_LIMIT: u16 = 100;
impl World {
    pub fn stored_material(&self, kind: u32) -> u16 {
        match kind {
            1 => self.home_storage[0],
            2 => self.home_storage[1],
            _ => 0,
        }
    }
    pub fn at_storage(&self) -> bool {
        let Some(room) = self.room() else {
            return false;
        };
        if room.resting {
            return false;
        }
        let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
        let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
        Room::furniture(x, z, self.room_layout()) == 3
    }
    /// 1 moved, 2 not at chest, 3 invalid, 4 insufficient source,
    /// 5 chest full, 6 pockets full.
    pub fn storage_transfer(&mut self, kind: u32, count: u32, deposit: bool) -> u32 {
        if !self.at_storage() {
            return 2;
        }
        let (index, item) = match kind {
            1 => (0, Item::Shell),
            2 => (1, Item::Twig),
            _ => return 3,
        };
        if !(1..=u32::from(STORAGE_LIMIT)).contains(&count) {
            return 3;
        }
        let count = count as u16;
        if deposit {
            if u32::from(self.home_storage[0]) + u32::from(self.home_storage[1]) + u32::from(count)
                > u32::from(STORAGE_LIMIT)
            {
                return 5;
            }
            if !self.pockets.remove_material(item, count) {
                return 4;
            }
            self.home_storage[index] += count;
        } else {
            if self.home_storage[index] < count {
                return 4;
            }
            if !self.pockets.insert(item, count) {
                return 6;
            }
            self.home_storage[index] -= count;
        }
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_transaction_requires_location_and_conserves_all_items() {
        let mut w = World::new(42);
        assert_eq!(w.storage_transfer(1, 1, true), 2);
        assert_eq!(w.stored_material(9), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        assert!(w.enter_cottage());
        assert_eq!(w.storage_transfer(1, 1, true), 2);
        let room = w.room.as_mut().unwrap();
        room.x = 4500;
        room.z = 1500;
        room.facing = (0, -1);
        room.resting = true;
        assert!(!w.at_storage());
        w.room.as_mut().unwrap().resting = false;
        assert!(w.at_storage());
        assert_eq!(w.context_hint(), 44);
        assert_eq!(w.use_furniture(), 6);
        assert_eq!(w.storage_transfer(3, 1, true), 3);
        assert_eq!(w.storage_transfer(1, 0, true), 3);
        assert_eq!(w.storage_transfer(1, 101, true), 3);
        assert_eq!(w.storage_transfer(1, 1, true), 4);
        assert_eq!(w.storage_transfer(2, 1, false), 4);
        assert!(w.pockets.insert(Item::Shell, 100));
        assert!(w.pockets.insert(Item::Twig, 15));
        assert_eq!(w.storage_transfer(1, 90, true), 1);
        assert_eq!(w.storage_transfer(2, 10, true), 1);
        assert_eq!(w.storage_transfer(2, 1, true), 5);
        assert_eq!(w.stored_material(1), 90);
        assert_eq!(w.stored_material(2), 10);
        assert_eq!(w.pockets.count(), 10);
        assert_eq!(w.pockets.twigs(), 5);
        assert_eq!(w.storage_transfer(1, 10, false), 1);
        assert_eq!(w.storage_transfer(2, 5, false), 1);
        assert_eq!(w.pockets.count(), 20);
        assert_eq!(w.pockets.twigs(), 10);
        assert!(w.pockets.insert(Item::Shell, 170));
        let before = w.clone();
        assert_eq!(w.storage_transfer(2, 1, false), 6);
        assert_eq!(w, before);
        assert!(!w.pockets.remove_material(Item::Rod, 1));
    }
}
