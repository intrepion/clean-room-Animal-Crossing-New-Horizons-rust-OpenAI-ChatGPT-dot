//! Rock harvesting: a shovel strike creates one loose stone, at most three per forward island day.
use super::{Feature, Pickup, SIZE, TILE, World, pockets::Item};
impl World {
    pub fn stones_gathered(&self) -> u32 {
        self.stones_gathered
    }
    fn rock_state(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.rock_states[(z * SIZE + x) as usize]
    }
    pub fn rock_hits(&self, x: i32, z: i32) -> u8 {
        self.rock_state(x, z) & 3
    }
    pub fn rock_drop(&self, x: i32, z: i32) -> bool {
        self.rock_state(x, z) & 4 != 0
    }
    fn rock_target(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        (self.cell(x, z).feature == Feature::Stone).then_some((z * SIZE + x) as usize)
    }
    /// 0 not facing rock, 10 strike, 11 pick drop up, 12 exhausted today.
    pub(super) fn rock_preview(&self) -> u32 {
        self.rock_target().map_or(0, |i| {
            let state = self.rock_states[i];
            if state & 4 != 0 {
                11
            } else if state & 3 == 3 {
                12
            } else {
                10
            }
        })
    }
    pub(super) fn hit_rock(&mut self) {
        let i = self.rock_target().expect("validated rock strike");
        self.rock_states[i] = (self.rock_states[i] + 1) | 4;
    }
    pub(super) fn pickup_rock(&mut self) -> Option<Pickup> {
        let (tx, tz) = (self.x.div_euclid(TILE), self.z.div_euclid(TILE));
        let mut best: Option<(i32, usize)> = None;
        for z in tz - 1..=tz + 1 {
            for x in tx - 1..=tx + 1 {
                if !self.rock_drop(x, z) {
                    continue;
                }
                let dx = x * TILE + TILE / 2 - self.x;
                let dz = z * TILE + TILE / 2 - self.z;
                let d = dx * dx + dz * dz;
                if d > 1250 * 1250 {
                    continue;
                }
                if best.is_none_or(|(prior, _)| d < prior) {
                    best = Some((d, (z * SIZE + x) as usize));
                }
            }
        }
        let (_, i) = best?;
        if self.stones_gathered == u32::MAX || !self.pockets.insert(Item::Stone, 1) {
            return Some(Pickup::Full);
        }
        self.stones_gathered += 1;
        self.rock_states[i] &= 3;
        Some(Pickup::CollectedStone)
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{calendar::CivilTime, crafting::Craft};
    pub(crate) fn beside_rock() -> (World, i32, i32) {
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_shovel(), Craft::Built);
        w.toggle_shovel();
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let candidates = (2..SIZE - 2)
            .flat_map(|z| (2..SIZE - 2).map(move |x| (x, z)))
            .filter(|&(x, z)| {
                w.cell(x, z).feature == Feature::Stone
                    && w.passable(x * TILE + 500, z * TILE + 1250)
            })
            .collect::<Vec<_>>();
        let &(x, z) = candidates.first().expect("fixture rock");
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        (w, x, z)
    }
    #[test]
    fn nearest_pending_stone_is_selected_with_bounded_reach() {
        let mut w = World::new(42);
        for (x, z) in [(15, 15), (16, 15), (17, 16)] {
            w.rock_states[(z * SIZE + x) as usize] = 5;
        }
        assert_eq!(w.pickup_rock(), Some(Pickup::CollectedStone));
        assert!(w.rock_drop(15, 15));
        assert!(!w.rock_drop(16, 15));
        assert!(w.rock_drop(17, 16));
        assert_eq!(w.pickup_rock(), Some(Pickup::CollectedStone));
        assert_eq!(w.pickup_rock(), None);
    }
    #[test]
    fn stone_strikes_limit_pickups_and_survive_reload() {
        let (mut w, x, z) = beside_rock();
        assert_eq!(w.rock_hits(-1, z), 0);
        assert!(!w.rock_drop(x, 32));
        assert_eq!(w.dig_preview(), 10);
        assert_eq!(w.context_hint(), 46);
        assert_eq!(w.dig_action(), 10);
        assert_eq!(w.rock_hits(x, z), 1);
        assert!(w.rock_drop(x, z));
        assert_eq!(w.dig_action(), 11);
        assert_eq!(w.context_hint(), 47);
        w.toggle_shovel();
        assert_eq!(w.context_hint(), 47);
        w.toggle_shovel();
        assert!(w.pockets.insert_shells(190));
        let full = w.clone();
        assert_eq!(w.pickup(), Pickup::Full);
        assert_eq!(w, full);
        for _ in 0..190 {
            w.pockets.remove_shell();
        }
        w.stones_gathered = u32::MAX;
        assert_eq!(w.pickup(), Pickup::Full);
        w.stones_gathered = 0;
        assert_eq!(w.pickup(), Pickup::CollectedStone);
        assert_eq!(w.stones_gathered(), 1);
        assert_eq!(w.pockets.stones(), 1);
        assert!(!w.rock_drop(x, z));
        assert_eq!(World::load(&w.save()).unwrap().stones_gathered(), 1);
        for _ in 0..2 {
            assert_eq!(w.dig_action(), 10);
            assert_eq!(w.pickup(), Pickup::CollectedStone);
        }
        assert_eq!(w.context_hint(), 48);
        assert_eq!(w.dig_action(), 12);
        assert_eq!(w.pockets.stones(), 3);
        assert_eq!(w.pockets.slot(1), Some((Item::Stone, 3)));
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.rock_hits(x, z), 0);
        assert_eq!(w.dig_action(), 10);
    }
}
