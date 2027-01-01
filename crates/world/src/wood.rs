//! An original non-felling stone axe and renewable timber drops.
use super::{Feature, Pickup, SIZE, TILE, World, pockets::Item};
impl World {
    pub fn axe_equipped(&self) -> bool {
        self.axe_equipped
    }
    pub fn toggle_axe(&mut self) -> u32 {
        if self.room().is_some() || !self.has_axe() {
            return 0;
        }
        self.stand_bench();
        self.axe_equipped = !self.axe_equipped;
        self.rod_equipped = false;
        self.net_equipped = false;
        self.can_equipped = false;
        self.shovel_equipped = false;
        self.path_mode = false;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.axe_equipped { 1 } else { 2 }
    }
    pub fn wood_gathered(&self) -> u32 {
        self.wood_gathered
    }
    fn wood_state(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.wood_states[(z * SIZE + x) as usize]
    }
    pub fn wood_drop(&self, x: i32, z: i32) -> bool {
        self.wood_state(x, z) & 4 != 0
    }
    fn wood_target(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        (self.cell(x, z).feature == Feature::Tree).then_some((z * SIZE + x) as usize)
    }
    pub fn wood_preview(&self) -> u32 {
        if !self.axe_equipped || self.daily_key == 0 {
            return 0;
        }
        self.wood_target().map_or(4, |i| {
            let s = self.wood_states[i];
            if s & 4 != 0 {
                2
            } else if s & 3 == 3 {
                3
            } else {
                1
            }
        })
    }
    pub fn wood_action(&mut self) -> u32 {
        let result = self.wood_preview();
        if result == 1 {
            let i = self.wood_target().expect("validated wood strike");
            self.wood_states[i] = (self.wood_states[i] + 1) | 4;
        }
        result
    }
    pub(super) fn pickup_wood(&mut self) -> Option<Pickup> {
        let (tx, tz) = (self.x.div_euclid(TILE), self.z.div_euclid(TILE));
        let mut best: Option<(i32, usize)> = None;
        for z in tz - 1..=tz + 1 {
            for x in tx - 1..=tx + 1 {
                if !self.wood_drop(x, z) {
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
        if self.wood_gathered == u32::MAX || !self.pockets.insert(Item::Wood, 1) {
            return Some(Pickup::Full);
        }
        self.wood_gathered += 1;
        self.wood_states[i] &= 3;
        Some(Pickup::CollectedWood)
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{calendar::CivilTime, crafting::Craft};
    pub(crate) fn with_axe() -> World {
        let (mut w, _, _) = crate::rocks::tests::beside_rock();
        for _ in 0..2 {
            assert_eq!(w.dig_action(), 10);
            assert_eq!(w.pickup(), Pickup::CollectedStone);
        }
        w.toggle_shovel();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.tree_twigs_gathered = 3;
        assert!(w.pockets.insert(Item::Twig, 3));
        assert_eq!(w.craft_axe(), Craft::Built);
        w
    }
    #[test]
    fn axe_recipe_is_atomic_and_wood_renewable() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_axe(), 0);
        assert_eq!(w.wood_action(), 0);
        assert_eq!(w.craft_axe(), Craft::NotAtWorkbench);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_axe(), Craft::MissingMaterials);
        assert!(w.pockets.insert(Item::Twig, 4));
        assert_eq!(w.craft_axe(), Craft::MissingMaterials);
        assert!(w.pockets.insert(Item::Stone, 3));
        assert!(w.pockets.insert(Item::Fish, 18));
        assert_eq!(w.craft_axe(), Craft::PocketsFull);
        let mut w = with_axe();
        assert_eq!(w.craft_axe(), Craft::AlreadyOwned);
        assert!(w.pockets.axe_proposal(3, 2).is_none());
        assert_eq!(w.pockets.twigs(), 0);
        assert_eq!(w.pockets.stones(), 0);
        assert_eq!(w.pockets.slot(1), Some((Item::Axe, 1)));
        assert_eq!(w.pockets.slot(0), Some((Item::Shovel, 1)));
        assert!(w.enter_cottage());
        assert_eq!(w.toggle_axe(), 0);
        assert!(w.leave_cottage());
        assert_eq!(w.cycle_tool(-1), 5);
        assert_eq!(w.active_tool(), 5);
        let day = w.daily_key;
        w.daily_key = 0;
        assert_eq!(w.wood_action(), 0);
        w.daily_key = day;
        assert!(!w.enter_cottage());
        assert_eq!(w.wood_preview(), 4);
        assert_eq!(w.context_hint(), 52);
        let candidates = (2..SIZE - 2)
            .flat_map(|z| (2..SIZE - 2).map(move |x| (x, z)))
            .filter(|&(x, z)| {
                w.cell(x, z).feature == Feature::Tree && w.passable(x * TILE + 500, z * TILE + 1250)
            })
            .collect::<Vec<_>>();
        let &(x, z) = candidates.first().unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        assert_eq!(w.context_hint(), 49);
        assert_eq!(w.wood_action(), 1);
        assert!(w.wood_drop(x, z));
        assert_eq!(w.context_hint(), 50);
        assert_eq!(w.wood_action(), 2);
        assert!(w.pockets.insert_shells(180));
        assert_eq!(w.pickup(), Pickup::Full);
        for _ in 0..180 {
            w.pockets.remove_shell();
        }
        w.wood_gathered = u32::MAX;
        assert_eq!(w.pickup(), Pickup::Full);
        w.wood_gathered = 0;
        assert_eq!(w.pickup(), Pickup::CollectedWood);
        for _ in 0..2 {
            assert_eq!(w.wood_action(), 1);
            assert_eq!(w.pickup(), Pickup::CollectedWood);
        }
        assert_eq!(w.wood_action(), 3);
        assert_eq!(w.context_hint(), 51);
        assert_eq!(w.wood_gathered(), 3);
        assert_eq!(w.pockets.wood(), 3);
        assert_eq!(w.pockets.slot(2), Some((Item::Wood, 3)));
        assert!(!w.wood_drop(-1, z));
        assert!(!w.wood_drop(x, 32));
        assert_eq!(World::load(&w.save()).unwrap().pockets.wood(), 3);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.wood_action(), 1);
        assert_eq!(w.toggle_axe(), 2);
        assert_eq!(w.toggle_axe(), 1);
        w.toggle_shovel();
        assert!(!w.axe_equipped());
    }
    #[test]
    fn nearest_wood_drop() {
        let mut w = World::new(42);
        for (x, z) in [(15, 15), (16, 15), (17, 16)] {
            w.wood_states[(z * SIZE + x) as usize] = 5;
        }
        assert_eq!(w.pickup_wood(), Some(Pickup::CollectedWood));
        assert!(w.wood_drop(15, 15));
        assert!(!w.wood_drop(16, 15));
        assert_eq!(w.pickup_wood(), Some(Pickup::CollectedWood));
        assert_eq!(w.pickup_wood(), None);
    }
}
