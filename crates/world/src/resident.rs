//! Original island resident and deterministic local-context dialogue selector.
use super::{
    Action, SIZE, TILE, World,
    calendar::{CivilTime, Phase},
    weather::Weather,
};
pub const ALDER_POSITION: (i32, i32) = (18, 14);
pub const MIRA_SITES: [(i32, i32); 12] = [
    (20, 14),
    (20, 15),
    (21, 14),
    (21, 15),
    (22, 14),
    (22, 15),
    (19, 13),
    (20, 13),
    (21, 13),
    (22, 13),
    (23, 14),
    (23, 15),
];
impl World {
    pub fn mira_site(&self) -> u16 {
        self.mira_site
    }
    pub fn mira_friendship(&self) -> u16 {
        self.mira_friendship
    }
    pub fn mira_at(&self, x: i32, z: i32) -> bool {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return false;
        }
        self.mira_site == (z * SIZE + x) as u16 + 1
    }
    pub fn resident_at(&self, x: i32, z: i32) -> u32 {
        if (x, z) == ALDER_POSITION {
            1
        } else if self.mira_at(x, z) {
            2
        } else {
            0
        }
    }
    pub fn facing_resident(&self) -> u32 {
        if self.room().is_some() {
            return 0;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        self.resident_at(x, z)
    }
    pub(super) fn mira_site_valid(&self, x: i32, z: i32) -> bool {
        MIRA_SITES.contains(&(x, z)) && self.pathable_tile(x, z) && !self.path_at(x, z)
    }
    /// Invite a second original resident after the cottage grows.
    pub fn invite_mira(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.mira_site != 0 {
            return 3;
        }
        if !self.cottage_expanded() {
            return 5;
        }
        let Some((x, z)) = MIRA_SITES
            .into_iter()
            .find(|&(x, z)| self.mira_site_valid(x, z))
        else {
            return 4;
        };
        self.mira_site = (z * SIZE + x) as u16 + 1;
        1
    }
    pub fn greet_mira(&mut self) -> u32 {
        if self.facing_resident() != 2 || self.daily_key == 0 {
            return 0;
        }
        if self.mira_chat_day == self.daily_key {
            return 2;
        }
        self.mira_chat_day = self.daily_key;
        if self.mira_friendship == 100 {
            return 3;
        }
        self.mira_friendship += 1;
        1
    }
    /// Mira prefers sunpears; both neighbors have independent once-per-day gifts.
    pub fn gift_mira(&mut self, kind: u32) -> u32 {
        use super::pockets::Item;
        if self.facing_resident() != 2
            || self.daily_key == 0
            || self.mira_chat_day != self.daily_key
        {
            return 4;
        }
        if self.mira_gift_day == self.daily_key {
            return 2;
        }
        if self.mira_friendship == 100 {
            return 5;
        }
        let (item, total, disposed, weight) = match kind {
            1 => (
                Item::Shell,
                u64::from(self.shells_gathered),
                u64::from(self.sold_shells) + u64::from(self.gifted_shells),
                2,
            ),
            6 => (
                Item::DawnBell,
                u64::from(self.flowers_gathered),
                u64::from(self.sold_flowers)
                    + u64::from(self.gifted_flowers)
                    + u64::from(self.flowers_planted),
                3,
            ),
            8 => (
                Item::Sunpear,
                u64::from(self.fruit_gathered),
                u64::from(self.sold_fruit)
                    + u64::from(self.gifted_fruit)
                    + u64::from(self.fruit_planted),
                4,
            ),
            _ => return 6,
        };
        if disposed >= total || !self.pockets.remove_material(item, 1) {
            return 3;
        }
        if kind == 1 {
            self.gifted_shells += 1;
        } else if kind == 6 {
            self.gifted_flowers += 1;
        } else {
            self.gifted_fruit += 1;
        }
        self.mira_gift_day = self.daily_key;
        self.mira_friendship = (self.mira_friendship + weight).min(100);
        1
    }
    pub fn alder_friendship(&self) -> u16 {
        self.alder_friendship
    }
    /// First greeting per local gameplay day earns one point; time rollback cannot duplicate it.
    pub fn greet_alder(&mut self) -> u32 {
        if self.facing_resident() != 1 || self.daily_key == 0 {
            return 0;
        }
        if self.alder_chat_day == self.daily_key {
            return 2;
        }
        self.alder_chat_day = self.daily_key;
        if self.alder_friendship == 100 {
            return 3;
        }
        self.alder_friendship += 1;
        1
    }
    /// One consensual shell gift after greeting, per gameplay day.
    /// 1=accepted, 2=already donated, 3=none, 4=not greeting/nearby, 5=max friendship.
    fn gift_gate(&self) -> u32 {
        if self.facing_resident() != 1
            || self.daily_key == 0
            || self.alder_chat_day != self.daily_key
        {
            return 4;
        }
        if self.alder_gift_day == self.daily_key {
            return 2;
        }
        if self.alder_friendship == 100 {
            return 5;
        }
        0
    }
    pub fn gift_alder_shell(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_shells) + u64::from(self.gifted_shells)
            >= u64::from(self.shells_gathered)
            || !self.pockets.remove_shell()
        {
            return 3;
        }
        self.gifted_shells += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 2).min(100);
        1
    }
    /// A sunpear and a shell compete for the same one-gift-per-day slot.
    pub fn gift_alder_fruit(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_fruit) + u64::from(self.gifted_fruit) + u64::from(self.fruit_planted)
            >= u64::from(self.fruit_gathered)
            || !self.pockets.remove_fruit()
        {
            return 3;
        }
        self.gifted_fruit += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 3).min(100);
        1
    }
    /// Gift a home-grown dawnbell without crediting the sale ledger.
    pub fn gift_alder_flower(&mut self) -> u32 {
        let gate = self.gift_gate();
        if gate != 0 {
            return gate;
        }
        if u64::from(self.sold_flowers)
            + u64::from(self.gifted_flowers)
            + u64::from(self.flowers_planted)
            >= u64::from(self.flowers_gathered)
            || self.pockets.flowers() == 0
        {
            return 3;
        }
        self.pockets.remove_flower();
        self.gifted_flowers += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 4).min(100);
        1
    }
    /// 0 is unavailable (not facing the resident); 1–6 select original dialogue.
    pub fn resident_line(&self, time: CivilTime) -> u32 {
        if self.interact() != Action::Resident {
            return 0;
        }
        match self.weather(time) {
            Weather::Rain => 1,
            Weather::Snow => 2,
            _ => match time.phase() {
                Phase::Dawn => 3,
                Phase::Day => 4,
                Phase::Dusk => 5,
                Phase::Night => 6,
            },
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_is_adjacent_and_context_appropriate() {
        let mut w = World::new(42);
        let time = CivilTime::default_epoch();
        assert_eq!(w.resident_line(time), 0);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.interact(), Action::Resident);
        let mut seen = [false; 7];
        for m in [1, 7] {
            for d in 1..=28 {
                for h in (0..24).step_by(3) {
                    let t = CivilTime::new(2027, m, d, h, 0).unwrap();
                    let line = w.resident_line(t);
                    seen[line as usize] = true;
                    if w.weather(t) == Weather::Snow {
                        assert_eq!(line, 2);
                    }
                }
            }
        }
        assert!(seen[1..].iter().all(|x| *x));
    }
    #[test]
    fn friendship_once_per_gameplay_day_and_save() {
        let mut w = World::new(42);
        assert_eq!(w.greet_alder(), 0);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.greet_alder(), 0);
        let t = |d, h| CivilTime::new(2027, 1, d, h, 0).unwrap();
        w.refresh_day(t(1, 5));
        assert_eq!(w.greet_alder(), 1);
        assert_eq!(w.greet_alder(), 2);
        w.refresh_day(t(2, 4));
        assert_eq!(w.greet_alder(), 2);
        w.refresh_day(t(2, 5));
        assert_eq!(w.greet_alder(), 1);
        assert_eq!(w.alder_friendship(), 2);
        w.refresh_day(t(1, 5));
        assert_eq!(w.greet_alder(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.alder_friendship = 100;
        w.refresh_day(t(3, 5));
        assert_eq!(w.greet_alder(), 3);
        assert_eq!(w.alder_friendship(), 100);
    }
    #[test]
    fn explicit_daily_gift_consumes_shell_preserves_coins() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_shell(), 4);
        let t = |d| CivilTime::new(2027, 1, d, 5, 0).unwrap();
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.gift_alder_shell(), 4);
        w.refresh_day(t(1));
        assert_eq!(w.gift_alder_shell(), 4);
        w.greet_alder();
        assert_eq!(w.gift_alder_shell(), 3);
        let (x, z) = (0..crate::SIZE)
            .flat_map(|x| (0..crate::SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == crate::Feature::Shell)
            .unwrap();
        w.x = x * 1000 + 500;
        w.z = z * 1000 + 500;
        w.pickup();
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.gift_alder_shell(), 1);
        assert_eq!(w.alder_friendship(), 3);
        assert_eq!(w.pockets.count(), 0);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_shell(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(t(2));
        w.greet_alder();
        w.alder_friendship = 100;
        assert_eq!(w.gift_alder_shell(), 5);
        w.alder_friendship = 4;
        w.shells_gathered += 1;
        assert_eq!(w.gift_alder_shell(), 3);
    }

    #[test]
    fn flower_gift_requires_a_real_harvest_and_shares_daily_limit() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_flower(), 4);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.greet_alder();
        assert_eq!(w.gift_alder_flower(), 3);
        w.flowers_gathered = 1;
        assert_eq!(w.gift_alder_flower(), 3);
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.gift_alder_flower(), 1);
        assert_eq!(w.alder_friendship(), 5);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.x = 13500;
        w.z = 14250;
        assert_eq!(w.sell_flower(), crate::economy::Sale::Empty);
    }

    #[test]
    fn fruit_gift_competes_with_shell_and_keeps_coins() {
        let mut w = World::new(42);
        assert_eq!(w.gift_alder_fruit(), 4);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.greet_alder();
        assert_eq!(w.gift_alder_fruit(), 3);
        w.fruit_gathered = 1;
        assert_eq!(w.gift_alder_fruit(), 3);
        w.pockets.insert(crate::pockets::Item::Sunpear, 1);
        assert_eq!(w.gift_alder_fruit(), 1);
        assert_eq!(w.alder_friendship(), 4);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.gift_alder_shell(), 2);
        assert_eq!(w.gift_alder_fruit(), 2);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn independent_neighbor_invitation_and_daily_friendship() {
        let mut w = World::new(42);
        assert_eq!(w.invite_mira(), 2);
        assert_eq!(w.greet_mira(), 0);
        assert!(!w.mira_at(-1, 0));
        assert!(!w.mira_at(0, 32));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.invite_mira(), 5);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        for (x, z) in MIRA_SITES {
            w.holes[(z * SIZE + x) as usize] = true;
        }
        assert_eq!(w.invite_mira(), 4);
        w.holes.fill(false);
        let (x, z) = MIRA_SITES
            .into_iter()
            .find(|&(x, z)| w.mira_site_valid(x, z))
            .unwrap();
        w.paths[(z * SIZE + x) as usize] = 1;
        assert!(!w.mira_site_valid(x, z));
        w.paths.fill(0);
        assert_eq!(w.invite_mira(), 1);
        assert_eq!(w.invite_mira(), 3);
        assert_eq!(w.mira_site(), (z * SIZE + x) as u16 + 1);
        assert_eq!(w.resident_at(x, z), 2);
        assert_eq!(w.cell(x, z).feature, crate::Feature::Resident);
        assert!(!w.diggable_tile(x, z));
        assert!(w.enter_cottage());
        assert_eq!(w.facing_resident(), 0);
        assert!(w.leave_cottage());
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        assert_eq!(w.greet_mira(), 0);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.context_hint(), 45);
        assert_eq!(w.greet_mira(), 1);
        assert_eq!(w.greet_mira(), 2);
        assert_eq!(w.greet_alder(), 0);
        assert_eq!(w.gift_alder_shell(), 4);
        assert_eq!(w.alder_friendship(), 0);
        assert_eq!(w.mira_friendship(), 1);
        assert_eq!(World::load(&w.save()).unwrap(), w);
        w.mira_friendship = 100;
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.greet_mira(), 3);
    }
    #[test]
    fn separate_daily_neighbor_gifts_share_real_item_ledger() {
        use crate::pockets::Item;
        let mut w = World::new(42);
        assert_eq!(w.gift_mira(1), 4);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        assert_eq!(w.invite_mira(), 1);
        let tile = i32::from(w.mira_site()) - 1;
        let (x, z) = (tile % SIZE, tile / SIZE);
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        assert_eq!(w.gift_mira(1), 4);
        let t = |day| CivilTime::new(2027, 1, day, 5, 0).unwrap();
        w.refresh_day(t(1));
        assert_eq!(w.gift_mira(1), 4);
        assert_eq!(w.greet_mira(), 1);
        assert_eq!(w.gift_mira(99), 6);
        assert_eq!(w.gift_mira(1), 3);
        w.shells_gathered += 1;
        assert_eq!(w.gift_mira(1), 3);
        w.shells_gathered += 1;
        assert!(w.pockets.insert(Item::Shell, 2));
        assert_eq!(w.gift_mira(1), 1);
        assert_eq!(w.gift_mira(1), 2);
        assert_eq!(w.mira_friendship(), 3);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.greet_alder(), 1);
        assert_eq!(w.gift_alder_shell(), 1);
        assert_eq!(w.alder_friendship(), 3);
        assert_eq!(w.pockets.count(), 0);
        assert_eq!(w.balance(), 20);
        w.x = x * TILE + 500;
        w.z = z * TILE + 1250;
        w.facing = (0, -1);
        w.refresh_day(t(2));
        w.greet_mira();
        assert_eq!(w.gift_mira(8), 3);
        w.fruit_gathered = 1;
        assert!(w.pockets.insert(Item::Sunpear, 1));
        assert_eq!(w.gift_mira(8), 1);
        assert_eq!(w.mira_friendship(), 8);
        w.refresh_day(t(3));
        w.greet_mira();
        w.flowers_gathered = 1;
        assert!(w.pockets.insert(Item::DawnBell, 1));
        assert_eq!(w.gift_mira(6), 1);
        assert_eq!(w.mira_friendship(), 12);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(t(4));
        w.greet_mira();
        w.mira_friendship = 100;
        assert_eq!(w.gift_mira(1), 5);
    }
}
