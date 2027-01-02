//! Fixed-step fishing state with inventory-safe catches.
use super::{
    Ground, TILE, World,
    calendar::{CivilTime, Phase, Season},
    mix,
    pockets::Item,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fishing {
    #[default]
    Idle,
    Waiting {
        x: i32,
        z: i32,
        bite: u64,
        species: Item,
    },
    Bite {
        x: i32,
        z: i32,
        deadline: u64,
        species: Item,
    },
    Missed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FishAction {
    NotEquipped = 0,
    NoWater = 1,
    Cast = 2,
    Early = 3,
    Landed = 4,
    FullReleased = 5,
    MoonstripeLanded = 6,
    CopperwakeLanded = 7,
}
impl Fishing {
    pub fn status(self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::Waiting { .. } => 1,
            Self::Bite { .. } => 2,
            Self::Missed => 3,
        }
    }
    pub fn target(self) -> (i32, i32) {
        match self {
            Self::Waiting { x, z, .. } | Self::Bite { x, z, .. } => (x, z),
            _ => (0, 0),
        }
    }
}
/// The species selected at cast time. The field guide shares this exact rule.
pub fn fish_species(time: CivilTime) -> Item {
    match time.phase() {
        Phase::Dusk | Phase::Night => Item::Moonstripe,
        Phase::Dawn if time.season() == Season::Summer => Item::Copperwake,
        _ => Item::Fish,
    }
}
impl World {
    pub fn equipped(&self) -> bool {
        self.rod_equipped
    }
    /// Return 0 if there is no rod, 1 when equipped, and 2 when stowed.
    pub fn toggle_rod(&mut self) -> u32 {
        if self.room().is_some() || !self.has_rod() {
            return 0;
        }
        self.stand_bench();
        self.rod_equipped = !self.rod_equipped;
        self.path_mode = false;
        self.can_equipped = false;
        self.shovel_equipped = false;
        self.net_equipped = false;
        self.axe_equipped = false;
        self.net_aiming = false;
        self.fishing = Fishing::Idle;
        if self.rod_equipped { 1 } else { 2 }
    }
    pub fn fishing(&self) -> Fishing {
        self.fishing
    }
    pub fn fish_action(&mut self) -> FishAction {
        self.fish_action_at(CivilTime::default_epoch())
    }
    pub fn fish_action_at(&mut self, time: CivilTime) -> FishAction {
        if !self.rod_equipped {
            return FishAction::NotEquipped;
        }
        match self.fishing {
            Fishing::Waiting { .. } => {
                self.fishing = Fishing::Idle;
                FishAction::Early
            }
            Fishing::Bite { species, .. } => {
                self.fishing = Fishing::Idle;
                let (caught, landed) = match species {
                    Item::Moonstripe => (&mut self.moonstripe_caught, FishAction::MoonstripeLanded),
                    Item::Copperwake => (&mut self.copperwake_caught, FishAction::CopperwakeLanded),
                    _ => (&mut self.fish_caught, FishAction::Landed),
                };
                *caught = caught.saturating_add(1);
                if self.pockets.insert(species, 1) {
                    self.record_pier_catch(time);
                    landed
                } else {
                    FishAction::FullReleased
                }
            }
            Fishing::Idle | Fishing::Missed => {
                if let Some((x, z)) = self.shore_target() {
                    let delay = 90 + u64::from(mix(self.seed ^ (self.tick as u32)) % 60);
                    self.fishing = Fishing::Waiting {
                        x,
                        z,
                        bite: self.tick.saturating_add(delay),
                        species: fish_species(time),
                    };
                    return FishAction::Cast;
                }
                FishAction::NoWater
            }
        }
    }
    pub(super) fn shore_target(&self) -> Option<(i32, i32)> {
        if self.room().is_some()
            || !matches!(
                self.cell(self.x.div_euclid(TILE), self.z.div_euclid(TILE))
                    .ground,
                Ground::Sand | Ground::Pier
            )
        {
            return None;
        }
        for distance in [2000, 3000, 4000] {
            let (x, z) = (
                self.x + self.facing.0 * distance,
                self.z + self.facing.1 * distance,
            );
            if self.cell(x.div_euclid(TILE), z.div_euclid(TILE)).ground == Ground::Sea {
                return Some((x, z));
            }
        }
        None
    }
    /// Return a single retained fish to the ocean. The lifetime journal is unchanged.
    /// 1 released, 2 not at the shore, 3 empty, 4 unsupported species.
    pub fn release_fish(&mut self, kind: u32) -> u32 {
        if kind != Item::Fish as u32
            && kind != Item::Moonstripe as u32
            && kind != Item::Copperwake as u32
        {
            return 4;
        }
        if self.shore_target().is_none() {
            return 2;
        }
        if kind == Item::Fish as u32 {
            if self.pockets.fish() == 0 {
                return 3;
            }
            self.pockets.remove_fish();
        } else if kind == Item::Moonstripe as u32 {
            if self.pockets.moonstripe() == 0 {
                return 3;
            }
            self.pockets.remove_moonstripe();
        } else {
            if self.pockets.copperwake() == 0 {
                return 3;
            }
            self.pockets.remove_copperwake();
        }
        1
    }
    pub(super) fn advance_fishing(&mut self, moving: bool) {
        if moving {
            self.fishing = Fishing::Idle;
            return;
        }
        match self.fishing {
            Fishing::Waiting {
                x,
                z,
                bite,
                species,
            } if self.tick >= bite => {
                self.fishing = Fishing::Bite {
                    x,
                    z,
                    deadline: self.tick.saturating_add(48),
                    species,
                }
            }
            Fishing::Bite { deadline, .. } if self.tick >= deadline => {
                self.fishing = Fishing::Missed
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn coast() -> World {
        let mut w = World::new(42);
        assert!(w.pockets.insert(super::super::pockets::Item::Twig, 5));
        w.pockets.consume_twigs_for_rod(5);
        w.x = 16 * TILE + 500;
        w.z = 29 * TILE + 500;
        w.facing = (0, 1);
        w
    }
    #[test]
    fn original_summer_dawn_copperwake_has_independent_catch_and_release() {
        let mut w = coast();
        w.refresh_day(CivilTime::new(2027, 6, 1, 5, 0).unwrap());
        w.tree_twigs_gathered = 5;
        assert_eq!(w.toggle_rod(), 1);
        let dawn = CivilTime::new(2027, 6, 1, 5, 0).unwrap();
        let day = CivilTime::new(2027, 6, 1, 8, 0).unwrap();
        assert_eq!(w.release_fish(20), 3);
        assert_eq!(w.fish_action_at(dawn), FishAction::Cast);
        for _ in 0..200 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action_at(day), FishAction::CopperwakeLanded);
        assert_eq!(w.copperwake_caught(), 1);
        assert_eq!(w.pockets.copperwake(), 1);
        assert_eq!(
            w.pockets.slot(w.pockets.used() - 1),
            Some((Item::Copperwake, 1))
        );
        assert_eq!(w.pockets.slot(0), Some((Item::Rod, 1)));
        assert_eq!(w.pockets.slot(w.pockets.used()), None);
        assert_eq!(w.release_fish(20), 1);
        assert_eq!(w.pockets.copperwake(), 0);
        assert_eq!(w.copperwake_caught(), 1);
        assert_eq!(
            w.fish_action_at(CivilTime::new(2027, 1, 1, 5, 0).unwrap()),
            FishAction::Cast
        );
        for _ in 0..200 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action_at(day), FishAction::Landed);
        assert_eq!(w.fish_caught(), 1);
        assert_eq!(w.moonstripe_caught(), 0);
        assert_eq!(w.fish_action_at(dawn), FishAction::Cast);
        for _ in 0..200 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action_at(dawn), FishAction::CopperwakeLanded);
        w.toggle_rod();
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }
    #[test]
    fn cast_wait_reel_cancel_and_timeout() {
        let mut w = coast();
        assert_eq!(w.fish_action(), FishAction::NotEquipped);
        assert_eq!(w.toggle_rod(), 1);
        assert!(w.equipped());
        assert_eq!(w.fish_action(), FishAction::Cast);
        assert_eq!(w.fishing().status(), 1);
        assert_ne!(w.fishing().target(), (0, 0));
        assert_eq!(w.fish_action(), FishAction::Early);
        assert_eq!(w.fishing().target(), (0, 0));
        assert_eq!(w.fish_action(), FishAction::Cast);
        for _ in 0..200 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fishing().status(), 2);
        assert_eq!(w.fish_action(), FishAction::Landed);
        assert_eq!(w.fish_caught(), 1);
        assert_eq!(w.fish_action(), FishAction::Cast);
        for _ in 0..200 {
            w.step(0, 0, false);
        }
        assert_eq!(w.fishing().status(), 3);
        assert_eq!(w.fish_action(), FishAction::Cast);
        w.step(100, 0, false);
        assert_eq!(w.fishing().status(), 0);
        assert_eq!(w.toggle_rod(), 2);
        assert!(!w.equipped());
    }
    #[test]
    fn rejects_inland_wrong_facing_and_no_rod() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_rod(), 0);
        let mut w = coast();
        w.toggle_rod();
        w.facing = (0, -1);
        assert_eq!(w.fish_action(), FishAction::NoWater);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(w.fish_action(), FishAction::NoWater);
    }
    #[test]
    fn full_pockets_release_catch_without_overflow() {
        let mut w = coast();
        assert!(w.pockets.insert(super::super::pockets::Item::Fish, 19));
        w.toggle_rod();
        assert_eq!(w.fish_action(), FishAction::Cast);
        for _ in 0..200 {
            if w.fishing().status() == 2 {
                break;
            }
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action(), FishAction::FullReleased);
        assert_eq!(w.fish_caught(), 1);
        assert_eq!(w.pockets.fish(), 19);
    }

    #[test]
    fn evening_species_is_fixed_at_cast_and_shared_capacity() {
        let mut w = coast();
        w.toggle_rod();
        let dusk = CivilTime::new(2027, 1, 1, 18, 0).unwrap();
        let night = CivilTime::new(2027, 1, 1, 23, 0).unwrap();
        assert_eq!(w.fish_action_at(dusk), FishAction::Cast);
        while w.fishing().status() == 1 {
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action(), FishAction::MoonstripeLanded);
        assert_eq!(w.moonstripe_caught(), 1);
        assert_eq!(w.fish_caught(), 0);
        assert_eq!(w.pockets.moonstripe(), 1);
        assert_eq!(w.pockets.slot(1), Some((Item::Moonstripe, 1)));
        assert!(w.pockets.insert(Item::Fish, 18));
        assert_eq!(w.fish_action_at(night), FishAction::Cast);
        while w.fishing().status() == 1 {
            w.step(0, 0, false);
        }
        assert_eq!(w.fish_action(), FishAction::FullReleased);
        assert_eq!(w.moonstripe_caught(), 2);
        assert_eq!(w.pockets.moonstripe(), 1);
    }

    #[test]
    fn release_is_shore_scoped_and_preserves_discovery() {
        let mut w = World::new(42);
        assert_eq!(w.release_fish(0), 4);
        assert_eq!(w.release_fish(4), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.release_fish(5), 2);
        w.leave_cottage();
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        assert_eq!(w.release_fish(4), 3);
        assert_eq!(w.release_fish(5), 3);
        w.pockets.insert(Item::Fish, 1);
        w.pockets.insert(Item::Moonstripe, 1);
        w.fish_caught = 1;
        w.moonstripe_caught = 1;
        assert_eq!(w.release_fish(4), 1);
        assert_eq!(w.release_fish(5), 1);
        assert_eq!(w.fish_caught, 1);
        assert_eq!(w.moonstripe_caught, 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.pockets.fish(), 0);
        assert_eq!(w.pockets.moonstripe(), 0);
    }
}
