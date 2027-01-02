//! Platform-neutral island simulation. One unit is one millimetre of game space.
pub const TILE: i32 = 1000;
pub const SIZE: i32 = 32;
pub const TICKS_PER_SECOND: u32 = 60;
pub const WALK: i32 = 60;
pub const RUN: i32 = 100;
pub mod achievements;
pub mod appearance;
pub mod calendar;
pub mod catch_day;
pub mod context;
pub mod crafting;
pub mod daily_care;
pub mod digging;
pub mod economy;
pub mod errands;
pub mod events;
pub mod fence;
pub mod fishing;
pub mod fruit;
pub mod furniture;
pub mod garden;
pub mod improvements;
pub mod insects;
pub mod island_review;
pub mod mail;
pub mod market;
pub mod orchard;
pub mod paths;
pub mod pier;
pub mod pockets;
pub mod resident;
pub mod rocks;
pub mod room;
pub mod save;
pub mod storage;
pub mod trail;
pub mod tree;
pub mod weather;
pub mod wildlife;
pub mod wood;
use pockets::Item;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Ground {
    Sea = 0,
    Sand = 1,
    Grass = 2,
    Pier = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Feature {
    Empty = 0,
    Tree = 1,
    Stone = 2,
    Shell = 3,
    House = 4,
    Twig = 5,
    Resident = 6,
    Garden = 7,
    Sapling = 8,
    Bench = 9,
    Lantern = 10,
    Fence = 11,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ground: Ground,
    pub feature: Feature,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pickup {
    Nothing,
    Collected,
    CollectedTwig,
    CollectedFlower,
    CollectedFruit,
    CollectedBench,
    CollectedStone,
    CollectedWood,
    CollectedLantern,
    Full,
}
impl Pickup {
    /// Stable input feedback codes shared by browser and native clients.
    pub const fn code(self) -> u32 {
        match self {
            Self::Nothing => 0,
            Self::Collected => 1,
            Self::Full => 2,
            Self::CollectedTwig => 3,
            Self::CollectedFlower => 4,
            Self::CollectedFruit => 5,
            Self::CollectedBench => 6,
            Self::CollectedStone => 7,
            Self::CollectedWood => 8,
            Self::CollectedLantern => 9,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    LooseShell,
    LooseTwig,
    Resident,
    Garden,
    Tree,
    Stone,
    House,
    Sapling,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    pub x: i32,
    pub z: i32,
    pub facing: (i32, i32),
    pub tick: u64,
    pub pockets: pockets::Pockets,
    rod_equipped: bool,
    can_equipped: bool,
    shovel_equipped: bool,
    net_equipped: bool,
    axe_equipped: bool,
    net_aiming: bool,
    insect_captured: [bool; (SIZE * SIZE) as usize],
    insect_fled: [bool; (SIZE * SIZE) as usize],
    insect_fled_count: u16,
    insects_caught: u32,
    moths_caught: u32,
    moths_sold: u32,
    moths_released: u32,
    moth_donated: bool,
    insects_sold: u32,
    insects_released: u32,
    insect_donated: bool,
    holes: [bool; (SIZE * SIZE) as usize],
    excavated: [bool; (SIZE * SIZE) as usize],
    rock_states: [u8; (SIZE * SIZE) as usize],
    wood_states: [u8; (SIZE * SIZE) as usize],
    wood_gathered: u32,
    wood_sold: u32,
    stones_gathered: u32,
    stones_sold: u32,
    fossils_gathered: u32,
    fossils_sold: u32,
    fossil_donated: bool,
    room: Option<room::Room>,
    cottage_layout: u8,
    cottage_expanded: bool,
    room_decor: u8,
    roof_finish: u8,
    woven_rug: u8,
    rug_pose: u8,
    side_table: u8,
    window_seat: u8,
    home_storage: [u16; 12],
    storage_expanded: bool,
    fishing: fishing::Fishing,
    fish_caught: u32,
    fish_donations: u8,
    moonstripe_caught: u32,
    copperwake_caught: u32,
    copperwake_sold: u32,
    copperwake_donated: bool,
    sold_moonstripe: u32,
    sold_shells: u32,
    shells_gathered: u32,
    daily_key: u32,
    market: market::Ledger,
    care: daily_care::Ledger,
    mail: [mail::Postcard; mail::CAPACITY],
    trail: trail::Ledger,
    alder_friendship: u16,
    mira_site: u16,
    mira_friendship: u16,
    mira_chat_day: u32,
    mira_gift_day: u32,
    mira_errand_accepted: u32,
    mira_errand_completed: u32,
    mira_errands: u32,
    mira_twig_errands: u32,
    mira_stone_errands: u32,
    mira_wood_errands: u32,
    mira_errand_kind: u8,
    alder_chat_day: u32,
    alder_gift_day: u32,
    gifted_shells: u32,
    sold_fish: u32,
    seed: u32,
    garden: [garden::Plot; 4],
    custom_garden: [u8; (SIZE * SIZE) as usize],
    cultivars: [u8; (SIZE * SIZE) as usize],
    hybrid_unlocks: u8,
    flowers_planted: u32,
    beds_removed: u32,
    fence_owned: bool,
    fences: [u16; fence::CAPACITY],
    fence_cache: [u8; fence::INDEX_BYTES],
    bench_location: u16,
    lantern_location: u16,
    lantern_lit: bool,
    milestone_claims: u16,
    wardrobe: u8,
    appearance: u16,
    bench_orientation: u8,
    bench_resting: bool,
    north_pier: bool,
    catch_day: catch_day::Ledger,
    path_permit: bool,
    path_mode: bool,
    paths: [u8; (SIZE * SIZE) as usize],
    path_material: u8,
    flowers_gathered: u32,
    tree_twigs_gathered: u32,
    fruit_gathered: u32,
    fruit_eaten: u32,
    mature_transplants: u32,
    fruit_planted: u32,
    orchard: [u8; (SIZE * SIZE) as usize],
    sold_fruit: u32,
    gifted_fruit: u32,
    fruit_states: [u8; (SIZE * SIZE) as usize],
    tree_drops: [u8; (SIZE * SIZE) as usize],
    sold_flowers: u32,
    gifted_flowers: u32,
    harvested: [bool; (SIZE * SIZE) as usize],
}
impl World {
    pub fn new(seed: u32) -> Self {
        Self {
            x: 16 * TILE + TILE / 2,
            z: 16 * TILE + TILE / 2,
            facing: (0, 1),
            tick: 0,
            pockets: pockets::Pockets::default(),
            rod_equipped: false,
            can_equipped: false,
            shovel_equipped: false,
            net_equipped: false,
            axe_equipped: false,
            net_aiming: false,
            insect_captured: [false; (SIZE * SIZE) as usize],
            insect_fled: [false; (SIZE * SIZE) as usize],
            insect_fled_count: 0,
            insects_caught: 0,
            moths_caught: 0,
            moths_sold: 0,
            moths_released: 0,
            moth_donated: false,
            insects_sold: 0,
            insects_released: 0,
            insect_donated: false,
            holes: [false; (SIZE * SIZE) as usize],
            excavated: [false; (SIZE * SIZE) as usize],
            rock_states: [0; (SIZE * SIZE) as usize],
            wood_states: [0; (SIZE * SIZE) as usize],
            wood_gathered: 0,
            wood_sold: 0,
            stones_gathered: 0,
            stones_sold: 0,
            fossils_gathered: 0,
            fossils_sold: 0,
            fossil_donated: false,
            room: None,
            cottage_layout: 0,
            cottage_expanded: false,
            room_decor: 0,
            roof_finish: 0,
            woven_rug: 0,
            rug_pose: 0,
            side_table: 0,
            window_seat: 0,
            home_storage: [0; 12],
            storage_expanded: false,
            fishing: fishing::Fishing::Idle,
            fish_caught: 0,
            fish_donations: 0,
            moonstripe_caught: 0,
            copperwake_caught: 0,
            copperwake_sold: 0,
            copperwake_donated: false,
            sold_moonstripe: 0,
            sold_shells: 0,
            shells_gathered: 0,
            daily_key: 0,
            market: market::Ledger::default(),
            care: daily_care::Ledger::default(),
            mail: [mail::Postcard::default(); mail::CAPACITY],
            trail: trail::Ledger::default(),
            alder_friendship: 0,
            mira_site: 0,
            mira_friendship: 0,
            mira_chat_day: 0,
            mira_gift_day: 0,
            mira_errand_accepted: 0,
            mira_errand_completed: 0,
            mira_errands: 0,
            mira_twig_errands: 0,
            mira_stone_errands: 0,
            mira_wood_errands: 0,
            mira_errand_kind: 0,
            alder_chat_day: 0,
            alder_gift_day: 0,
            gifted_shells: 0,
            sold_fish: 0,
            seed,
            garden: [garden::Plot::Empty; 4],
            custom_garden: [0; (SIZE * SIZE) as usize],
            cultivars: [0; (SIZE * SIZE) as usize],
            hybrid_unlocks: 0,
            flowers_planted: 0,
            beds_removed: 0,
            fence_owned: false,
            fences: [0; fence::CAPACITY],
            fence_cache: [0; fence::INDEX_BYTES],
            bench_location: 0,
            lantern_location: 0,
            lantern_lit: false,
            milestone_claims: 0,
            wardrobe: 0,
            appearance: 0,
            bench_orientation: 0,
            bench_resting: false,
            north_pier: false,
            catch_day: catch_day::Ledger::default(),
            path_permit: false,
            path_mode: false,
            paths: [0; (SIZE * SIZE) as usize],
            path_material: 1,
            flowers_gathered: 0,
            tree_twigs_gathered: 0,
            fruit_gathered: 0,
            fruit_eaten: 0,
            mature_transplants: 0,
            fruit_planted: 0,
            orchard: [0; (SIZE * SIZE) as usize],
            sold_fruit: 0,
            gifted_fruit: 0,
            fruit_states: [0; (SIZE * SIZE) as usize],
            tree_drops: [0; (SIZE * SIZE) as usize],
            sold_flowers: 0,
            gifted_flowers: 0,
            harvested: [false; (SIZE * SIZE) as usize],
        }
    }
    pub fn daily_key(&self) -> u32 {
        self.daily_key
    }
    pub fn shells_gathered(&self) -> u32 {
        self.shells_gathered
    }
    /// Adopt an initial day without re-spawning existing legacy collections.
    /// Future forward days clear only the daily shore bitmap, never lifetime inventory or sales.
    pub fn refresh_day(&mut self, time: calendar::CivilTime) -> bool {
        let day = time.gameplay_day();
        if day <= self.daily_key {
            return false;
        }
        if self.daily_key != 0 {
            let elapsed = calendar::day_ordinal(day) - calendar::day_ordinal(self.daily_key);
            self.advance_fruit(elapsed);
            self.advance_orchard(elapsed);
            for i in 0..self.harvested.len() {
                if self.harvested[i]
                    && self.cell(i as i32 % SIZE, i as i32 / SIZE).ground == Ground::Sand
                {
                    self.harvested[i] = false;
                }
            }
        }
        self.advance_garden(day);
        self.tree_drops.fill(0);
        self.holes.fill(false);
        self.excavated.fill(false);
        self.rock_states.fill(0);
        self.wood_states.fill(0);
        self.insect_captured.fill(false);
        self.insect_fled.fill(false);
        self.insect_fled_count = 0;
        self.market.advance(day);
        self.daily_key = day;
        self.begin_care_day();
        self.begin_mail_day();
        true
    }
    pub fn copperwake_caught(&self) -> u32 {
        self.copperwake_caught
    }
    pub fn moonstripe_caught(&self) -> u32 {
        self.moonstripe_caught
    }
    pub fn fish_caught(&self) -> u32 {
        self.fish_caught
    }
    pub fn shells(&self) -> u32 {
        u32::from(self.pockets.count())
    }
    pub fn cell(&self, x: i32, z: i32) -> Cell {
        if self.pier_at(x, z) {
            return Cell {
                ground: Ground::Pier,
                feature: Feature::Empty,
            };
        }
        let mut c = self.base_cell(x, z);
        if self.custom_garden_stage(x, z) != 0 {
            c.feature = Feature::Garden;
        }
        match self.orchard_stage(x, z) {
            0 => {}
            4 => c.feature = Feature::Tree,
            _ => c.feature = Feature::Sapling,
        }
        if self.bench_at(x, z) {
            c.feature = Feature::Bench;
        }
        if self.lantern_at(x, z) {
            c.feature = Feature::Lantern;
        }
        if self.fence_style_at(x, z) != 0 {
            c.feature = Feature::Fence;
        }
        if self.mira_at(x, z) {
            c.feature = Feature::Resident;
        }
        c
    }
    fn base_cell(&self, x: i32, z: i32) -> Cell {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return Cell {
                ground: Ground::Sea,
                feature: Feature::Empty,
            };
        }
        let a = 2 * x - 31;
        let b = 2 * z - 31;
        let radius = a * a + b * b;
        let ground = if radius > 850 {
            Ground::Sea
        } else if radius > 640 {
            Ground::Sand
        } else {
            Ground::Grass
        };
        let hash = mix(self.seed
            ^ (x as u32).wrapping_mul(0x9e3779b9)
            ^ (z as u32).wrapping_mul(0x85ebca6b));
        let feature = match ground {
            Ground::Grass if x == 13 && z == 13 => Feature::House,
            Ground::Grass if (x, z) == resident::ALDER_POSITION => Feature::Resident,
            Ground::Grass if x == 13 && z == 14 => Feature::Empty,
            Ground::Grass
                if matches!((x, z), (14, 16) | (18, 16) | (16, 14) | (16, 18) | (15, 15))
                    && !self.harvested[(z * SIZE + x) as usize] =>
            {
                Feature::Twig
            }
            Ground::Grass if garden::plot_index(x, z).is_some() => Feature::Garden,
            Ground::Grass if (x - 16).abs() <= 2 && (z - 16).abs() <= 2 => Feature::Empty,
            Ground::Grass if hash.is_multiple_of(13) => Feature::Tree,
            Ground::Grass if hash.is_multiple_of(37) => Feature::Stone,
            Ground::Sand if hash.is_multiple_of(7) && !self.harvested[(z * SIZE + x) as usize] => {
                Feature::Shell
            }
            _ => Feature::Empty,
        };
        Cell { ground, feature }
    }
    fn passable(&self, x: i32, z: i32) -> bool {
        // Four corners of a 0.36 m footprint prevent clipping.
        [-180, 180].into_iter().all(|dx| {
            [-180, 180].into_iter().all(|dz| {
                let c = self.cell((x + dx).div_euclid(TILE), (z + dz).div_euclid(TILE));
                c.ground != Ground::Sea
                    && !matches!(
                        c.feature,
                        Feature::Tree
                            | Feature::Stone
                            | Feature::House
                            | Feature::Sapling
                            | Feature::Bench
                            | Feature::Lantern
                            | Feature::Fence
                    )
                    && !self.hole_at((x + dx).div_euclid(TILE), (z + dz).div_euclid(TILE))
            })
        })
    }
    pub fn step(&mut self, dx: i32, dz: i32, run: bool) {
        self.tick = self.tick.saturating_add(1);
        let (dx, dz) = (dx.clamp(-100, 100), dz.clamp(-100, 100));
        self.advance_fishing(dx != 0 || dz != 0);
        if dx == 0 && dz == 0 {
            return;
        }
        let facing = (dx.signum(), dz.signum());
        if self.bench_resting {
            let (fx, fz) = self.bench_front();
            if facing == (-fx, -fz) {
                return;
            }
            self.bench_resting = false;
        }
        let run = run && !self.net_aiming;
        let speed = if self.net_aiming {
            25
        } else if run {
            RUN
        } else {
            WALK
        };
        let square = (dx * dx + dz * dz) as u32;
        let floor = integer_sqrt(square);
        let norm = (floor + u32::from(floor * floor < square)).max(100) as i32;
        let (dx, dz) = (dx * speed / norm, dz * speed / norm);
        let room_layout = self.room_layout();
        let solids = self.room_solids();
        if let Some(room) = self.room.as_mut() {
            room.walk(dx, dz, facing, room_layout, solids);
            return;
        }
        self.facing = facing;
        let previous = (self.x, self.z);
        let (nx, nz) = (self.x + dx, self.z + dz);
        if self.passable(nx, self.z) {
            self.x = nx;
        }
        if self.passable(self.x, nz) {
            self.z = nz;
        }
        if previous == (self.x, self.z) {
            self.try_sit_bench();
        }
        if run && previous != (self.x, self.z) {
            self.scare_insects();
        }
    }
    pub fn interact(&self) -> Action {
        if self.room.is_some() {
            return Action::Nothing;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        match self.cell(x, z).feature {
            Feature::Shell => Action::LooseShell,
            Feature::Twig => Action::LooseTwig,
            Feature::Resident => Action::Resident,
            Feature::Garden => Action::Garden,
            Feature::Tree => Action::Tree,
            Feature::Stone => Action::Stone,
            Feature::House => Action::House,
            Feature::Empty | Feature::Bench | Feature::Lantern | Feature::Fence => Action::Nothing,
            Feature::Sapling => Action::Sapling,
        }
    }
    /// Collect a loose shell in reach. Prefer the nearest item, then tile order.
    pub fn pickup(&mut self) -> Pickup {
        if self.room.is_some() || self.bench_resting {
            return Pickup::Nothing;
        }
        if let Some(result) = self.pick_up_lantern() {
            return result;
        }
        if let Some(result) = self.pick_up_bench() {
            return result;
        }
        if let Some(result) = self.collect_tree_fruit() {
            return result;
        }
        if let Some(result) = self.collect_tree_branch() {
            return result;
        }
        if let Some(result) = self.pickup_wood() {
            return result;
        }
        if let Some(result) = self.pickup_rock() {
            return result;
        }
        if let Some(result) = self.harvest_bloom() {
            return result;
        }
        let (tx, tz) = (self.x.div_euclid(TILE), self.z.div_euclid(TILE));
        let mut best = None;
        for z in tz - 1..=tz + 1 {
            for x in tx - 1..=tx + 1 {
                let item = match self.cell(x, z).feature {
                    Feature::Shell => Item::Shell,
                    Feature::Twig => Item::Twig,
                    _ => continue,
                };
                let (dx, dz) = (x * TILE + TILE / 2 - self.x, z * TILE + TILE / 2 - self.z);
                let distance = dx * dx + dz * dz;
                if distance > 950 * 950 {
                    continue;
                }
                if best.is_none_or(|(prior, _, _, _)| distance < prior) {
                    best = Some((distance, x, z, item));
                }
            }
        }
        if let Some((_, x, z, item)) = best {
            if item == Item::Shell && self.shells_gathered == u32::MAX {
                return Pickup::Full;
            }
            if !self.pockets.insert(item, 1) {
                return Pickup::Full;
            }
            if item == Item::Shell {
                self.shells_gathered += 1;
            }
            self.harvested[(z * SIZE + x) as usize] = true;
            if item == Item::Shell {
                Pickup::Collected
            } else {
                Pickup::CollectedTwig
            }
        } else {
            Pickup::Nothing
        }
    }
}
fn mix(mut n: u32) -> u32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}
fn integer_sqrt(n: u32) -> u32 {
    let (mut lo, mut hi) = (0u32, 142u32);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_replay() {
        let (mut a, mut b) = (World::new(17), World::new(17));
        for i in 0..2000 {
            let input = (
                ((i / 73) % 3 - 1) * 100,
                ((i / 127) % 3 - 1) * 100,
                i % 5 == 0,
            );
            a.step(input.0, input.1, input.2);
            b.step(input.0, input.1, input.2);
        }
        assert_eq!(a, b);
        assert_eq!(a.tick, 2000);
        assert!(a.passable(a.x, a.z));
    }
    #[test]
    fn boundaries_and_seed() {
        let a = World::new(17);
        let b = World::new(18);
        assert_eq!(a.cell(-1, 16).ground, Ground::Sea);
        assert_eq!(a.cell(16, SIZE).ground, Ground::Sea);
        assert_eq!(a.cell(13, 13).feature, Feature::House);
        assert!((0..SIZE).any(|x| (0..SIZE).any(|z| a.cell(x, z) != b.cell(x, z))));
        assert!(a.passable(a.x, a.z));
    }
    #[test]
    fn walk_run_diagonal_release() {
        let mut w = World::new(1);
        let initial = w.x;
        w.step(100, 0, false);
        assert_eq!(w.x - initial, WALK);
        w.step(100, 0, true);
        assert_eq!(w.x - initial, WALK + RUN);
        w.step(0, 0, true);
        assert_eq!(w.x - initial, WALK + RUN);
        let (x, z) = (w.x, w.z);
        w.step(100, 100, false);
        assert!((w.x - x).pow(2) + (w.z - z).pow(2) <= WALK.pow(2));
        assert_eq!(w.facing, (1, 1));
    }
    #[test]
    fn cannot_run_into_sea_or_solid() {
        let mut w = World::new(42);
        w.x = 12 * TILE + 700;
        w.z = 13 * TILE + 500;
        for _ in 0..20 {
            w.step(100, 0, true);
        }
        assert!(w.x < 13 * TILE);
        w = World::new(42);
        for _ in 0..1000 {
            w.step(0, 100, true);
        }
        assert!(w.passable(w.x, w.z));
        assert!(w.z < SIZE * TILE);
    }
    #[test]
    fn interact_with_solid_features() {
        let mut w = World::new(42);
        for (feature, action) in [
            (Feature::Tree, Action::Tree),
            (Feature::Stone, Action::Stone),
            (Feature::House, Action::House),
        ] {
            let (x, z) = (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .find(|&(x, z)| w.cell(x, z).feature == feature)
                .unwrap();
            w.x = x * TILE + 500;
            w.z = z * TILE - 100;
            w.facing = (0, 1);
            assert_eq!(w.interact(), action);
        }
    }
    #[test]
    fn bounded_analog_motion() {
        for dx in -100..=100 {
            for dz in -100..=100 {
                let mut w = World::new(2);
                let (x, z) = (w.x, w.z);
                w.step(dx, dz, true);
                assert!((w.x - x).pow(2) + (w.z - z).pow(2) <= RUN.pow(2));
            }
        }
    }
    #[test]
    fn gather_once_and_facing() {
        let mut w = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 100;
        w.facing = (0, 1);
        assert_eq!(w.interact(), Action::LooseShell);
        assert_eq!(w.shells(), 0);
        assert_eq!(w.pickup(), Pickup::Collected);
        assert_eq!(w.shells(), 1);
        assert_eq!(w.interact(), Action::Nothing);
        assert_eq!(w.pickup(), Pickup::Nothing);
        assert_eq!(w.cell(x, z).feature, Feature::Empty);
    }
    #[test]
    fn pickup_nearest_and_reach() {
        let mut w = World::new(42);
        assert_eq!(w.pickup(), Pickup::Nothing);
        // Find a reproducible adjacent pair, preserving the original generation rules.
        let pair = (0..200)
            .find_map(|seed| {
                let w = World::new(seed);
                (0..SIZE - 1)
                    .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                    .find(|&(x, z)| {
                        w.cell(x, z).feature == Feature::Shell
                            && w.cell(x + 1, z).feature == Feature::Shell
                    })
                    .map(|(x, z)| (seed, x, z))
            })
            .unwrap();
        w = World::new(pair.0);
        let (x, z) = (pair.1, pair.2);
        w.x = x * TILE + 900;
        w.z = z * TILE + 500;
        // Both are in reach; nearer is the western shell.
        assert_eq!(w.pickup(), Pickup::Collected);
        assert_eq!(w.cell(x, z).feature, Feature::Empty);
        assert_eq!(w.cell(x + 1, z).feature, Feature::Shell);
        assert_eq!(w.pickup(), Pickup::Collected);
        assert_eq!(w.shells(), 2);
    }
    #[test]
    fn full_pockets_leave_shell_on_ground() {
        let mut w = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + TILE / 2;
        w.z = z * TILE + TILE / 2;
        assert!(w.pockets.insert_shells(200));
        assert_eq!(w.pickup(), Pickup::Full);
        assert_eq!(w.cell(x, z).feature, Feature::Shell);
        assert_eq!(w.shells(), 200);
    }
    #[test]
    fn all_possible_shell_cells_fit_pockets() {
        let w = World::new(0);
        let sand = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .filter(|&(x, z)| w.cell(x, z).ground == Ground::Sand)
            .count();
        assert_eq!(sand, 180);
        assert!(sand <= pockets::SLOTS * usize::from(pockets::STACK_LIMIT));
    }
    #[test]
    fn starter_twigs_gather_and_restore() {
        let mut w = World::new(42);
        assert_eq!(w.cell(14, 16).feature, Feature::Twig);
        w.x = 14 * TILE + 500;
        w.z = 16 * TILE - 100;
        w.facing = (0, 1);
        assert_eq!(w.interact(), Action::LooseTwig);
        assert_eq!(w.pickup(), Pickup::CollectedTwig);
        assert_eq!(w.pockets.twigs(), 1);
        assert_eq!(w.pickup(), Pickup::Nothing);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn daily_refresh_keeps_shell_ledger_and_permanent_twigs() {
        let mut w = World::new(42);
        let day = |d, h| calendar::CivilTime::new(2027, 1, d, h, 0).unwrap();
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        assert_eq!(w.pickup(), Pickup::Collected);
        assert!(w.refresh_day(day(1, 5)));
        assert_eq!(w.cell(x, z).feature, Feature::Empty);
        assert!(!w.refresh_day(day(2, 4)));
        w.x = 14500;
        w.z = 16500;
        assert_eq!(w.pickup(), Pickup::CollectedTwig);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_shell(), economy::Sale::Sold);
        assert!(w.refresh_day(day(2, 5)));
        assert_eq!(w.cell(x, z).feature, Feature::Shell);
        assert_eq!(w.cell(14, 16).feature, Feature::Empty);
        assert_eq!(w.balance(), 40);
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        assert_eq!(w.pickup(), Pickup::Collected);
        assert_eq!(w.shells(), 1);
        assert_eq!(w.shells_gathered(), 2);
        assert!(!w.refresh_day(day(2, 6)));
        assert!(!w.refresh_day(day(1, 7)));
        assert_eq!(w.cell(x, z).feature, Feature::Empty);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn lifetime_overflow_cannot_remove_shell() {
        let mut w = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        w.shells_gathered = u32::MAX;
        assert_eq!(w.pickup(), Pickup::Full);
        assert_eq!(w.cell(x, z).feature, Feature::Shell);
    }
}
