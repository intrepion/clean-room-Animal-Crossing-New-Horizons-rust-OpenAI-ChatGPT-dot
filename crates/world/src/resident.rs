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
/// A small original wall portrait is earned from twelve monotonic friendship points.
/// It is derived from existing saved friendship, so no new persistence fields are needed.
pub const MEMENTO_THRESHOLD: u16 = 12;
pub const MEMENTO_PALETTES: [[u32; 5]; 2] = [
    [0x8c6745, 0xb7d2bd, 0xf0e1c5, 0x638d86, 0xc98542],
    [0x795f72, 0xf1d0bd, 0xdca47b, 0x9879a3, 0x87a89a],
];
pub fn memento_color(resident: u32, part: u32) -> Option<u32> {
    MEMENTO_PALETTES
        .get(resident as usize)?
        .get(part as usize)
        .copied()
}
// Original lines, checked in as plain text and shared by every client.
const ALDER_DIALOGUE: [&str; 18] = [
    "Rain makes everything smell like cedar. I don't mind getting a little damp.",
    "The beach is so quiet in snowfall. Even the gulls seem to whisper.",
    "Morning! The early light on the water was worth getting up for.",
    "Oh, hello! I'm looking for a sunny spot for a tiny garden.",
    "The sky is turning peach. I think this is my favorite part of the day.",
    "Still out exploring? The waves seem louder at night.",
    "Looks like the rain is doing my watering for me. I'll put the kettle on instead.",
    "I found a little trail of footprints in the snow. Something was out before me.",
    "I checked the dawnbells first thing. It's lovely seeing a new bud.",
    "I took the long way round the island today. Found a sunny patch by the trees.",
    "I should head home soon, but I hate to miss the last of this light.",
    "I heard an owl a while ago. I hope it has better luck fishing than I do.",
    "The paths will be soft after this rain. Mind your shoes by the garden.",
    "I've been saving a few twigs for when the weather warms up.",
    "Fancy a stroll? There's hardly anyone out at this hour.",
    "I can never decide what to plant next. That's half the fun.",
    "The air smells of salt. Let's enjoy it before the sun disappears.",
    "There you are! I was just counting stars. Lost count somewhere around twenty.",
];
const MIRA_DIALOGUE: [&str; 18] = [
    "My notebook got a few raindrops on it. They make such funny marks on the page.",
    "Snow makes familiar paths look new. I'm glad I wore my scarf.",
    "Good morning! I'm trying to learn the names of the island birds.",
    "Hi, neighbor! I've been looking for a quiet place to sketch the dunes.",
    "The light on the grass is beautiful. I think I'll stay out another minute.",
    "I'm listening to the tide before I head home. Thanks for stopping by.",
    "I forgot my umbrella again. At least the paper in my bag is still dry.",
    "I keep trying to catch a snowflake on my sleeve long enough to draw it.",
    "The shore was almost empty this morning. I could hear the little birds in the reeds.",
    "I tried sketching a shell and got distracted watching a beetle instead.",
    "I need another page for all these sunset colors. One pencil isn't enough.",
    "I brought my notebook out, but I think I'll just listen for a while.",
    "I like how the wet stones pick up the color of the sky.",
    "It's cold enough that my pencil hand has turned into a mitten.",
    "I found a feather near the trees. Maybe I'll draw it when I get home.",
    "I've got a half-finished picture of the dunes. Want to see it sometime?",
    "The shadows are getting long. Even the grass looks taller.",
    "I thought I saw a moth in the lantern light. It was gone before I could look.",
];
/// Stable bounded catalog codes, with zero reserved for no conversation.
pub fn dialogue_text(resident: u32, code: u32) -> Option<&'static str> {
    let lines = match resident {
        1 => &ALDER_DIALOGUE,
        2 => &MIRA_DIALOGUE,
        _ => return None,
    };
    lines.get(code.checked_sub(1)? as usize).copied()
}
impl World {
    pub fn friendship_mementos(&self) -> u32 {
        u32::from(self.alder_friendship >= MEMENTO_THRESHOLD)
            | (u32::from(self.mira_friendship >= MEMENTO_THRESHOLD) << 1)
    }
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
        MIRA_SITES.contains(&(x, z))
            && self.pathable_tile(x, z)
            && !self.path_at(x, z)
            && self.fence_style_at(x, z + 1) == 0
    }
    /// Invite a second original resident after the cottage grows.
    pub fn invite_mira(&mut self) -> u32 {
        crate::improvements::purchase(self, 6)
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
    fn mira_gift_gate(&self) -> u32 {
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
        0
    }
    /// Read-only exact daily gift review, using the same ledger and gate as delivery.
    pub fn gift_preview(&self, resident: u32, kind: u32) -> u32 {
        let gate = match resident {
            1 => self.gift_gate(),
            2 => self.mira_gift_gate(),
            _ => return 0,
        };
        if gate != 0 {
            return gate;
        }
        let (held, disposed, found) = match kind {
            1 => (
                self.pockets.count(),
                self.shell_disposed(),
                self.shells_gathered,
            ),
            6 => (
                self.pockets.flowers(),
                u64::from(self.sold_flowers)
                    + u64::from(self.gifted_flowers)
                    + u64::from(self.flowers_planted),
                self.flowers_gathered,
            ),
            8 => (
                self.pockets.fruit(),
                self.fruit_disposed(),
                self.fruit_gathered,
            ),
            _ => return 6,
        };
        if disposed >= u64::from(found) || held == 0 {
            return 3;
        }
        1
    }
    /// Mira prefers sunpears; both neighbors have independent once-per-day gifts.
    pub fn gift_mira(&mut self, kind: u32) -> u32 {
        use super::pockets::Item;
        let review = self.gift_preview(2, kind);
        if review != 1 {
            return review;
        }
        let (item, weight) = match kind {
            1 => {
                self.gifted_shells += 1;
                (Item::Shell, 2)
            }
            6 => {
                self.gifted_flowers += 1;
                (Item::DawnBell, 3)
            }
            _ => {
                self.gifted_fruit += 1;
                (Item::Sunpear, 4)
            }
        };
        // The authoritative review checked this item in the same exclusive mutation.
        self.pockets.remove_material(item, 1);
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
        let review = self.gift_preview(1, 1);
        if review != 1 {
            return review;
        }
        self.pockets.remove_shell();
        self.gifted_shells += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 2).min(100);
        1
    }
    /// A sunpear and a shell compete for the same one-gift-per-day slot.
    pub fn gift_alder_fruit(&mut self) -> u32 {
        let review = self.gift_preview(1, 8);
        if review != 1 {
            return review;
        }
        self.pockets.remove_fruit();
        self.gifted_fruit += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 3).min(100);
        1
    }
    /// Gift a home-grown dawnbell without crediting the sale ledger.
    pub fn gift_alder_flower(&mut self) -> u32 {
        let review = self.gift_preview(1, 6);
        if review != 1 {
            return review;
        }
        self.pockets.remove_flower();
        self.gifted_flowers += 1;
        self.alder_gift_day = self.daily_key;
        self.alder_friendship = (self.alder_friendship + 4).min(100);
        1
    }
    /// Daily variants follow the adopted gameplay day, never a rewound clock.
    /// The six weather/time contexts remain the authoritative base selector.
    pub fn conversation_code(&self, time: CivilTime) -> u32 {
        let context = self.resident_line(time);
        if context == 0 || self.daily_key == 0 {
            return context;
        }
        context + 6 * (super::calendar::day_ordinal(self.daily_key) % 3)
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
    fn friendship_portraits_are_earned_by_actual_independent_daily_greetings() {
        let mut w = World::new(42);
        assert_eq!(w.friendship_mementos(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 20;
        w.shells_gathered = 20;
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert_eq!(w.invite_mira(), 1);
        let site = i32::from(w.mira_site()) - 1;
        let (mx, mz) = (site % SIZE, site / SIZE);
        for day in 1..=12 {
            w.refresh_day(CivilTime::new(2027, 1, day, 5, 0).unwrap());
            w.x = 18500;
            w.z = 15250;
            w.facing = (0, -1);
            assert_eq!(w.greet_alder(), 1);
            assert_eq!(w.greet_alder(), 2);
            assert_eq!(w.friendship_mementos(), if day == 12 { 1 } else { 0 });
            w.x = mx * TILE + 500;
            w.z = mz * TILE + 1250;
            assert_eq!(w.greet_mira(), 1);
            assert_eq!(w.greet_mira(), 2);
            assert_eq!(w.friendship_mementos(), if day == 12 { 3 } else { 0 });
        }
        assert_eq!(World::load(&w.save()).unwrap().friendship_mementos(), 3);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.friendship_mementos(), 3);
        for resident in 0..2 {
            for part in 0..5 {
                assert_eq!(
                    memento_color(resident, part),
                    Some(MEMENTO_PALETTES[resident as usize][part as usize])
                );
            }
        }
        assert_eq!(memento_color(2, 0), None);
        assert_eq!(memento_color(0, 5), None);
    }
    #[test]
    fn gift_review_matches_checked_commit_and_preserves_portable_state() {
        let fixtures = [
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex"),
            include_str!("../../../web/tests/fixtures/dw45-completed-twig.hex"),
            include_str!("../../../web/tests/fixtures/copperwake-shore.hex"),
        ];
        let mut ready = World::new(42);
        ready.refresh_day(CivilTime::new(2027, 7, 1, 12, 0).unwrap());
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| ready.cell(x, z).feature == crate::Feature::Shell)
            .unwrap();
        ready.x = x * 1000 + 500;
        ready.z = z * 1000 + 500;
        assert_eq!(ready.pickup(), crate::Pickup::Collected);
        ready.x = 18500;
        ready.z = 15250;
        ready.facing = (0, -1);
        assert_eq!(ready.greet_alder(), 1);
        assert_eq!(ready.gift_preview(1, 1), 1);
        for w in fixtures
            .into_iter()
            .map(|f| World::load_hex(f.trim()).unwrap())
            .chain([ready])
        {
            let baseline = w.save_hex();
            assert_eq!(w.gift_preview(0, 1), 0);
            for resident in [1, 2] {
                for kind in [1, 6, 8] {
                    let mut copy = w.clone();
                    let code = w.gift_preview(resident, kind);
                    let actual = match (resident, kind) {
                        (1, 1) => copy.gift_alder_shell(),
                        (1, 6) => copy.gift_alder_flower(),
                        (1, 8) => copy.gift_alder_fruit(),
                        _ => copy.gift_mira(kind),
                    };
                    assert_eq!(code, actual);
                    assert_eq!(w.save_hex(), baseline);
                    if code == 1 {
                        assert_eq!(copy.gift_preview(resident, kind), 2);
                        assert_eq!(copy.balance(), w.balance());
                    }
                }
            }
        }
    }
    #[test]
    fn original_banter_is_bounded_distinct_and_rotates_without_mutation() {
        use std::collections::BTreeSet;
        let mut unique = BTreeSet::new();
        for resident in [1, 2] {
            for code in 1..=18 {
                let text = dialogue_text(resident, code).unwrap();
                assert!(text.is_ascii());
                assert!((20..=128).contains(&text.len()));
                assert!(unique.insert(text));
            }
            assert_eq!(dialogue_text(resident, 0), None);
            assert_eq!(dialogue_text(resident, 19), None);
        }
        assert_eq!(dialogue_text(0, 1), None);
        let mut w = World::new(42);
        let t = CivilTime::new(2027, 7, 1, 12, 0).unwrap();
        assert_eq!(w.conversation_code(t), 0);
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.conversation_code(t), w.resident_line(t));
        let mut seen = BTreeSet::new();
        for day in 1..=3 {
            let t = CivilTime::new(2027, 7, day, 12, 0).unwrap();
            w.refresh_day(t);
            let before = w.save();
            let base = w.resident_line(t);
            let code = w.conversation_code(t);
            assert_eq!((code - 1) % 6 + 1, base);
            seen.insert((code - 1) / 6);
            assert_eq!(w.conversation_code(t), code);
            assert_eq!(w.save(), before);
        }
        assert_eq!(seen.len(), 3);
        let prior = CivilTime::new(2027, 7, 1, 12, 0).unwrap();
        let before = w.save();
        let variant = (w.conversation_code(prior) - 1) / 6;
        assert!(!w.refresh_day(prior));
        assert_eq!((w.conversation_code(prior) - 1) / 6, variant);
        assert_eq!(w.save(), before);
        assert_eq!(
            World::load(&before).unwrap().conversation_code(prior),
            w.conversation_code(prior)
        );
    }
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
