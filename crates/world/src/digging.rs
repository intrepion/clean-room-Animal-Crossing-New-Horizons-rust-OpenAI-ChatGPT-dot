//! Player-directed ground edits. Only empty grass is diggable, and holes
//! obstruct movement until filled or the next forward island day.
use super::{Feature, Ground, SIZE, TILE, World};
impl World {
    pub fn shovel_equipped(&self) -> bool {
        self.shovel_equipped
    }
    pub fn toggle_shovel(&mut self) -> u32 {
        if self.room().is_some() || !self.has_shovel() {
            return 0;
        }
        self.stand_bench();
        self.shovel_equipped = !self.shovel_equipped;
        self.path_mode = false;
        self.rod_equipped = false;
        self.can_equipped = false;
        self.net_equipped = false;
        self.axe_equipped = false;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.shovel_equipped { 1 } else { 2 }
    }
    pub fn hole_at(&self, x: i32, z: i32) -> bool {
        (0..SIZE).contains(&x) && (0..SIZE).contains(&z) && self.holes[(z * SIZE + x) as usize]
    }
    pub(super) fn diggable_tile(&self, x: i32, z: i32) -> bool {
        let c = self.cell(x, z);
        c.ground == Ground::Grass
            && c.feature == Feature::Empty
            && (x, z) != (13, 14)
            && !self.path_at(x, z)
    }
    pub(super) fn dig_index(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if !self.diggable_tile(x, z) {
            return None;
        }
        // Never dig into the player's 360 mm footprint.
        if self.x + 180 >= x * TILE
            && self.x - 180 < (x + 1) * TILE
            && self.z + 180 >= z * TILE
            && self.z - 180 < (z + 1) * TILE
        {
            return None;
        }
        Some((z * SIZE + x) as usize)
    }
    fn kick_target(&self) -> Option<usize> {
        if self.room().is_some() || self.active_tool() != 0 {
            return None;
        }
        let i = self.dig_index()?;
        self.holes[i].then_some(i)
    }
    pub fn can_kick_hole(&self) -> bool {
        self.kick_target().is_some()
    }
    /// Empty hands can kick soil back into a facing hole without a shovel.
    pub fn kick_hole(&mut self) -> bool {
        let Some(i) = self.kick_target() else {
            return false;
        };
        self.holes[i] = false;
        true
    }
    pub fn fossils_gathered(&self) -> u32 {
        self.fossils_gathered
    }
    /// Validate original excavation provenance independently of later landscaping.
    /// Orchard growth, paths, and placed furniture cannot invalidate an earned fossil.
    pub(super) fn fossil_site(&self, x: i32, z: i32) -> bool {
        let c = self.base_cell(x, z);
        self.daily_key != 0
            && c.ground == Ground::Grass
            && c.feature == Feature::Empty
            && (x, z) != (13, 14)
            && ((x - 16).abs() > 2 || (z - 16).abs() > 2)
            && super::mix(
                self.seed
                    ^ self.daily_key.wrapping_mul(0x85ebca6b)
                    ^ (x as u32).wrapping_mul(0x9e3779b9)
                    ^ (z as u32).wrapping_mul(0xc2b2ae35),
            )
            .is_multiple_of(67)
    }
    pub(super) fn fossil_tile(&self, x: i32, z: i32) -> bool {
        self.fossil_site(x, z) && self.diggable_tile(x, z)
    }
    pub fn buried_at(&self, x: i32, z: i32) -> bool {
        self.fossil_tile(x, z) && !self.excavated[(z * SIZE + x) as usize] && !self.hole_at(x, z)
    }
    /// 0 unavailable, 1 dig, 2 fill, 3 invalid ground, 4 excavate fossil.
    pub fn dig_preview(&self) -> u32 {
        if !self.shovel_equipped || self.daily_key == 0 {
            return 0;
        }
        let rock = self.rock_preview();
        if rock != 0 {
            return rock;
        }
        if let Some(i) = self.facing_custom_bed() {
            return if self.custom_garden[i] == 1 { 8 } else { 9 };
        }
        if let Some(code) = self.mature_transplant_preview() {
            return code;
        }
        if self.sapling_target().is_some() {
            return 6;
        }
        self.dig_index().map_or(3, |i| {
            if self.holes[i] {
                2
            } else if self.buried_at(i as i32 % SIZE, i as i32 / SIZE) {
                4
            } else {
                1
            }
        })
    }
    pub fn dig_action(&mut self) -> u32 {
        let result = self.dig_preview();
        if result == 10 {
            self.hit_rock();
            return result;
        }
        if result == 8 {
            return self.remove_custom_bed();
        }
        if result == 13 {
            return self.lift_mature_tree();
        }
        if result == 6 {
            return self.lift_sapling();
        }
        if let Some(i) = self.dig_index() {
            match result {
                1 => self.holes[i] = true,
                2 => self.holes[i] = false,
                4 => {
                    if self.fossils_gathered == u32::MAX
                        || !self.pockets.insert(super::pockets::Item::Fossil, 1)
                    {
                        return 5;
                    }
                    self.fossils_gathered += 1;
                    self.excavated[i] = true;
                    self.holes[i] = true;
                }
                _ => {}
            }
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calendar::CivilTime, crafting::Craft};
    fn day(d: u32) -> CivilTime {
        CivilTime::new(2027, 1, d, 5, 0).unwrap()
    }
    pub(super) fn with_shovel() -> World {
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), crate::Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_shovel(), Craft::Built);
        w
    }
    #[test]
    fn excavated_fossil_remains_valid_after_orchard_overwrites_the_hole() {
        let mut w = with_shovel();
        w.refresh_day(day(1));
        w.x = 16500;
        w.z = 10500;
        w.facing = (0, -1);
        w.fruit_gathered = 1;
        assert!(w.pockets.insert(crate::pockets::Item::Sunpear, 1));
        assert_eq!(w.toggle_shovel(), 1);
        assert!(w.buried_at(16, 9));
        assert_eq!(w.dig_action(), 4);
        assert_eq!(w.plant_fruit(), 1);
        assert_eq!(w.orchard_stage(16, 9), 1);
        assert!(!w.buried_at(16, 9));
        let snapshot = w.save();
        let mut restored = World::load(&snapshot).unwrap();
        assert_eq!(restored.save(), snapshot);
        assert_eq!(restored.toggle_shovel(), 1);
        assert_eq!(restored.dig_action(), 6);
        assert!(restored.hole_at(16, 9));
        assert_eq!(restored.replant_sapling(), 1);
        let snapshot = restored.save();
        let mut restored = World::load(&snapshot).unwrap();
        assert_eq!(restored.save(), snapshot);
        assert_eq!(restored.toggle_shovel(), 1);
        assert_eq!(restored.dig_action(), 6);
        assert_eq!(restored.dig_action(), 2);
        assert!(!restored.buried_at(16, 9));
        assert_eq!(restored.dig_action(), 1);
        assert_eq!(restored.fossils_gathered(), 1);
        assert_eq!(
            World::load(&restored.save()).unwrap().save(),
            restored.save()
        );
    }
    #[test]
    fn historical_fossil_site_excludes_impossible_base_land_and_dates() {
        let mut w = with_shovel();
        assert!(!w.fossil_site(16, 9));
        w.refresh_day(day(1));
        assert!(!w.fossil_site(0, 0));
        assert!(!w.fossil_site(13, 13));
        assert!(!w.fossil_site(13, 14));
        assert!(!w.fossil_site(16, 16));
        assert!(w.fossil_site(16, 9));
        assert!(w.fossil_tile(16, 9));
        w.orchard[9 * SIZE as usize + 16] = 1;
        assert!(w.fossil_site(16, 9));
        assert!(!w.fossil_tile(16, 9));
    }
    #[test]
    fn dig_fill_obstruction_persistence_and_forward_day() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_shovel(), 0);
        assert_eq!(w.dig_action(), 0);
        let mut w = with_shovel();
        assert_eq!(w.toggle_shovel(), 1);
        assert_eq!(w.dig_preview(), 0);
        assert_eq!(w.context_hint(), 27);
        w.refresh_day(day(1));
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.dig_preview(), 1);
        assert_eq!(w.context_hint(), 25);
        assert_eq!(w.dig_action(), 1);
        assert!(w.hole_at(16, 15));
        assert!(!w.hole_at(-1, 15));
        assert!(!w.hole_at(16, -1));
        assert!(!w.hole_at(16, 32));
        assert_eq!(w.context_hint(), 26);
        assert!(!w.passable(16500, 15500));
        let restored = World::load(&w.save()).unwrap();
        assert!(restored.hole_at(16, 15));
        assert!(!restored.shovel_equipped());
        assert_eq!(w.dig_action(), 2);
        assert!(!w.hole_at(16, 15));
        assert!(w.passable(16500, 15500));
        w.dig_action();
        w.refresh_day(day(1));
        assert!(w.hole_at(16, 15));
        w.refresh_day(day(2));
        assert!(!w.hole_at(16, 15));
        assert_eq!(w.toggle_shovel(), 2);
        assert_eq!(w.dig_action(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(w.toggle_shovel(), 0);
    }
    #[test]
    fn marked_fossil_is_atomic_and_not_replenished_by_refilling() {
        let mut w = with_shovel();
        assert!(!w.buried_at(16, 10));
        w.refresh_day(day(1));
        let _ = w.buried_at(16, 10);
        w.toggle_shovel();
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.buried_at(x, z) && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        assert_eq!(w.dig_preview(), 4);
        assert_eq!(w.context_hint(), 28);
        w.pockets.insert_shells(190);
        let before = w.clone();
        assert_eq!(w.dig_action(), 5);
        assert_eq!(w, before);
        w.pockets = before.pockets;
        for _ in 0..10 {
            w.pockets.remove_shell();
        }
        w.fossils_gathered = u32::MAX;
        assert_eq!(w.dig_action(), 5);
        w.fossils_gathered = 0;
        // Reset the synthetic capacity stress without changing the genuine tool.
        for _ in 0..180 {
            w.pockets.remove_shell();
        }
        assert_eq!(w.dig_action(), 4);
        assert_eq!(w.fossils_gathered(), 1);
        assert_eq!(w.pockets.fossils(), 1);
        assert!(!w.buried_at(x, z));
        assert_eq!(w.dig_action(), 2);
        assert_eq!(w.dig_action(), 1);
        assert_eq!(w.dig_action(), 2);
        assert_eq!(w.pockets.fossils(), 1);
        let copy = World::load(&w.save()).unwrap();
        assert!(!copy.buried_at(x, z));
        assert_eq!(copy.pockets.fossils(), 1);
        w.refresh_day(day(2));
        assert!(!w.excavated[(z * SIZE + x) as usize]);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_fossil(), crate::economy::Sale::Sold);
        assert_eq!(w.balance(), 250);
        assert_eq!(w.sell_fossil(), crate::economy::Sale::Empty);
        assert_eq!(World::load(&w.save()).unwrap().balance(), 250);
    }
    #[test]
    fn empty_hands_fill_only_the_facing_hole_and_restore_passage() {
        let mut w = with_shovel();
        w.refresh_day(day(1));
        assert!(!w.kick_hole());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert!(!w.can_kick_hole());
        w.toggle_shovel();
        assert_eq!(w.dig_action(), 1);
        assert!(!w.kick_hole());
        w.toggle_shovel();
        assert!(w.can_kick_hole());
        assert_eq!(w.context_hint(), 29);
        for _ in 0..20 {
            w.step(0, -100, true);
        }
        assert!(w.z >= 16180); // actual footprint cannot enter a hole
        assert!(w.kick_hole());
        assert!(!w.kick_hole());
        for _ in 0..10 {
            w.step(0, -100, true);
        }
        assert!(w.z < 16000);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert!(!w.kick_hole());
    }
    #[test]
    fn invalid_targets_never_mutate() {
        let mut w = with_shovel();
        w.refresh_day(day(1));
        w.toggle_shovel();
        for (x, z, fx, fz) in [
            (16500, 29500, 0, 1),
            (13500, 14250, 0, -1),
            (13500, 15250, 0, -1),
            (16500, 16100, 0, -1),
            (16100, 16500, -1, 0),
            (16500, 16900, 0, 1),
            (16900, 16500, 1, 0),
        ] {
            w.x = x;
            w.z = z;
            w.facing = (fx, fz);
            let before = w.clone();
            let result = w.dig_preview();
            assert_eq!(result, 3);
            assert_eq!(w.dig_action(), 3);
            assert_eq!(w.context_hint(), 27);
            assert_eq!(w, before);
        }
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        assert_eq!(w.dig_action(), 3);
        w.x = 16500;
        w.z = 16100;
        w.facing = (0, -1);
        assert_eq!(w.dig_action(), 3);
        w.x = 16900;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.dig_action(), 3);
        assert_eq!(w.dig_preview(), 3);
        w.x = 16500;
        w.z = 16500;
        w.facing = (1, 0);
        assert_eq!(w.dig_action(), 1);
        assert!(w.hole_at(17, 16));
        w.facing = (-1, 0);
        assert_eq!(w.dig_action(), 1);
        assert!(w.hole_at(15, 16));
    }
}
