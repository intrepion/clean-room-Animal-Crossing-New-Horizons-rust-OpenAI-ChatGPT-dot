//! Read-only contextual control hints used by keyboard, touch, and controller frontends.
//! The codes deliberately depend on the same facing footprint and scene state as actions.
use super::{Action, TILE, World};
impl World {
    pub fn context_hint(&self) -> u32 {
        if let Some(room) = self.room() {
            if room.resting {
                return 14;
            }
            if room.at_door(self.room_layout()) {
                return 12;
            }
            let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
            let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
            return match self.cottage_furniture(x, z) {
                1 | 5 => 13,
                2 => {
                    if self.collection_mask() != 0 {
                        33
                    } else {
                        15
                    }
                }
                3 => 44,
                _ => 16,
            };
        }
        if self.bench_resting() {
            return 43;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if self.path_mode() {
            return match self.path_preview() {
                1 => 38,
                2 => 39,
                4 => 41,
                _ => 40,
            };
        }
        if self.axe_equipped() {
            return match self.wood_preview() {
                1 => 49,
                2 => 50,
                3 => 51,
                _ => 52,
            };
        }
        if self.net_equipped() {
            return match self.insect_kind(x, z) {
                1 => 30,
                2 => 32,
                _ => 31,
            };
        }
        if self.shovel_equipped() {
            return match self.dig_preview() {
                1 => 25,
                2 => 26,
                4 => 28,
                6 => 35,
                8 => 36,
                9 => 37,
                10 => 46,
                11 => 47,
                12 => 48,
                13 => 54,
                14 => 55,
                15 => 56,
                _ => 27,
            };
        }
        if self.can_equipped() {
            return if self.garden_at(x, z) != 0 { 20 } else { 21 };
        }
        if self.equipped() {
            return match self.fishing().status() {
                1 => 18,
                2 => 19,
                _ => {
                    if self.shore_target().is_some() {
                        17
                    } else {
                        24
                    }
                }
            };
        }
        if self.facing_lantern() {
            return 53;
        }
        if self.facing_bench() {
            return 42;
        }
        if self.can_kick_hole() {
            return 29;
        }
        match self.interact() {
            Action::Nothing => 0,
            Action::LooseShell | Action::LooseTwig => 1,
            Action::Tree => match self.fruit_status(x, z) {
                1 => 22,
                3 => 23,
                _ => 2 + self.tree_drop(x, z),
            },
            Action::Stone => {
                if self.rock_drop(x, z) {
                    47
                } else {
                    5
                }
            }
            Action::House => 6,
            Action::Resident => {
                if self.facing_resident() == 2 {
                    45
                } else {
                    7
                }
            }
            Action::Garden => 7 + self.garden_at(x, z),
            Action::Sapling => 34,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feature, SIZE, fishing::Fishing, garden::Plot, pockets::Item, room::Room};
    #[test]
    fn hint_matches_actual_facing_and_tool_state_without_mutation() {
        let mut w = World::new(42);
        assert_eq!(w.context_hint(), 0);
        for (feature, hint) in [
            (Feature::Shell, 1),
            (Feature::Twig, 1),
            (Feature::Tree, 2),
            (Feature::Stone, 5),
            (Feature::House, 6),
            (Feature::Resident, 7),
            (Feature::Garden, 8),
        ] {
            let (x, z) = (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .find(|&(x, z)| {
                    w.cell(x, z).feature == feature
                        && (feature != Feature::Tree || !w.fruit_tree(x, z))
                })
                .unwrap();
            w.x = x * TILE + 500;
            w.z = z * TILE - 250;
            w.facing = (0, 1);
            let before = w.clone();
            assert_eq!(w.context_hint(), hint);
            assert_eq!(w, before);
            if feature == Feature::Tree {
                let i = (z * SIZE + x) as usize;
                w.tree_drops[i] = 1;
                assert_eq!(w.context_hint(), 3);
                w.tree_drops[i] = 2;
                assert_eq!(w.context_hint(), 4);
            }
        }
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        for (stage, hint) in [(Plot::Sprout, 9), (Plot::Watered, 10), (Plot::Bloom, 11)] {
            w.garden[0] = stage;
            assert_eq!(w.context_hint(), hint);
        }
        w.can_equipped = true;
        assert_eq!(w.context_hint(), 20);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(w.context_hint(), 21);
        w.can_equipped = false;
        w.rod_equipped = true;
        assert_eq!(w.context_hint(), 24);
        w.x = 16500;
        w.z = 29500;
        w.facing = (0, 1);
        assert_eq!(w.context_hint(), 17);
        w.facing = (0, -1);
        assert_eq!(w.context_hint(), 24);
        w.fishing = Fishing::Waiting {
            x: 0,
            z: 0,
            bite: 1,
            species: Item::Fish,
        };
        assert_eq!(w.context_hint(), 18);
        w.fishing = Fishing::Bite {
            x: 0,
            z: 0,
            deadline: 1,
            species: Item::Fish,
        };
        assert_eq!(w.context_hint(), 19);
        w.rod_equipped = false;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.context_hint(), 12);
        w.room = Some(Room {
            x: 500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.context_hint(), 13);
        w.use_furniture();
        assert_eq!(w.context_hint(), 14);
        w.room = Some(Room {
            x: 5500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.context_hint(), 15);
        w.room = Some(Room {
            x: 3000,
            z: 2500,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.context_hint(), 16);
    }

    #[test]
    fn fruit_hint_distinguishes_ripe_and_waiting_drop() {
        let mut w = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.fruit_tree(x, z))
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        assert_eq!(w.context_hint(), 22);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.shake_tree();
        assert_eq!(w.context_hint(), 23);
    }
}
