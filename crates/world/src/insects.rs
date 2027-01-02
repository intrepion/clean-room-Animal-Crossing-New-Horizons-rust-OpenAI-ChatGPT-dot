//! Year-round cedarwing beetles shelter on coastal trees. Perches and
//! captures are deterministic by island day, not wall-clock frame timing.
use super::{Feature, SIZE, TILE, World, pockets::Item};
pub(super) fn moth_season(day: u32) -> bool {
    (4..=10).contains(&((day / 100) % 100))
}
impl World {
    pub fn net_equipped(&self) -> bool {
        self.net_equipped
    }
    pub fn toggle_net(&mut self) -> u32 {
        if self.room().is_some() || !self.has_net() {
            return 0;
        }
        self.stand_bench();
        self.net_equipped = !self.net_equipped;
        self.axe_equipped = false;
        self.path_mode = false;
        self.net_aiming = false;
        self.rod_equipped = false;
        self.can_equipped = false;
        self.shovel_equipped = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.net_equipped { 1 } else { 2 }
    }
    /// Release onto grass outdoors; lifetime discoveries and currency remain unchanged.
    /// 1 released, 2 unavailable ground, 3 empty, 4 invalid ledger.
    pub fn release_insect(&mut self) -> u32 {
        if self.room().is_some()
            || self
                .cell(self.x.div_euclid(TILE), self.z.div_euclid(TILE))
                .ground
                != super::Ground::Grass
        {
            return 2;
        }
        if self.pockets.insects() == 0 {
            return 3;
        }
        if self.insect_disposed() >= u64::from(self.insects_caught) {
            return 4;
        }
        self.pockets.remove_insect();
        self.insects_released += 1;
        1
    }
    pub fn release_moth(&mut self) -> u32 {
        if self.room().is_some()
            || self
                .cell(self.x.div_euclid(TILE), self.z.div_euclid(TILE))
                .ground
                != super::Ground::Grass
        {
            return 2;
        }
        if self.pockets.moths() == 0 {
            return 3;
        }
        if self.moth_disposed() >= u64::from(self.moths_caught) {
            return 4;
        }
        self.pockets.remove_moth();
        self.moths_released += 1;
        1
    }
    pub fn net_aiming(&self) -> bool {
        self.net_aiming
    }
    /// A held swing action braces the net and slows the fixed-step explorer.
    pub fn begin_net_aim(&mut self) -> bool {
        if !self.net_equipped || self.room().is_some() {
            return false;
        }
        self.net_aiming = true;
        true
    }
    pub fn cancel_net_aim(&mut self) {
        self.net_aiming = false;
    }
    pub fn release_net_aim(&mut self) -> u32 {
        if !self.net_aiming {
            return 0;
        }
        self.net_aiming = false;
        self.catch_insect()
    }
    pub fn insects_caught(&self) -> u32 {
        self.insects_caught
    }
    pub fn moths_caught(&self) -> u32 {
        self.moths_caught
    }
    /// Stable tree species: cedarwings keep their original perches; amber
    /// lantern moths rest on separate trees during the warm island months.
    pub(super) fn tree_insect_kind(&self, x: i32, z: i32) -> u32 {
        if self.daily_key == 0 || self.cell(x, z).feature != Feature::Tree {
            return 0;
        }
        let roll = super::mix(
            self.seed
                ^ self.daily_key.wrapping_mul(0x27d4eb2d)
                ^ (x as u32).wrapping_mul(0x165667b1)
                ^ (z as u32).wrapping_mul(0x9e3779b9),
        ) % 3;
        if roll == 0 {
            1
        } else if roll == 1 && moth_season(self.daily_key) {
            2
        } else {
            0
        }
    }
    pub(super) fn insect_tree(&self, x: i32, z: i32) -> bool {
        self.tree_insect_kind(x, z) > 0
    }
    pub fn insect_kind(&self, x: i32, z: i32) -> u32 {
        let kind = self.tree_insect_kind(x, z);
        if kind == 0 {
            return 0;
        }
        let i = (z * SIZE + x) as usize;
        if self.insect_captured[i] || self.insect_fled[i] {
            0
        } else {
            kind
        }
    }
    pub fn insect_at(&self, x: i32, z: i32) -> bool {
        self.insect_kind(x, z) > 0
    }
    pub fn insect_fled_count(&self) -> u16 {
        self.insect_fled_count
    }
    /// A short bounded neighborhood only: no island-wide scan during movement.
    pub(super) fn scare_insects(&mut self) {
        let (tx, tz) = (self.x.div_euclid(TILE), self.z.div_euclid(TILE));
        for z in tz - 2..=tz + 2 {
            for x in tx - 2..=tx + 2 {
                let dx = x * TILE + TILE / 2 - self.x;
                let dz = z * TILE + TILE / 2 - self.z;
                if dx * dx + dz * dz <= 1350 * 1350 && self.insect_at(x, z) {
                    let i = (z * SIZE + x) as usize;
                    self.insect_fled[i] = true;
                    self.insect_fled_count += 1;
                }
            }
        }
    }
    /// 0 unavailable, 1 caught, 2 no reachable beetle, 3 pockets/ledger full.
    pub fn catch_insect(&mut self) -> u32 {
        if !self.net_equipped || self.room().is_some() {
            return 0;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        let kind = self.insect_kind(x, z);
        let (item, ledger, result) = match kind {
            1 => (Item::Cedarwing, &mut self.insects_caught, 1),
            2 => (Item::Ambermoth, &mut self.moths_caught, 4),
            _ => return 2,
        };
        if *ledger == u32::MAX || !self.pockets.insert(item, 1) {
            return 3;
        }
        *ledger += 1;
        self.insect_captured[(z * SIZE + x) as usize] = true;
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
    fn net_world() -> World {
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), crate::Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_net(), Craft::Built);
        w
    }
    #[test]
    fn moth_release_preserves_discovery_and_needs_grass() {
        let mut w = net_world();
        assert_eq!(w.release_moth(), 3);
        w.pockets.insert(Item::Ambermoth, 1);
        assert_eq!(w.release_moth(), 4);
        w.moths_caught = 1;
        w.refresh_day(CivilTime::new(2027, 7, 1, 5, 0).unwrap());
        w.x = 16500;
        w.z = 29500;
        assert_eq!(w.release_moth(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.release_moth(), 2);
        w.room = None;
        assert_eq!(w.release_moth(), 1);
        assert_eq!(w.moths_caught(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn amber_lantern_moth_has_distinct_season_perches_and_capture() {
        let mut w = net_world();
        w.refresh_day(day(1));
        assert!(
            (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .all(|(x, z)| w.insect_kind(x, z) != 2)
        );
        w.refresh_day(CivilTime::new(2027, 7, 1, 5, 0).unwrap());
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_kind(x, z) == 2 && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        w.toggle_net();
        assert_eq!(w.context_hint(), 32);
        assert_eq!(w.catch_insect(), 4);
        assert_eq!(w.moths_caught(), 1);
        assert_eq!(w.insects_caught(), 0);
        assert_eq!(w.pockets.moths(), 1);
        assert_eq!(w.catch_insect(), 2);
        assert_eq!(World::load(&w.save()).unwrap().pockets.moths(), 1);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_moth(), crate::economy::Sale::Sold);
        assert_eq!(w.balance(), 210);
        assert_eq!(World::load(&w.save()).unwrap().balance(), 210);
    }
    #[test]
    fn held_net_brace_slows_and_release_swings_once() {
        let mut w = net_world();
        assert!(!w.begin_net_aim());
        assert_eq!(w.release_net_aim(), 0);
        w.toggle_net();
        w.refresh_day(day(1));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_at(x, z) && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        assert!(w.begin_net_aim());
        assert!(w.net_aiming());
        let old = w.z;
        w.step(0, -100, true);
        assert_eq!(old - w.z, 25);
        assert!(w.insect_at(x, z));
        w.step(0, 100, true);
        assert!(w.insect_at(x, z));
        let restored = World::load(&w.save()).unwrap();
        assert!(!restored.net_aiming());
        w.cancel_net_aim();
        assert_eq!(w.release_net_aim(), 0);
        assert!(w.insect_at(x, z));
        assert!(w.begin_net_aim());
        assert_eq!(w.release_net_aim(), 1);
        assert_eq!(w.release_net_aim(), 0);
        assert!(w.begin_net_aim());
        w.toggle_net();
        assert!(!w.net_aiming());
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        w.net_equipped = true;
        assert!(!w.begin_net_aim());
    }
    #[test]
    fn running_startles_beetles_but_walking_does_not() {
        let mut w = net_world();
        w.refresh_day(day(1));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_at(x, z) && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        w.step(0, -100, false);
        assert!(w.insect_at(x, z));
        assert_eq!(w.insect_fled_count(), 0);
        w.step(0, -100, true);
        assert!(!w.insect_at(x, z));
        assert!(w.insect_fled_count() > 0);
        let n = w.insect_fled_count();
        w.step(0, -100, true);
        assert_eq!(w.insect_fled_count(), n);
        let restored = World::load(&w.save()).unwrap();
        assert_eq!(restored.insect_fled_count(), n);
        assert!(!restored.insect_at(x, z));
        assert_eq!(restored.insects_caught(), 0);
        w.refresh_day(day(2));
        assert_eq!(w.insect_fled_count(), 0);
        // A blocked running request does not mutate the scare ledger.
        w.x = 13500;
        w.z = 14180;
        w.facing = (0, -1);
        w.step(0, -100, true);
        assert_eq!(w.insect_fled_count(), 0);
    }
    #[test]
    fn release_preserves_lifetime_discovery_and_requires_outdoor_grass() {
        let mut w = net_world();
        assert_eq!(w.release_insect(), 3);
        w.pockets.insert(Item::Cedarwing, 1);
        assert_eq!(w.release_insect(), 4);
        w.insects_caught = 1;
        w.refresh_day(day(1));
        w.x = 16500;
        w.z = 29500;
        assert_eq!(w.release_insect(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.release_insect(), 2);
        w.room = None;
        assert_eq!(w.release_insect(), 1);
        assert_eq!(w.insects_caught(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.pockets.insects(), 0);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn capture_is_facing_limited_atomic_and_renewable_by_day() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_net(), 0);
        assert_eq!(w.catch_insect(), 0);
        assert!(!w.insect_at(5, 5));
        let mut w = net_world();
        assert_eq!(w.toggle_net(), 1);
        assert_eq!(w.catch_insect(), 2);
        w.refresh_day(day(1));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_at(x, z) && w.passable(x * TILE + 500, z * TILE - 250))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        assert_eq!(w.context_hint(), 30);
        w.pockets.insert_shells(190);
        let before = w.clone();
        assert_eq!(w.catch_insect(), 3);
        assert_eq!(w, before);
        for _ in 0..190 {
            w.pockets.remove_shell();
        }
        w.insects_caught = u32::MAX;
        assert_eq!(w.catch_insect(), 3);
        w.insects_caught = 0;
        assert_eq!(w.catch_insect(), 1);
        assert_eq!(w.insects_caught(), 1);
        assert!(!w.insect_at(x, z));
        assert_eq!(w.context_hint(), 31);
        assert_eq!(w.catch_insect(), 2);
        let restored = World::load(&w.save()).unwrap();
        assert!(!restored.net_equipped());
        assert_eq!(restored.pockets.insects(), 1);
        assert!(!restored.insect_at(x, z));
        w.refresh_day(day(2));
        assert!(!w.insect_captured[(z * SIZE + x) as usize]);
        assert_eq!(w.toggle_net(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(w.toggle_net(), 0);
        w.net_equipped = true;
        assert_eq!(w.catch_insect(), 0);
    }
}
