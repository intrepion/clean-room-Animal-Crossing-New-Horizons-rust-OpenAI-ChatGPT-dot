//! Four starter flower plots; the civil day, not simulation ticks, governs flowering.
use super::{Feature, Ground, SIZE, TILE, World};
pub const MAX_CUSTOM_BEDS: usize = 16;
pub(super) const CULTIVAR_BYTES: usize = 2 + 2 * (MAX_CUSTOM_BEDS + 4);
pub const PLOTS: [(i32, i32); 4] = [(15, 17), (14, 17), (17, 17), (17, 18)];
pub fn plot_index(x: i32, z: i32) -> Option<usize> {
    PLOTS.iter().position(|&(px, pz)| px == x && pz == z)
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Plot {
    #[default]
    Empty = 1,
    Sprout = 2,
    Watered = 3,
    Bloom = 4,
}
impl Plot {
    pub(super) fn decode(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Empty),
            2 => Some(Self::Sprout),
            3 => Some(Self::Watered),
            4 => Some(Self::Bloom),
            _ => None,
        }
    }
}
impl World {
    /// Original dawnbell cultivars: coral, cream, violet, and seaglass.
    /// Coral/cream seed strains are freely available at an established empty bed.
    pub fn cultivar_at(&self, x: i32, z: i32) -> u32 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        u32::from(self.cultivars[(z * SIZE + x) as usize])
    }
    pub fn cultivar_mask(&self) -> u32 {
        3 | u32::from(self.hybrid_unlocks)
    }
    pub fn cultivar_target(&self) -> Option<(u32, u32)> {
        if self.context_hint() != 8 || self.daily_key == 0 {
            return None;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        Some((x as u32, z as u32))
    }
    /// 5 means the target changed after the selection was opened.
    pub fn plant_cultivar_reviewed(&mut self, x: u32, z: u32, design: u32) -> u32 {
        if self.cultivar_target() != Some((x, z)) {
            return 5;
        }
        self.plant_cultivar(design)
    }
    /// 0 not a bed, 1 planted, 2 occupied, 3 unavailable, 4 undiscovered strain.
    pub fn plant_cultivar(&mut self, design: u32) -> u32 {
        if self.room.is_some() || self.active_tool() != 0 || self.path_mode || self.daily_key == 0 {
            return 3;
        }
        if design > 3 || self.cultivar_mask() & (1 << design) == 0 {
            return 4;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        let Some(plot) = Plot::decode(self.garden_at(x, z) as u8) else {
            return 0;
        };
        if plot != Plot::Empty {
            return 2;
        }
        self.set_plot(x, z, Plot::Sprout);
        self.cultivars[(z * SIZE + x) as usize] = design as u8;
        1
    }
    /// Only original watered coral/cream within two grid steps pollinate an existing
    /// empty plot. New sprouts cannot be parents until a subsequent forward day.
    fn propagate_cultivars(&mut self, day: u32) {
        for z in 0..SIZE {
            for x in 0..SIZE {
                if self.garden_at(x, z) != Plot::Empty as u32 {
                    continue;
                }
                let mut parents = 0u32;
                for (dx, dz) in [
                    (-2, 0),
                    (-1, -1),
                    (-1, 0),
                    (-1, 1),
                    (0, -2),
                    (0, -1),
                    (0, 1),
                    (0, 2),
                    (1, -1),
                    (1, 0),
                    (1, 1),
                    (2, 0),
                ] {
                    let (a, b) = (x + dx, z + dz);
                    if self.garden_at(a, b) != Plot::Watered as u32 {
                        continue;
                    }
                    parents |= 1 << self.cultivar_at(a, b);
                }
                if parents & 3 == 3 {
                    let i = (z * SIZE + x) as usize;
                    self.set_plot(x, z, Plot::Sprout);
                    self.cultivars[i] = 2
                        + ((self
                            .seed
                            .wrapping_add(super::calendar::day_ordinal(day))
                            .wrapping_add(i as u32))
                            & 1) as u8;
                }
            }
        }
    }
    /// Fixed 42 bytes: unlocked hybrid bits, count, then sorted 12-bit tile/color words.
    /// Only non-coral living plants consume entries; ordinary legacy gardens use zero bytes.
    pub(super) fn encode_cultivars(&self) -> [u8; CULTIVAR_BYTES] {
        let mut out = [0u8; CULTIVAR_BYTES];
        out[0] = self.hybrid_unlocks;
        let mut count = 0usize;
        for (i, color) in self.cultivars.iter().copied().enumerate() {
            if color == 0 {
                continue;
            }
            let word = i as u16 | (u16::from(color) << 10);
            out[2 + 2 * count..4 + 2 * count].copy_from_slice(&word.to_le_bytes());
            count += 1;
        }
        out[1] = count as u8;
        out
    }
    pub(super) fn decode_cultivars(&mut self, data: &[u8; CULTIVAR_BYTES]) -> bool {
        let count = usize::from(data[1]);
        let unlock = data[0];
        if unlock & !12 != 0 || count > MAX_CUSTOM_BEDS + 4 {
            return false;
        }
        if self.daily_key == 0 && (unlock != 0 || count != 0) {
            return false;
        }
        let mut colors = [0u8; (SIZE * SIZE) as usize];
        let mut last = None;
        for entry in 0..MAX_CUSTOM_BEDS + 4 {
            let word = u16::from_le_bytes([data[2 + entry * 2], data[3 + entry * 2]]);
            if entry >= count {
                if word != 0 {
                    return false;
                }
                continue;
            }
            let i = usize::from(word & 1023);
            let color = (word >> 10) as u8;
            if !(1..=3).contains(&color) || last.is_some_and(|prior| i <= prior) {
                return false;
            }
            let stage = self.garden_at(i as i32 % SIZE, i as i32 / SIZE);
            if stage < Plot::Sprout as u32
                || (stage == Plot::Bloom as u32 && color >= 2 && unlock & (1 << color) == 0)
            {
                return false;
            }
            colors[i] = color;
            last = Some(i);
        }
        self.cultivars = colors;
        self.hybrid_unlocks = unlock;
        true
    }

    pub fn custom_garden_stage(&self, x: i32, z: i32) -> u8 {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return 0;
        }
        self.custom_garden[(z * SIZE + x) as usize]
    }
    pub fn custom_bed_count(&self) -> u32 {
        self.flowers_planted.saturating_sub(self.beds_removed)
    }
    pub(super) fn facing_custom_bed(&self) -> Option<usize> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        (self.custom_garden_stage(x, z) != 0).then_some((z * SIZE + x) as usize)
    }
    pub(super) fn remove_custom_bed(&mut self) -> u32 {
        let Some(i) = self.facing_custom_bed() else {
            return 3;
        };
        if self.custom_garden[i] != Plot::Empty as u8 {
            return 9;
        }
        self.custom_garden[i] = 0;
        self.beds_removed += 1;
        8
    }
    pub fn flowers_planted(&self) -> u32 {
        self.flowers_planted
    }
    pub(super) fn custom_bed_tile(&self, x: i32, z: i32) -> bool {
        let c = self.base_cell(x, z);
        c.ground == Ground::Grass
            && c.feature == Feature::Empty
            && (x, z) != (13, 14)
            && !matches!((x, z), (14, 16) | (18, 16) | (16, 14) | (16, 18) | (15, 15))
            && self.orchard_stage(x, z) == 0
            && self.custom_garden_stage(x, z) == 0
    }
    /// A harvested dawnbell establishes a reusable garden bed on a facing hole.
    pub fn flower_plant_preview(&self) -> u32 {
        if self.room().is_some() || self.daily_key == 0 {
            return 2;
        }
        let Some(i) = self.dig_index() else {
            return 2;
        };
        if !self.holes[i] {
            return 2;
        }
        if self.pockets.flowers() == 0 {
            return 3;
        }
        if self.custom_bed_count() >= MAX_CUSTOM_BEDS as u32 || self.flowers_planted == u32::MAX {
            return 4;
        }
        if !self.custom_bed_tile(i as i32 % SIZE, i as i32 / SIZE)
            || u64::from(self.sold_flowers)
                + u64::from(self.gifted_flowers)
                + u64::from(self.flowers_planted)
                >= u64::from(self.flowers_gathered)
        {
            return 5;
        }
        1
    }
    pub fn plant_flower(&mut self) -> u32 {
        let status = self.flower_plant_preview();
        if status == 1 {
            let i = self.dig_index().expect("validated garden target");
            self.pockets.remove_flower();
            self.holes[i] = false;
            self.custom_garden[i] = Plot::Sprout as u8;
            self.flowers_planted += 1;
        }
        status
    }
    pub fn flowers_gathered(&self) -> u32 {
        self.flowers_gathered
    }
    pub fn has_can(&self) -> bool {
        self.pockets.has_can()
    }
    pub fn can_equipped(&self) -> bool {
        self.can_equipped
    }
    pub fn toggle_can(&mut self) -> u32 {
        if self.room.is_some() || !self.has_can() {
            return 0;
        }
        self.stand_bench();
        self.can_equipped = !self.can_equipped;
        self.path_mode = false;
        self.rod_equipped = false;
        self.shovel_equipped = false;
        self.net_equipped = false;
        self.axe_equipped = false;
        self.net_aiming = false;
        self.fishing = super::fishing::Fishing::Idle;
        if self.can_equipped { 1 } else { 2 }
    }
    /// Water a target plot and its immediately adjacent beds, never remotely.
    pub fn water_zone(&mut self) -> u32 {
        if !self.can_equipped || self.daily_key == 0 {
            return 0;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if self.garden_at(x, z) == 0 {
            return 0;
        }
        let mut count = 0;
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            if self.garden_at(x + dx, z + dz) == Plot::Sprout as u32 {
                self.set_plot(x + dx, z + dz, Plot::Watered);
                count += 1;
            }
        }
        count
    }
    pub fn garden_at(&self, x: i32, z: i32) -> u32 {
        plot_index(x, z).map_or_else(
            || u32::from(self.custom_garden_stage(x, z)),
            |i| self.garden[i] as u32,
        )
    }
    fn set_plot(&mut self, x: i32, z: i32, stage: Plot) {
        if stage == Plot::Empty {
            self.cultivars[(z * SIZE + x) as usize] = 0;
        }
        if let Some(i) = plot_index(x, z) {
            self.garden[i] = stage;
        } else {
            self.custom_garden[(z * SIZE + x) as usize] = stage as u8;
        }
    }
    /// 0=not facing a plot, 1=planted, 2=watered, 3=already watered, 4=bloom, 5=unavailable.
    pub fn tend_garden(&mut self) -> u32 {
        if self.room.is_some()
            || self.equipped()
            || self.shovel_equipped()
            || self.net_equipped()
            || self.daily_key == 0
        {
            return 5;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        let Some(plot) = Plot::decode(self.garden_at(x, z) as u8) else {
            return 0;
        };
        match plot {
            Plot::Empty => {
                self.set_plot(x, z, Plot::Sprout);
                1
            }
            Plot::Sprout => {
                self.set_plot(x, z, Plot::Watered);
                2
            }
            Plot::Watered => 3,
            Plot::Bloom => 4,
        }
    }
    pub(super) fn harvest_bloom(&mut self) -> Option<crate::Pickup> {
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        if self.garden_at(x, z) != Plot::Bloom as u32 {
            return None;
        }
        if self.flowers_gathered == u32::MAX
            || !self.pockets.insert(crate::pockets::Item::DawnBell, 1)
        {
            return Some(crate::Pickup::Full);
        }
        self.set_plot(x, z, Plot::Empty);
        self.flowers_gathered += 1;
        Some(crate::Pickup::CollectedFlower)
    }
    /// Observed rain waters all unwatered sprouts on the current island day.
    /// Old clock observations cannot change the current day's garden.
    pub fn rain_water(&mut self, time: crate::calendar::CivilTime) -> u32 {
        if self.daily_key == 0
            || time.gameplay_day() != self.daily_key
            || self.weather(time) != crate::weather::Weather::Rain
        {
            return 0;
        }
        let mut count = 0;
        for plot in &mut self.garden {
            if *plot == Plot::Sprout {
                *plot = Plot::Watered;
                count += 1;
            }
        }
        for plot in &mut self.custom_garden {
            if *plot == Plot::Sprout as u8 {
                *plot = Plot::Watered as u8;
                count += 1;
            }
        }
        count
    }
    pub(super) fn advance_garden(&mut self, day: u32) {
        if self.daily_key != 0 {
            self.propagate_cultivars(day);
        }
        for plot in &mut self.garden {
            if *plot == Plot::Watered {
                *plot = Plot::Bloom;
            }
        }
        for plot in &mut self.custom_garden {
            if *plot == Plot::Watered as u8 {
                *plot = Plot::Bloom as u8;
            }
        }
        for i in 0..self.cultivars.len() {
            let color = self.cultivars[i];
            if color >= 2 && self.garden_at(i as i32 % SIZE, i as i32 / SIZE) == Plot::Bloom as u32
            {
                self.hybrid_unlocks |= 1 << color;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Feature, calendar::CivilTime};
    fn face_bed(w: &mut World, x: i32, z: i32) {
        w.x = x * TILE + 500;
        w.z = z * TILE - 750;
        w.facing = (0, 1);
    }
    #[test]
    fn two_watered_primary_strains_propagate_and_unlock_original_hybrids() {
        for seed in [42, 43] {
            let mut w = World::new(seed);
            assert_eq!(w.cultivar_mask(), 3);
            assert_eq!(w.cultivar_at(-1, 0), 0);
            assert_eq!(w.cultivar_at(0, 32), 0);
            assert_eq!(w.plant_cultivar(0), 3);
            assert_eq!(w.cultivar_target(), None);
            assert_eq!(w.plant_cultivar_reviewed(0, 0, 0), 5);
            face_bed(&mut w, 14, 17);
            assert_eq!(w.context_hint(), 8);
            assert_eq!(w.cultivar_target(), None);
            let day1 = CivilTime::new(2027, 1, 1, 5, 0).unwrap();
            let day2 = CivilTime::new(2027, 1, 2, 5, 0).unwrap();
            let day3 = CivilTime::new(2027, 1, 3, 5, 0).unwrap();
            w.refresh_day(day1);
            w.path_mode = true;
            assert_eq!(w.plant_cultivar(0), 3);
            w.path_mode = false;
            w.can_equipped = true;
            assert_eq!(w.plant_cultivar(0), 3);
            w.can_equipped = false;
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert!(w.enter_cottage());
            assert_eq!(w.plant_cultivar(0), 3);
            assert!(w.leave_cottage());
            w.x = 16500;
            w.z = 16500;
            w.facing = (0, 1);
            assert_eq!(w.plant_cultivar(5), 4);
            assert_eq!(w.plant_cultivar(2), 4);
            assert_eq!(w.plant_cultivar(0), 0);
            face_bed(&mut w, 14, 17);
            assert_eq!(w.cultivar_target(), Some((14, 17)));
            assert_eq!(w.plant_cultivar_reviewed(15, 17, 0), 5);
            assert_eq!(w.plant_cultivar_reviewed(14, 17, 0), 1);
            assert_eq!(w.plant_cultivar(1), 2);
            assert_eq!(w.tend_garden(), 2);
            face_bed(&mut w, 17, 17);
            assert_eq!(w.plant_cultivar(1), 1);
            assert_eq!(w.cultivar_at(17, 17), 1);
            assert_eq!(w.tend_garden(), 2);
            let before = w.clone();
            assert!(!w.refresh_day(day1));
            assert_eq!(w, before);
            assert!(w.refresh_day(day2));
            assert_eq!(w.garden_at(14, 17), 4);
            assert_eq!(w.garden_at(17, 17), 4);
            assert_eq!(w.garden_at(15, 17), 2);
            let hybrid = w.cultivar_at(15, 17);
            assert_eq!(
                hybrid,
                2 + ((seed
                    .wrapping_add(super::super::calendar::day_ordinal(20270102))
                    .wrapping_add(17 * 32 + 15))
                    & 1)
            );
            assert_eq!(w.cultivar_mask(), 3);
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
            face_bed(&mut w, 15, 17);
            assert_eq!(w.tend_garden(), 2);
            assert!(w.refresh_day(day3));
            assert_eq!(w.garden_at(15, 17), 4);
            assert_eq!(w.cultivar_mask(), 3 | (1 << hybrid));
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
            assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
            assert_eq!(w.cultivar_at(15, 17), 0);
            assert_eq!(w.pockets.flowers(), 1);
            assert_eq!(w.plant_cultivar(hybrid), 1);
            assert_eq!(w.cultivar_at(15, 17), hybrid);
        }
    }
    #[test]
    fn rejects_cultivar_records_outside_living_beds_or_without_discovery() {
        let mut w = World::new(42);
        let d = CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        let mut data = [0u8; CULTIVAR_BYTES];
        data[0] = 1;
        assert!(!w.decode_cultivars(&data));
        data[0] = 4;
        assert!(!w.decode_cultivars(&data));
        data[0] = 0;
        data[1] = 21;
        assert!(!w.decode_cultivars(&data));
        data[1] = 1;
        assert!(!w.decode_cultivars(&data));
        w.refresh_day(d);
        assert!(!w.decode_cultivars(&data));
        data[2..4].copy_from_slice(&(1024u16 + 15 + 17 * 32).to_le_bytes());
        assert!(!w.decode_cultivars(&data));
        face_bed(&mut w, 15, 17);
        assert_eq!(w.plant_cultivar(1), 1);
        let real = w.encode_cultivars();
        assert!(w.decode_cultivars(&real));
        let mut bad = real;
        bad[1] = 2;
        bad[4..6].copy_from_slice(&real[2..4]);
        assert!(!w.decode_cultivars(&bad));
        bad = real;
        bad[4] = 1;
        assert!(!w.decode_cultivars(&bad));
        assert_eq!(w.tend_garden(), 2);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        bad = real;
        bad[2..4].copy_from_slice(&(2048u16 + 15 + 17 * 32).to_le_bytes());
        assert!(!w.decode_cultivars(&bad));
        bad[0] = 4;
        assert!(w.decode_cultivars(&bad));
        assert_eq!(w.cultivar_at(15, 17), 2);
        assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
        assert_eq!(w.cultivar_at(15, 17), 0);
        assert_eq!(w.plant_cultivar(2), 1);
    }
    #[test]
    fn shovel_removes_empty_custom_bed_but_not_living_flowers() {
        let mut w = World::new(42);
        assert_eq!(w.remove_custom_bed(), 3);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.toggle_shovel();
        w.dig_action();
        w.toggle_shovel();
        w.flowers_gathered = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.plant_flower(), 1);
        assert_eq!(w.custom_bed_count(), 1);
        w.toggle_shovel();
        assert_eq!(w.dig_preview(), 9);
        assert_eq!(w.dig_action(), 9);
        assert_eq!(w.context_hint(), 37);
        assert_eq!(w.remove_custom_bed(), 9);
        w.toggle_shovel();
        w.tend_garden();
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        w.pickup();
        w.toggle_shovel();
        assert_eq!(w.dig_preview(), 8);
        assert_eq!(w.context_hint(), 36);
        assert_eq!(w.dig_action(), 8);
        assert!(!w.hole_at(16, 15));
        assert_eq!(w.custom_bed_count(), 0);
        assert_eq!(w.flowers_planted(), 1);
        assert_eq!(World::load(&w.save()).unwrap().custom_bed_count(), 0);
        assert_eq!(w.dig_action(), 1);
        w.flowers_planted = u32::MAX;
        w.beds_removed = u32::MAX;
        assert_eq!(w.flower_plant_preview(), 4);
    }
    #[test]
    fn custom_bed_uses_one_flower_and_becomes_reusable() {
        let mut w = World::new(42);
        assert_eq!(w.flower_plant_preview(), 2);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        w.toggle_shovel();
        assert_eq!(w.dig_action(), 1);
        w.toggle_shovel();
        assert_eq!(w.plant_flower(), 3);
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.plant_flower(), 5);
        w.flowers_gathered = 1;
        w.flowers_planted = 16;
        assert_eq!(w.plant_flower(), 4);
        w.flowers_planted = 0;
        assert_eq!(w.plant_flower(), 1);
        assert_eq!(w.flowers_planted(), 1);
        assert_eq!(w.garden_at(16, 15), 2);
        assert_eq!(w.cell(16, 15).feature, Feature::Garden);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.garden_at(16, 15), 4);
        assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
        assert_eq!(w.garden_at(16, 15), 1);
        assert_eq!(w.pockets.flowers(), 1);
        assert_eq!(w.tend_garden(), 1);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn flowers_only_bloom_on_forward_watered_day() {
        let mut w = World::new(42);
        assert_eq!(w.tend_garden(), 5);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.garden_at(0, 0), 0);
        assert_eq!(w.tend_garden(), 0);
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        assert_eq!(w.cell(15, 17).feature, Feature::Garden);
        assert_eq!(w.interact(), Action::Garden);
        assert_eq!(w.garden_at(15, 17), 1);
        assert_eq!(w.tend_garden(), 1);
        assert_eq!(w.garden_at(15, 17), 2);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert_eq!(w.garden_at(15, 17), 2);
        assert_eq!(w.tend_garden(), 2);
        assert_eq!(w.tend_garden(), 3);
        assert_eq!(w.garden_at(15, 17), 3);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.garden_at(15, 17), 3);
        w.refresh_day(CivilTime::new(2027, 1, 3, 5, 0).unwrap());
        assert_eq!(w.tend_garden(), 4);
        assert_eq!(w.garden_at(15, 17), 4);
        assert_eq!(w.garden_at(14, 17), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.rod_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.rod_equipped = false;
        w.shovel_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.shovel_equipped = false;
        w.net_equipped = true;
        assert_eq!(w.tend_garden(), 5);
        w.net_equipped = false;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.tend_garden(), 5);
    }

    #[test]
    fn harvesting_is_atomic_and_requires_bloom() {
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        assert_eq!(w.harvest_bloom(), None);
        w.tend_garden();
        w.tend_garden();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        assert!(w.pockets.insert_shells(200));
        assert_eq!(w.pickup(), crate::Pickup::Full);
        assert_eq!(w.garden_at(15, 17), 4);
        w.pockets = crate::pockets::Pockets::default();
        w.flowers_gathered = u32::MAX;
        assert_eq!(w.pickup(), crate::Pickup::Full);
        w.flowers_gathered = 0;
        assert_eq!(w.pickup(), crate::Pickup::CollectedFlower);
        assert_eq!(w.garden_at(15, 17), 1);
        assert_eq!(w.pockets.flowers(), 1);
        assert_eq!(w.harvest_bloom(), None);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }

    #[test]
    fn observed_rain_waters_all_sprouts_without_skipping_day() {
        let mut w = World::new(42);
        let wet = crate::calendar::CivilTime::new(2027, 6, 2, 6, 0).unwrap();
        let dry = crate::calendar::CivilTime::new(2027, 6, 2, 12, 0).unwrap();
        let old = crate::calendar::CivilTime::new(2027, 6, 1, 4, 0).unwrap();
        assert_eq!(w.rain_water(wet), 0);
        w.refresh_day(wet);
        w.garden = [Plot::Sprout, Plot::Empty, Plot::Sprout, Plot::Bloom];
        assert_eq!(w.rain_water(dry), 0);
        assert_eq!(w.rain_water(old), 0);
        assert_eq!(w.rain_water(wet), 2);
        assert_eq!(w.rain_water(wet), 0);
        assert_eq!(
            w.garden,
            [Plot::Watered, Plot::Empty, Plot::Watered, Plot::Bloom]
        );
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 6, 3, 5, 0).unwrap());
        assert_eq!(
            w.garden,
            [Plot::Bloom, Plot::Empty, Plot::Bloom, Plot::Bloom]
        );
    }

    #[test]
    fn watering_tool_targets_adjacent_sprouts_and_is_mutually_exclusive() {
        let mut w = World::new(42);
        assert_eq!(w.toggle_can(), 0);
        assert_eq!(w.water_zone(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.pockets.insert(crate::pockets::Item::Twig, 8);
        w.craft_can();
        w.craft_rod();
        assert_eq!(w.toggle_can(), 1);
        assert_eq!(w.water_zone(), 0);
        assert!(!w.enter_cottage());
        assert_eq!(w.toggle_rod(), 1);
        assert!(!w.can_equipped());
        assert_eq!(w.toggle_can(), 1);
        assert!(!w.equipped());
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        assert_eq!(w.water_zone(), 0);
        w.x = 15500;
        w.z = 16250;
        w.facing = (0, 1);
        w.garden = [Plot::Sprout, Plot::Sprout, Plot::Sprout, Plot::Empty];
        assert_eq!(w.water_zone(), 2);
        assert_eq!(
            w.garden,
            [Plot::Watered, Plot::Watered, Plot::Sprout, Plot::Empty]
        );
        assert_eq!(w.water_zone(), 0);
        assert_eq!(w.toggle_can(), 2);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.toggle_can(), 0);
    }
    #[test]
    fn custom_bed_validation_and_rain_or_can_water() {
        let mut w = World::new(42);
        assert_eq!(w.custom_garden_stage(-1, 0), 0);
        assert_eq!(w.custom_garden_stage(0, -1), 0);
        assert!(!w.custom_bed_tile(0, 0));
        assert!(!w.custom_bed_tile(13, 13));
        assert!(!w.custom_bed_tile(13, 14));
        w.harvested[(16 * SIZE + 14) as usize] = true;
        assert!(!w.custom_bed_tile(14, 16));
        w.orchard[(15 * SIZE + 16) as usize] = 1;
        assert!(!w.custom_bed_tile(16, 15));
        assert!(!w.plantable_tile(16, 15));
        w.orchard[(15 * SIZE + 16) as usize] = 0;
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        assert!(!w.custom_bed_tile(16, 15));
        assert!(!w.plantable_tile(16, 15));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.refresh_day(CivilTime::new(2027, 6, 4, 5, 0).unwrap());
        assert!(w.enter_cottage());
        assert_eq!(w.flower_plant_preview(), 2);
        w.room = None;
        assert_eq!(w.flower_plant_preview(), 2);
        w.x = 16500;
        w.z = 16500;
        assert_eq!(w.flower_plant_preview(), 2);
        w.custom_garden[(15 * SIZE + 16) as usize] = 0;
        assert_eq!(w.flower_plant_preview(), 2);
        w.x = 14500;
        w.z = 15250;
        w.facing = (0, 1);
        w.holes[(16 * SIZE + 14) as usize] = true;
        w.flowers_gathered = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(w.flower_plant_preview(), 5);
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        // Watering a custom bed uses the same cross-shaped neighborhood.
        w.can_equipped = true;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        assert_eq!(w.water_zone(), 1);
        assert_eq!(w.garden_at(16, 15), 3);
        w.custom_garden[(15 * SIZE + 16) as usize] = 2;
        let t = (0..24)
            .step_by(3)
            .map(|h| CivilTime::new(2027, 6, 4, h, 0).unwrap())
            .find(|&t| {
                t.gameplay_day() == w.daily_key && w.weather(t) == crate::weather::Weather::Rain
            })
            .unwrap();
        assert_eq!(w.rain_water(t), 1);
    }
}
