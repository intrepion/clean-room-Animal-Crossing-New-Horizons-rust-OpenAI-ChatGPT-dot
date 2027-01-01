//! Original landscape permit and packed-earth paths. Purchases debit only
//! earned fictional island coins; paths alter presentation, never walk speed.
use super::{Action, Feature, Ground, SIZE, TILE, World};
pub const PATH_PERMIT_COST: u64 = 300;
impl World {
    pub fn path_permit(&self) -> bool {
        self.path_permit
    }
    pub fn path_mode(&self) -> bool {
        self.path_mode
    }
    /// 1 purchased, 2 not at counter, 3 already owned, 4 insufficient coins.
    pub fn buy_path_permit(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.path_permit {
            return 3;
        }
        if self.balance() < PATH_PERMIT_COST {
            return 4;
        }
        self.path_permit = true;
        1
    }
    pub fn toggle_path_mode(&mut self) -> u32 {
        if self.room().is_some() || !self.path_permit {
            return 0;
        }
        self.stand_bench();
        self.path_mode = !self.path_mode;
        self.rod_equipped = false;
        self.can_equipped = false;
        self.shovel_equipped = false;
        self.net_equipped = false;
        self.axe_equipped = false;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.path_mode { 1 } else { 2 }
    }
    pub fn path_at(&self, x: i32, z: i32) -> bool {
        self.path_style(x, z) != 0
    }
    pub fn path_style(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.paths[(z * SIZE + x) as usize]
    }
    pub fn path_material(&self) -> u8 {
        self.path_material
    }
    pub fn select_path_material(&mut self, style: u32) -> bool {
        if !self.path_mode || !(1..=3).contains(&style) {
            return false;
        }
        self.path_material = style as u8;
        true
    }
    pub(super) fn pathable_tile(&self, x: i32, z: i32) -> bool {
        let c = self.cell(x, z);
        c.ground == Ground::Grass && c.feature == Feature::Empty && !self.hole_at(x, z)
    }
    fn path_target(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        self.pathable_tile(x, z).then_some((z * SIZE + x) as usize)
    }
    /// 0 mode unavailable, 1 lay, 2 erase, 3 blocked.
    pub fn path_preview(&self) -> u32 {
        if !self.path_mode || self.room.is_some() {
            return 0;
        }
        self.path_target().map_or(3, |i| match self.paths[i] {
            0 => 1,
            n if n == self.path_material => 2,
            _ => 4,
        })
    }
    pub fn path_action(&mut self) -> u32 {
        let result = self.path_preview();
        if let Some(i) = self.path_target()
            && (result == 1 || result == 2 || result == 4)
        {
            self.paths[i] = if result == 2 { 0 } else { self.path_material };
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purchase_debits_earned_currency_once_and_paths_persist() {
        let mut w = World::new(42);
        assert_eq!(w.buy_path_permit(), 2);
        assert_eq!(w.toggle_path_mode(), 0);
        assert_eq!(w.path_action(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_path_permit(), 4);
        w.shells_gathered = 8;
        w.sold_shells = 8;
        assert_eq!(w.balance(), 320);
        assert_eq!(w.buy_path_permit(), 1);
        assert_eq!(w.balance(), 20);
        assert_eq!(w.buy_path_permit(), 3);
        assert_eq!(w.toggle_path_mode(), 1);
        assert_eq!(w.path_action(), 3);
        assert_eq!(w.context_hint(), 40);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.context_hint(), 38);
        assert_eq!(w.path_action(), 1);
        assert!(w.path_at(16, 15));
        assert_eq!(w.context_hint(), 39);
        assert!(!w.path_at(-1, 15));
        assert!(!w.path_at(16, -1));
        assert!(w.passable(16500, 15500));
        let copy = World::load(&w.save()).unwrap();
        assert!(copy.path_permit());
        assert!(copy.path_at(16, 15));
        assert!(!copy.path_mode());
        assert_eq!(copy.balance(), 20);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert!(w.path_at(16, 15));
        assert_eq!(w.path_action(), 2);
        assert!(!w.path_at(16, 15));
        assert_eq!(w.toggle_path_mode(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(w.toggle_path_mode(), 0);
        w.path_mode = true;
        assert_eq!(w.path_preview(), 0);
    }
    #[test]
    fn path_material_replaces_or_erases_without_extra_purchase() {
        let mut w = World::new(42);
        assert!(!w.select_path_material(2));
        w.path_permit = true;
        w.sold_shells = 8;
        w.shells_gathered = 8;
        w.toggle_path_mode();
        assert!(!w.select_path_material(4));
        assert_eq!(w.path_material(), 1);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.path_action(), 1);
        assert_eq!(w.path_style(16, 15), 1);
        assert!(w.select_path_material(2));
        assert_eq!(w.path_preview(), 4);
        assert_eq!(w.context_hint(), 41);
        assert_eq!(w.path_action(), 4);
        assert_eq!(w.path_style(16, 15), 2);
        assert!(w.select_path_material(3));
        assert_eq!(w.path_action(), 4);
        assert_eq!(w.path_style(16, 15), 3);
        let copy = World::load(&w.save()).unwrap();
        assert_eq!(copy.path_style(16, 15), 3);
        assert_eq!(copy.path_material(), 1);
        assert_eq!(copy.balance(), 20);
        assert_eq!(w.path_action(), 2);
        assert_eq!(w.path_style(16, 15), 0);
    }
    #[test]
    fn path_cannot_overlap_hole_or_blocked_terrain() {
        let mut w = World::new(42);
        w.path_permit = true;
        w.toggle_path_mode();
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        assert_eq!(w.path_action(), 3);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.holes[(15 * SIZE + 16) as usize] = true;
        assert_eq!(w.path_action(), 3);
        w.holes[(15 * SIZE + 16) as usize] = false;
        assert_eq!(w.path_action(), 1);
        w.path_mode = false;
        w.shovel_equipped = true;
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.dig_action(), 3);
    }
}
