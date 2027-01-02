//! Fixed-size, versioned local snapshots, independent of platform storage.
use super::{Feature, SIZE, TILE, World};

const HEADER: [u8; 4] = *b"DW73";
const V72: [u8; 4] = *b"DW72";
const V71: [u8; 4] = *b"DW71";
const V70: [u8; 4] = *b"DW70";
const V69: [u8; 4] = *b"DW69";
const V68: [u8; 4] = *b"DW68";
const V67: [u8; 4] = *b"DW67";
const V66: [u8; 4] = *b"DW66";
const V65: [u8; 4] = *b"DW65";
const V64: [u8; 4] = *b"DW64";
const V63: [u8; 4] = *b"DW63";
const V62: [u8; 4] = *b"DW62";
const V61: [u8; 4] = *b"DW61";
const V60: [u8; 4] = *b"DW60";
const V59: [u8; 4] = *b"DW59";
const V58: [u8; 4] = *b"DW58";
const V57: [u8; 4] = *b"DW57";
const V56: [u8; 4] = *b"DW56";
const V55: [u8; 4] = *b"DW55";
const V54: [u8; 4] = *b"DW54";
const V53: [u8; 4] = *b"DW53";
const V52: [u8; 4] = *b"DW52";
const V51: [u8; 4] = *b"DW51";
const V50: [u8; 4] = *b"DW50";
const V49: [u8; 4] = *b"DW49";
const V48: [u8; 4] = *b"DW48";
const V47: [u8; 4] = *b"DW47";
const V46: [u8; 4] = *b"DW46";
const V45: [u8; 4] = *b"DW45";
const V44: [u8; 4] = *b"DW44";
const V43: [u8; 4] = *b"DW43";
const V42: [u8; 4] = *b"DW42";
const V41: [u8; 4] = *b"DW41";
const V40: [u8; 4] = *b"DW40";
const V39: [u8; 4] = *b"DW39";
const V38: [u8; 4] = *b"DW38";
const V37: [u8; 4] = *b"DW37";
const V36: [u8; 4] = *b"DW36";
const V35: [u8; 4] = *b"DW35";
const V34: [u8; 4] = *b"DW34";
const V33: [u8; 4] = *b"DW33";
const V32: [u8; 4] = *b"DW32";
const V31: [u8; 4] = *b"DW31";
const V30: [u8; 4] = *b"DW30";
const V29: [u8; 4] = *b"DW29";
const V28: [u8; 4] = *b"DW28";
const V27: [u8; 4] = *b"DW27";
const V26: [u8; 4] = *b"DW26";
const V25: [u8; 4] = *b"DW25";
const V24: [u8; 4] = *b"DW24";
const V23: [u8; 4] = *b"DW23";
const V22: [u8; 4] = *b"DW22";
const V21: [u8; 4] = *b"DW21";
const V20: [u8; 4] = *b"DW20";
const V19: [u8; 4] = *b"DW19";
const V18: [u8; 4] = *b"DW18";
const V17: [u8; 4] = *b"DW17";
const V16: [u8; 4] = *b"DW16";
const V15: [u8; 4] = *b"DW15";
const V14: [u8; 4] = *b"DW14";
const V13: [u8; 4] = *b"DW13";
const V12: [u8; 4] = *b"DW12";
const V11: [u8; 4] = *b"DW11";
const V10: [u8; 4] = *b"DW10";
const V9: [u8; 4] = *b"DW09";
const V8: [u8; 4] = *b"DW08";
const V7: [u8; 4] = *b"DW07";
const V6: [u8; 4] = *b"DW06";
const V5: [u8; 4] = *b"DW05";
const V4: [u8; 4] = *b"DW04";
const V3: [u8; 4] = *b"DW03";
const V2: [u8; 4] = *b"DW02";
const LEGACY: [u8; 4] = *b"DW01";
const BIT_BYTES: usize = (SIZE * SIZE) as usize / 8;
pub const OLD_LEN: usize = 26 + BIT_BYTES + 4;
pub const V3_LEN: usize = OLD_LEN + 1;
pub const V4_LEN: usize = V3_LEN + 2;
pub const V5_LEN: usize = V4_LEN + 4;
pub const V6_LEN: usize = V5_LEN + 6;
pub const V7_LEN: usize = V6_LEN + 10;
pub const V8_LEN: usize = V7_LEN + 6;
pub const V9_LEN: usize = V8_LEN + 8;
pub const V10_LEN: usize = V9_LEN + 10;
pub const V11_LEN: usize = V10_LEN + 11;
pub const V12_LEN: usize = V11_LEN + 1;
pub const V13_LEN: usize = V12_LEN + 4;
pub const V14_LEN: usize = V13_LEN + 8;
pub const V15_LEN: usize = V14_LEN + 4 + BIT_BYTES * 2;
pub const V16_LEN: usize = V15_LEN + 1;
pub const V17_LEN: usize = V16_LEN + 4 + BIT_BYTES * 4;
pub const V18_LEN: usize = V17_LEN + 8;
pub const V19_LEN: usize = V18_LEN + 4;
pub const V20_LEN: usize = V19_LEN + 1 + BIT_BYTES;
pub const V21_LEN: usize = V20_LEN + 8 + BIT_BYTES;
pub const V22_LEN: usize = V21_LEN + 1;
pub const V23_LEN: usize = V22_LEN + 9 + BIT_BYTES;
pub const V24_LEN: usize = V23_LEN + 5;
pub const V25_LEN: usize = V24_LEN + BIT_BYTES;
pub const V26_LEN: usize = V25_LEN + 8;
pub const V27_LEN: usize = V26_LEN + 5;
pub const V28_LEN: usize = V27_LEN + 1;
pub const V29_LEN: usize = V28_LEN + 4 + super::orchard::MAX_ORCHARD_TREES * 2;
pub const V30_LEN: usize = V29_LEN + 1;
pub const V31_LEN: usize = V30_LEN + 4 + super::garden::MAX_CUSTOM_BEDS * 2;
pub const V32_LEN: usize = V31_LEN + 4;
pub const V33_LEN: usize = V32_LEN + 1 + BIT_BYTES;
pub const V34_LEN: usize = V33_LEN + BIT_BYTES;
pub const V35_LEN: usize = V34_LEN + 2;
pub const V36_LEN: usize = V35_LEN + 1;
pub const V37_LEN: usize = V36_LEN + 1;
pub const V38_LEN: usize = V37_LEN + 4;
pub const V39_LEN: usize = V38_LEN + 4;
pub const V40_LEN: usize = V39_LEN + 10;
pub const V41_LEN: usize = V40_LEN + 1;
pub const V42_LEN: usize = V41_LEN + 8;
pub const V43_LEN: usize = V42_LEN + 4;
pub const V44_LEN: usize = V43_LEN + 12;
pub const V45_LEN: usize = V44_LEN + 5;
pub const V46_LEN: usize = V45_LEN + 4 + BIT_BYTES * 3;
pub const V47_LEN: usize = V46_LEN + 6;
pub const V48_LEN: usize = V47_LEN + 5 + BIT_BYTES * 3;
pub const V49_LEN: usize = V48_LEN + 6;
pub const V50_LEN: usize = V49_LEN + 2;
pub const V51_LEN: usize = V50_LEN + 1;
pub const V52_LEN: usize = V51_LEN + 2;
pub const V53_LEN: usize = V52_LEN + 1;
pub const V54_LEN: usize = V53_LEN + 1;
pub const V55_LEN: usize = V54_LEN + 1;
pub const V56_LEN: usize = V55_LEN + 1;
pub const V57_LEN: usize = V56_LEN + 1;
pub const V58_LEN: usize = V57_LEN + 1;
pub const V59_LEN: usize = V58_LEN + super::market::LEDGER_BYTES;
pub const V60_LEN: usize = V59_LEN + super::garden::CULTIVAR_BYTES;
pub const V61_LEN: usize = V60_LEN + 1;
pub const V62_LEN: usize = V61_LEN + super::daily_care::RECORD_BYTES;
pub const V63_LEN: usize = V62_LEN + super::fence::RECORD_BYTES;
pub const V64_LEN: usize = V63_LEN + 13;
pub const V65_LEN: usize = V64_LEN + super::mail::RECORD_BYTES;
pub const V66_LEN: usize = V65_LEN + super::trail::RECORD_BYTES;
pub const V67_LEN: usize = V66_LEN + 2;
pub const V68_LEN: usize = V67_LEN + 8;
pub const V69_LEN: usize = V68_LEN + 1;
pub const V71_LEN: usize = V69_LEN + super::catch_day::RECORD_BYTES;
pub const V72_LEN: usize = V71_LEN + 1;
pub const SAVE_LEN: usize = V72_LEN + 8;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    Length,
    Version,
    Integrity,
    Position,
    Facing,
    Harvest,
    Tool,
    Fish,
    Journal,
    Trade,
    Daily,
    Resident,
    Gift,
    Room,
    Garden,
    Tree,
    Fruit,
    Hole,
    Fossil,
    Insect,
    Orchard,
    Path,
    Furniture,
    Storage,
    Errand,
    Rock,
    Wood,
    Encoding,
    Mail,
    Trail,
    Appearance,
    CatchDay,
}
fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2166136261u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    })
}
impl World {
    /// Canonical lowercase portable snapshot, shared by native and browser.
    pub fn save_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let bytes = self.save();
        let mut out = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
        out
    }
    pub fn load_hex(value: &str) -> Result<Self, SaveError> {
        if value.len() > 8192 || !value.len().is_multiple_of(2) || !value.is_ascii() {
            return Err(SaveError::Encoding);
        }
        let mut bytes = Vec::with_capacity(value.len() / 2);
        for chunk in value.as_bytes().as_chunks::<2>().0 {
            let text = std::str::from_utf8(chunk).expect("checked ASCII");
            bytes.push(u8::from_str_radix(text, 16).map_err(|_| SaveError::Encoding)?);
        }
        Self::load(&bytes)
    }
    pub fn save(&self) -> [u8; SAVE_LEN] {
        let mut out = [0; SAVE_LEN];
        out[0..4].copy_from_slice(&HEADER);
        out[4..8].copy_from_slice(&self.seed.to_le_bytes());
        out[8..12].copy_from_slice(&self.x.to_le_bytes());
        out[12..16].copy_from_slice(&self.z.to_le_bytes());
        out[16] = self.facing.0 as i8 as u8;
        out[17] = self.facing.1 as i8 as u8;
        out[18..26].copy_from_slice(&self.tick.to_le_bytes());
        for (i, &v) in self.harvested.iter().enumerate() {
            if v {
                out[26 + i / 8] |= 1 << (i % 8);
            }
        }
        out[OLD_LEN - 4] = u8::from(self.has_rod());
        out[OLD_LEN - 3..OLD_LEN - 1]
            .copy_from_slice(&(self.pockets.fish() + self.home_storage[4]).to_le_bytes());
        out[V4_LEN - 4..V4_LEN].copy_from_slice(&self.fish_caught.to_le_bytes());
        out[V5_LEN - 4..V5_LEN - 2].copy_from_slice(&(self.sold_shells as u16).to_le_bytes());
        out[V5_LEN - 2..V5_LEN + 2].copy_from_slice(&self.sold_fish.to_le_bytes());
        out[V6_LEN - 4..V6_LEN].copy_from_slice(&self.daily_key.to_le_bytes());
        out[V6_LEN..V6_LEN + 4].copy_from_slice(&self.shells_gathered.to_le_bytes());
        out[V6_LEN + 4..V6_LEN + 6]
            .copy_from_slice(&((self.sold_shells >> 16) as u16).to_le_bytes());
        out[V7_LEN - 4..V7_LEN - 2].copy_from_slice(&self.alder_friendship.to_le_bytes());
        out[V7_LEN - 2..V7_LEN + 2].copy_from_slice(&self.alder_chat_day.to_le_bytes());
        out[V8_LEN - 4..V8_LEN].copy_from_slice(&self.alder_gift_day.to_le_bytes());
        out[V8_LEN..V8_LEN + 4].copy_from_slice(&self.gifted_shells.to_le_bytes());
        out[V9_LEN - 4..V9_LEN - 2]
            .copy_from_slice(&(self.pockets.moonstripe() + self.home_storage[5]).to_le_bytes());
        out[V9_LEN - 2..V9_LEN + 2].copy_from_slice(&self.moonstripe_caught.to_le_bytes());
        out[V9_LEN + 2..V9_LEN + 6].copy_from_slice(&self.sold_moonstripe.to_le_bytes());
        if let Some(room) = self.room {
            out[V10_LEN - 4] = 1;
            out[V10_LEN - 3..V10_LEN + 1].copy_from_slice(&room.x.to_le_bytes());
            out[V10_LEN + 1..V10_LEN + 5].copy_from_slice(&room.z.to_le_bytes());
            out[V10_LEN + 5] = room.facing.0 as i8 as u8;
            out[V10_LEN + 6] = room.facing.1 as i8 as u8;
        }
        out[V11_LEN - 4] = self.cottage_layout;
        for (i, plot) in self.garden.iter().enumerate() {
            out[V12_LEN - 4 + i] = *plot as u8;
        }
        out[V13_LEN - 4..V13_LEN].copy_from_slice(&self.flowers_gathered.to_le_bytes());
        out[V13_LEN..V13_LEN + 4].copy_from_slice(&self.sold_flowers.to_le_bytes());
        out[V14_LEN - 4..V14_LEN].copy_from_slice(&self.tree_twigs_gathered.to_le_bytes());
        for (i, state) in self.tree_drops.iter().enumerate() {
            out[V14_LEN + i / 4] |= *state << ((i % 4) * 2);
        }
        out[V15_LEN - 4] = u8::from(self.has_can());
        out[V16_LEN - 4..V16_LEN].copy_from_slice(&self.fruit_gathered.to_le_bytes());
        for (i, state) in self.fruit_states.iter().enumerate() {
            out[V16_LEN + i / 2] |= *state << ((i % 2) * 4);
        }
        out[V17_LEN - 4..V17_LEN].copy_from_slice(&self.sold_fruit.to_le_bytes());
        out[V17_LEN..V17_LEN + 4].copy_from_slice(&self.gifted_fruit.to_le_bytes());
        out[V18_LEN - 4..V18_LEN].copy_from_slice(&self.gifted_flowers.to_le_bytes());
        out[V19_LEN - 4] = u8::from(self.has_shovel());
        for (i, hole) in self.holes.iter().enumerate() {
            if *hole {
                out[V19_LEN - 3 + i / 8] |= 1 << (i % 8);
            }
        }
        out[V20_LEN - 4..V20_LEN].copy_from_slice(&self.fossils_gathered.to_le_bytes());
        out[V20_LEN..V20_LEN + 4].copy_from_slice(&self.fossils_sold.to_le_bytes());
        for (i, found) in self.excavated.iter().enumerate() {
            if *found {
                out[V20_LEN + 4 + i / 8] |= 1 << (i % 8);
            }
        }
        out[V21_LEN - 4] = u8::from(self.fossil_donated);
        out[V22_LEN - 4] = u8::from(self.has_net());
        out[V22_LEN - 3..V22_LEN + 1].copy_from_slice(&self.insects_caught.to_le_bytes());
        out[V22_LEN + 1..V22_LEN + 5].copy_from_slice(&self.insects_sold.to_le_bytes());
        for (i, caught) in self.insect_captured.iter().enumerate() {
            if *caught {
                out[V22_LEN + 5 + i / 8] |= 1 << (i % 8);
            }
        }
        out[V23_LEN - 4] = u8::from(self.insect_donated);
        out[V23_LEN - 3..V23_LEN + 1].copy_from_slice(&self.insects_released.to_le_bytes());
        for (i, fled) in self.insect_fled.iter().enumerate() {
            if *fled {
                out[V24_LEN - 4 + i / 8] |= 1 << (i % 8);
            }
        }
        out[V25_LEN - 4..V25_LEN].copy_from_slice(&self.moths_caught.to_le_bytes());
        out[V25_LEN..V25_LEN + 4].copy_from_slice(&self.moths_sold.to_le_bytes());
        out[V26_LEN - 4] = u8::from(self.moth_donated);
        out[V26_LEN - 3..V26_LEN + 1].copy_from_slice(&self.moths_released.to_le_bytes());
        out[V27_LEN - 4] = self.fish_donations;
        out[V28_LEN - 4..V28_LEN].copy_from_slice(&self.fruit_planted.to_le_bytes());
        let mut entry = 0;
        for (i, stage) in self.orchard.iter().enumerate() {
            if *stage != 0 {
                let word = i as u16 | (u16::from(*stage) << 10);
                let at = V28_LEN + entry * 2;
                out[at..at + 2].copy_from_slice(&word.to_le_bytes());
                entry += 1;
            }
        }
        out[V29_LEN - 4] = self.potted_stage();
        out[V30_LEN - 4..V30_LEN].copy_from_slice(&self.flowers_planted.to_le_bytes());
        let mut entry = 0;
        for (i, stage) in self.custom_garden.iter().enumerate() {
            if *stage != 0 {
                let word = i as u16 | (u16::from(*stage) << 10);
                let p = V30_LEN + entry * 2;
                out[p..p + 2].copy_from_slice(&word.to_le_bytes());
                entry += 1;
            }
        }
        out[V31_LEN - 4..V31_LEN].copy_from_slice(&self.beds_removed.to_le_bytes());
        out[V32_LEN - 4] = u8::from(self.path_permit);
        for (i, path) in self.paths.iter().enumerate() {
            if *path & 1 != 0 {
                out[V32_LEN - 3 + i / 8] |= 1 << (i % 8);
            }
            if *path & 2 != 0 {
                out[V33_LEN - 4 + i / 8] |= 1 << (i % 8);
            }
        }
        out[V34_LEN - 4..V34_LEN - 2].copy_from_slice(&self.bench_location.to_le_bytes());
        out[V35_LEN - 4] = self.bench_orientation;
        out[V36_LEN - 4] = u8::from(self.cottage_expanded);
        for (i, stored) in self.home_storage.iter().take(9).enumerate() {
            let pos = V37_LEN - 4 + i * 2;
            out[pos..pos + 2].copy_from_slice(&stored.to_le_bytes());
        }
        out[V40_LEN - 4] = self.room_decor;
        out[V41_LEN - 4..V41_LEN - 2].copy_from_slice(&self.mira_site.to_le_bytes());
        out[V41_LEN - 2..V41_LEN].copy_from_slice(&self.mira_friendship.to_le_bytes());
        out[V41_LEN..V41_LEN + 4].copy_from_slice(&self.mira_chat_day.to_le_bytes());
        out[V42_LEN - 4..V42_LEN].copy_from_slice(&self.mira_gift_day.to_le_bytes());
        out[V43_LEN - 4..V43_LEN].copy_from_slice(&self.mira_errand_accepted.to_le_bytes());
        out[V43_LEN..V43_LEN + 4].copy_from_slice(&self.mira_errand_completed.to_le_bytes());
        out[V43_LEN + 4..V43_LEN + 8].copy_from_slice(&self.mira_errands.to_le_bytes());
        out[V44_LEN - 4] = self.mira_errand_kind;
        out[V44_LEN - 3..V44_LEN + 1].copy_from_slice(&self.mira_twig_errands.to_le_bytes());
        out[V45_LEN - 4..V45_LEN].copy_from_slice(&self.stones_gathered.to_le_bytes());
        for (i, &state) in self.rock_states.iter().enumerate() {
            for plane in 0..3 {
                if state & (1 << plane) != 0 {
                    out[V45_LEN + plane * BIT_BYTES + i / 8] |= 1 << (i % 8);
                }
            }
        }
        out[V46_LEN - 4..V46_LEN].copy_from_slice(&self.stones_sold.to_le_bytes());
        out[V46_LEN..V46_LEN + 2].copy_from_slice(&self.home_storage[9].to_le_bytes());
        out[V47_LEN - 4] = u8::from(self.has_axe());
        out[V47_LEN - 3..V47_LEN + 1].copy_from_slice(&self.wood_gathered.to_le_bytes());
        for (i, &state) in self.wood_states.iter().enumerate() {
            for plane in 0..3 {
                if state & (1 << plane) != 0 {
                    out[V47_LEN + 1 + plane * BIT_BYTES + i / 8] |= 1 << (i % 8);
                }
            }
        }
        out[V48_LEN - 4..V48_LEN].copy_from_slice(&self.wood_sold.to_le_bytes());
        out[V48_LEN..V48_LEN + 2].copy_from_slice(&self.home_storage[10].to_le_bytes());
        out[V49_LEN - 4..V49_LEN - 2].copy_from_slice(&self.lantern_location.to_le_bytes());
        out[V50_LEN - 4] = u8::from(self.lantern_lit);
        out[V51_LEN - 4..V51_LEN - 2].copy_from_slice(&self.milestone_claims.to_le_bytes());
        out[V52_LEN - 4] = self.wardrobe;
        out[V53_LEN - 4] = u8::from(self.pocket_upgrade_owned());
        out[V54_LEN - 4] = self.woven_rug;
        out[V55_LEN - 4] = self.rug_pose;
        out[V56_LEN - 4] = self.side_table;
        out[V57_LEN - 4] = self.window_seat;
        out[V58_LEN - 4..V59_LEN - 4].copy_from_slice(&self.market.encode());
        out[V59_LEN - 4..V60_LEN - 4].copy_from_slice(&self.encode_cultivars());
        out[V60_LEN - 4] = self.roof_finish;
        out[V61_LEN - 4..V62_LEN - 4].copy_from_slice(&self.care.encode());
        out[V62_LEN - 4..V63_LEN - 4].copy_from_slice(&self.encode_fences());
        out[V63_LEN - 4..V63_LEN].copy_from_slice(&self.copperwake_caught.to_le_bytes());
        out[V63_LEN..V63_LEN + 4].copy_from_slice(&self.copperwake_sold.to_le_bytes());
        out[V63_LEN + 4..V63_LEN + 6]
            .copy_from_slice(&(self.pockets.copperwake() + self.home_storage[11]).to_le_bytes());
        out[V63_LEN + 6..V63_LEN + 8].copy_from_slice(&self.home_storage[11].to_le_bytes());
        out[V63_LEN + 8] = u8::from(self.copperwake_donated);
        out[V64_LEN - 4..V65_LEN - 4].copy_from_slice(&self.encode_mail());
        out[V65_LEN - 4..V66_LEN - 4].copy_from_slice(&self.encode_trail());
        out[V66_LEN - 4..V67_LEN - 4].copy_from_slice(&self.appearance.to_le_bytes());
        out[V67_LEN - 4..V67_LEN].copy_from_slice(&self.mira_stone_errands.to_le_bytes());
        out[V67_LEN..V67_LEN + 4].copy_from_slice(&self.mira_wood_errands.to_le_bytes());
        out[V68_LEN - 4] = u8::from(self.north_pier);
        out[V69_LEN - 4..V71_LEN - 4].copy_from_slice(&self.encode_catch_day());
        out[V71_LEN - 4] = u8::from(self.storage_expanded);
        out[V72_LEN - 4..V72_LEN].copy_from_slice(&self.fruit_eaten.to_le_bytes());
        out[V72_LEN..V72_LEN + 4].copy_from_slice(&self.mature_transplants.to_le_bytes());
        let hash = checksum(&out[..SAVE_LEN - 4]);
        out[SAVE_LEN - 4..].copy_from_slice(&hash.to_le_bytes());
        out
    }
    pub fn load(bytes: &[u8]) -> Result<Self, SaveError> {
        let len = bytes.len();
        if len != SAVE_LEN
            && len != V72_LEN
            && len != V71_LEN
            && len != V69_LEN
            && len != V68_LEN
            && len != V67_LEN
            && len != V66_LEN
            && len != V65_LEN
            && len != V64_LEN
            && len != V63_LEN
            && len != V62_LEN
            && len != V61_LEN
            && len != V60_LEN
            && len != V59_LEN
            && len != V58_LEN
            && len != V57_LEN
            && len != V56_LEN
            && len != V55_LEN
            && len != V54_LEN
            && len != V53_LEN
            && len != V52_LEN
            && len != V51_LEN
            && len != V50_LEN
            && len != V49_LEN
            && len != V48_LEN
            && len != V47_LEN
            && len != V46_LEN
            && len != V45_LEN
            && len != V44_LEN
            && len != V43_LEN
            && len != V42_LEN
            && len != V41_LEN
            && len != V40_LEN
            && len != V39_LEN
            && len != V38_LEN
            && len != V37_LEN
            && len != V36_LEN
            && len != V35_LEN
            && len != V34_LEN
            && len != V33_LEN
            && len != V32_LEN
            && len != V31_LEN
            && len != V30_LEN
            && len != V29_LEN
            && len != V28_LEN
            && len != V27_LEN
            && len != V26_LEN
            && len != V25_LEN
            && len != V24_LEN
            && len != V23_LEN
            && len != V22_LEN
            && len != V21_LEN
            && len != V20_LEN
            && len != V19_LEN
            && len != V18_LEN
            && len != V17_LEN
            && len != V16_LEN
            && len != V15_LEN
            && len != V14_LEN
            && len != V13_LEN
            && len != V12_LEN
            && len != V11_LEN
            && len != V10_LEN
            && len != V9_LEN
            && len != V8_LEN
            && len != V7_LEN
            && len != V6_LEN
            && len != V5_LEN
            && len != V4_LEN
            && len != V3_LEN
            && len != OLD_LEN
        {
            return Err(SaveError::Length);
        }
        let legacy = bytes[..4] == LEGACY;
        if (len == OLD_LEN && !legacy && bytes[..4] != V2)
            || (len == V3_LEN && bytes[..4] != V3)
            || (len == V4_LEN && bytes[..4] != V4)
            || (len == V5_LEN && bytes[..4] != V5)
            || (len == V6_LEN && bytes[..4] != V6)
            || (len == V7_LEN && bytes[..4] != V7)
            || (len == V8_LEN && bytes[..4] != V8)
            || (len == V9_LEN && bytes[..4] != V9)
            || (len == V10_LEN && bytes[..4] != V10)
            || (len == V11_LEN && bytes[..4] != V11)
            || (len == V12_LEN && bytes[..4] != V12)
            || (len == V13_LEN && bytes[..4] != V13)
            || (len == V14_LEN && bytes[..4] != V14)
            || (len == V15_LEN && bytes[..4] != V15)
            || (len == V16_LEN && bytes[..4] != V16)
            || (len == V17_LEN && bytes[..4] != V17)
            || (len == V33_LEN && bytes[..4] != V33)
            || (len == V32_LEN && bytes[..4] != V32)
            || (len == V31_LEN && bytes[..4] != V31)
            || (len == V30_LEN && bytes[..4] != V30)
            || (len == V29_LEN && bytes[..4] != V29)
            || (len == V28_LEN && bytes[..4] != V28)
            || (len == V27_LEN && bytes[..4] != V27)
            || (len == V26_LEN && bytes[..4] != V26)
            || (len == V25_LEN && bytes[..4] != V25)
            || (len == V24_LEN && bytes[..4] != V24)
            || (len == V23_LEN && bytes[..4] != V23)
            || (len == V22_LEN && bytes[..4] != V22)
            || (len == V21_LEN && bytes[..4] != V21)
            || (len == V20_LEN && bytes[..4] != V20)
            || (len == V19_LEN && bytes[..4] != V19)
            || (len == V18_LEN && bytes[..4] != V18)
            || (len == V34_LEN && bytes[..4] != V34)
            || (len == V35_LEN && bytes[..4] != V35)
            || (len == V36_LEN && bytes[..4] != V36)
            || (len == V37_LEN && bytes[..4] != V37)
            || (len == V38_LEN && bytes[..4] != V38)
            || (len == V39_LEN && bytes[..4] != V39)
            || (len == V40_LEN && bytes[..4] != V40)
            || (len == V41_LEN && bytes[..4] != V41)
            || (len == V42_LEN && bytes[..4] != V42)
            || (len == V43_LEN && bytes[..4] != V43)
            || (len == V44_LEN && bytes[..4] != V44)
            || (len == V45_LEN && bytes[..4] != V45)
            || (len == V46_LEN && bytes[..4] != V46)
            || (len == V47_LEN && bytes[..4] != V47)
            || (len == V48_LEN && bytes[..4] != V48)
            || (len == V49_LEN && bytes[..4] != V49)
            || (len == V50_LEN && bytes[..4] != V50)
            || (len == V51_LEN && bytes[..4] != V51)
            || (len == V52_LEN && bytes[..4] != V52)
            || (len == V53_LEN && bytes[..4] != V53)
            || (len == V54_LEN && bytes[..4] != V54)
            || (len == V55_LEN && bytes[..4] != V55)
            || (len == V56_LEN && bytes[..4] != V56)
            || (len == V57_LEN && bytes[..4] != V57)
            || (len == V58_LEN && bytes[..4] != V58)
            || (len == V59_LEN && bytes[..4] != V59)
            || (len == V60_LEN && bytes[..4] != V60)
            || (len == V61_LEN && bytes[..4] != V61)
            || (len == V62_LEN && bytes[..4] != V62)
            || (len == V63_LEN && bytes[..4] != V63)
            || (len == V64_LEN && bytes[..4] != V64)
            || (len == V65_LEN && bytes[..4] != V65)
            || (len == V66_LEN && bytes[..4] != V66)
            || (len == V67_LEN && bytes[..4] != V67)
            || (len == V68_LEN && bytes[..4] != V68)
            || (len == V69_LEN && bytes[..4] != V69)
            || (len == V71_LEN && bytes[..4] != V71 && bytes[..4] != V70)
            || (len == V72_LEN && bytes[..4] != V72)
            || (len == SAVE_LEN && bytes[..4] != HEADER)
        {
            return Err(SaveError::Version);
        }
        let at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        if checksum(&bytes[..len - 4]) != at(len - 4) {
            return Err(SaveError::Integrity);
        }
        let rod = if len >= V3_LEN {
            match bytes[OLD_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Tool),
            }
        } else {
            false
        };
        let mut fish = if len >= V4_LEN {
            u16::from_le_bytes(bytes[OLD_LEN - 3..OLD_LEN - 1].try_into().unwrap())
        } else {
            0
        };
        if fish > 0 && !rod {
            return Err(SaveError::Fish);
        }
        let catches = if len >= V5_LEN {
            at(V4_LEN - 4)
        } else {
            u32::from(fish)
        };
        if catches < u32::from(fish) || (catches > 0 && !rod) {
            return Err(SaveError::Journal);
        }
        let mut w = Self::new(at(4));
        if len == SAVE_LEN {
            w.fruit_eaten = at(V72_LEN - 4);
            w.mature_transplants = at(V72_LEN);
            if w.mature_transplants > w.fruit_eaten
                || w.transplant_charges() > super::fruit::MAX_TRANSPLANT_CHARGES
            {
                return Err(SaveError::Fruit);
            }
        }
        if len >= V72_LEN {
            w.storage_expanded = match bytes[V71_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Storage),
            };
        }
        if len >= V69_LEN {
            w.north_pier = match bytes[V68_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Room),
            };
        }

        let copperwake = if len >= V64_LEN {
            w.copperwake_caught = at(V63_LEN - 4);
            w.copperwake_sold = at(V63_LEN);
            let total = u16::from_le_bytes(bytes[V63_LEN + 4..V63_LEN + 6].try_into().unwrap());
            w.home_storage[11] =
                u16::from_le_bytes(bytes[V63_LEN + 6..V63_LEN + 8].try_into().unwrap());
            w.copperwake_donated = match bytes[V63_LEN + 8] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Trade),
            };
            if (w.copperwake_caught > 0 && !rod)
                || u64::from(w.copperwake_sold) + u64::from(w.copperwake_donated) + u64::from(total)
                    > u64::from(w.copperwake_caught)
            {
                return Err(SaveError::Trade);
            }
            total
                .checked_sub(w.home_storage[11])
                .ok_or(SaveError::Storage)?
        } else {
            0
        };

        if len >= V43_LEN {
            w.mira_gift_day = at(V42_LEN - 4);
        }
        w.fish_caught = catches;
        if len >= V44_LEN {
            w.mira_errand_accepted = at(V43_LEN - 4);
            w.mira_errand_completed = at(V43_LEN);
            w.mira_errands = at(V43_LEN + 4);
            w.mira_errand_kind = u8::from(w.mira_errand_accepted != 0);
        }
        if len >= V45_LEN {
            w.mira_errand_kind = bytes[V44_LEN - 4];
            w.mira_twig_errands = at(V44_LEN - 3);
            if w.mira_errand_kind > if len >= V68_LEN { 4 } else { 2 }
                || (w.mira_errand_kind == 0) != (w.mira_errand_accepted == 0)
                || w.mira_twig_errands > w.mira_errands
            {
                return Err(SaveError::Errand);
            }
        }
        if len >= V68_LEN {
            w.mira_stone_errands = at(V67_LEN - 4);
            w.mira_wood_errands = at(V67_LEN);
            if u64::from(w.mira_twig_errands)
                + u64::from(w.mira_stone_errands)
                + u64::from(w.mira_wood_errands)
                > u64::from(w.mira_errands)
            {
                return Err(SaveError::Errand);
            }
        }
        if len >= V6_LEN {
            w.sold_shells = u32::from(u16::from_le_bytes(
                bytes[V5_LEN - 4..V5_LEN - 2].try_into().unwrap(),
            ));
            w.sold_fish = at(V5_LEN - 2);
        }
        if len >= V7_LEN {
            w.daily_key = at(V6_LEN - 4);
            if !super::calendar::CivilTime::valid_day_key(w.daily_key) {
                return Err(SaveError::Daily);
            }
            w.shells_gathered = at(V6_LEN);
            w.sold_shells |= u32::from(u16::from_le_bytes(
                bytes[V6_LEN + 4..V6_LEN + 6].try_into().unwrap(),
            )) << 16;
        }
        if len >= V63_LEN {
            w.fence_owned = match bytes[V62_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Furniture),
            };
        }
        if len >= V62_LEN {
            w.care = super::daily_care::Ledger::decode(
                bytes[V61_LEN - 4..V62_LEN - 4].try_into().unwrap(),
            )
            .ok_or(SaveError::Journal)?;
        }
        if len >= V59_LEN {
            w.market =
                super::market::Ledger::decode(bytes[V58_LEN - 4..V59_LEN - 4].try_into().unwrap());
            if !w.market.valid(w.daily_key) {
                return Err(SaveError::Trade);
            }
        }
        if len >= V8_LEN {
            w.alder_friendship =
                u16::from_le_bytes(bytes[V7_LEN - 4..V7_LEN - 2].try_into().unwrap());
            w.alder_chat_day = at(V7_LEN - 2);
            if w.alder_friendship > 100
                || !super::calendar::CivilTime::valid_day_key(w.alder_chat_day)
                || w.alder_chat_day > w.daily_key
                || (w.alder_friendship == 0) != (w.alder_chat_day == 0)
            {
                return Err(SaveError::Resident);
            }
        }
        if len >= V18_LEN {
            w.sold_fruit = at(V17_LEN - 4);
            w.gifted_fruit = at(V17_LEN);
        }
        if len >= V19_LEN {
            w.gifted_flowers = at(V18_LEN - 4);
        }
        if len >= V9_LEN {
            w.alder_gift_day = at(V8_LEN - 4);
            w.gifted_shells = at(V8_LEN);
            if !super::calendar::CivilTime::valid_day_key(w.alder_gift_day)
                || w.alder_gift_day > w.alder_chat_day
                || (w.gifted_shells == 0 && w.gifted_fruit == 0 && w.gifted_flowers == 0)
                    != (w.alder_gift_day == 0 && w.mira_gift_day == 0)
            {
                return Err(SaveError::Gift);
            }
        }
        let mut moonstripe = if len >= V10_LEN {
            w.moonstripe_caught = at(V9_LEN - 2);
            w.sold_moonstripe = at(V9_LEN + 2);
            u16::from_le_bytes(bytes[V9_LEN - 4..V9_LEN - 2].try_into().unwrap())
        } else {
            0
        };
        if w.moonstripe_caught > 0 && !rod {
            return Err(SaveError::Journal);
        }
        if len >= V28_LEN {
            w.fish_donations = bytes[V27_LEN - 4];
            if w.fish_donations > 3 {
                return Err(SaveError::Trade);
            }
        }
        if u64::from(w.sold_moonstripe) + u64::from(moonstripe) + u64::from(w.fish_donated(5))
            > u64::from(w.moonstripe_caught)
        {
            return Err(SaveError::Trade);
        }
        if u64::from(w.sold_fish) + u64::from(fish) + u64::from(w.fish_donated(4))
            > u64::from(catches)
        {
            return Err(SaveError::Trade);
        }
        w.x = at(8) as i32;
        w.z = at(12) as i32;
        if !(0..SIZE * TILE).contains(&w.x)
            || !(0..SIZE * TILE).contains(&w.z)
            || !w.passable(w.x, w.z)
        {
            return Err(SaveError::Position);
        }
        w.facing = (i32::from(bytes[16] as i8), i32::from(bytes[17] as i8));
        if !(-1..=1).contains(&w.facing.0) || !(-1..=1).contains(&w.facing.1) || w.facing == (0, 0)
        {
            return Err(SaveError::Facing);
        }
        w.tick = u64::from_le_bytes(bytes[18..26].try_into().unwrap());
        let (mut shells, mut twigs) = (0u16, 0u16);
        for i in 0..w.harvested.len() {
            if bytes[26 + i / 8] & (1 << (i % 8)) != 0 {
                match w.cell(i as i32 % SIZE, i as i32 / SIZE).feature {
                    Feature::Shell => shells += 1,
                    Feature::Twig if !legacy => {
                        if len == OLD_LEN && i == (15 * SIZE + 15) as usize {
                            return Err(SaveError::Harvest);
                        }
                        twigs += 1;
                    }
                    _ => return Err(SaveError::Harvest),
                }
                w.harvested[i] = true;
            }
        }
        let potted = if len >= V30_LEN {
            let stage = bytes[V29_LEN - 4];
            if stage > 4 || (stage == 4 && w.mature_transplants == 0) {
                return Err(SaveError::Orchard);
            }
            stage
        } else {
            0
        };
        if len >= V29_LEN {
            w.fruit_planted = at(V28_LEN - 4);
            let mut count = 0u32;
            let mut last = None;
            for entry in 0..super::orchard::MAX_ORCHARD_TREES {
                let pos = V28_LEN + entry * 2;
                let word = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
                if word == 0 {
                    continue;
                }
                let i = usize::from(word & 1023);
                let stage = (word >> 10) as u8;
                if !(1..=4).contains(&stage)
                    || entry != count as usize
                    || last.is_some_and(|prior| i <= prior)
                    || w.daily_key == 0
                    || !w.plantable_tile(i as i32 % SIZE, i as i32 / SIZE)
                {
                    return Err(SaveError::Orchard);
                }
                w.orchard[i] = stage;
                count += 1;
                last = Some(i);
            }
            if count + u32::from(potted != 0) != w.fruit_planted || !w.passable(w.x, w.z) {
                return Err(SaveError::Orchard);
            }
        }
        if len >= V32_LEN {
            w.beds_removed = at(V31_LEN - 4);
        }
        if len >= V31_LEN {
            w.flowers_planted = at(V30_LEN - 4);
            let mut count = 0;
            let mut last = None;
            for entry in 0..super::garden::MAX_CUSTOM_BEDS {
                let p = V30_LEN + entry * 2;
                let word = u16::from_le_bytes([bytes[p], bytes[p + 1]]);
                if word == 0 {
                    continue;
                }
                let i = usize::from(word & 1023);
                let stage = (word >> 10) as u8;
                if !(1..=4).contains(&stage)
                    || entry != count as usize
                    || last.is_some_and(|prior| i <= prior)
                    || w.daily_key == 0
                    || !w.custom_bed_tile(i as i32 % SIZE, i as i32 / SIZE)
                {
                    return Err(SaveError::Garden);
                }
                w.custom_garden[i] = stage;
                count += 1;
                last = Some(i);
            }
            if w.flowers_planted.checked_sub(w.beds_removed) != Some(count) {
                return Err(SaveError::Garden);
            }
        }
        if len >= V15_LEN {
            w.tree_twigs_gathered = at(V14_LEN - 4);
            let mut collected = 0u32;
            for i in 0..w.tree_drops.len() {
                let state = (bytes[V14_LEN + i / 4] >> ((i % 4) * 2)) & 3;
                if state != 0 {
                    if state > 2
                        || w.daily_key == 0
                        || w.cell(i as i32 % SIZE, i as i32 / SIZE).feature != Feature::Tree
                    {
                        return Err(SaveError::Tree);
                    }
                    if state == 2 {
                        collected += 1;
                    }
                    w.tree_drops[i] = state;
                }
            }
            if collected > w.tree_twigs_gathered || (w.tree_twigs_gathered > 0 && w.daily_key == 0)
            {
                return Err(SaveError::Tree);
            }
        }
        let total_twigs = u32::from(twigs)
            .checked_add(w.tree_twigs_gathered)
            .ok_or(SaveError::Tree)?;
        twigs = u16::try_from(
            total_twigs
                .checked_sub(w.mira_twig_errands)
                .ok_or(SaveError::Errand)?,
        )
        .map_err(|_| SaveError::Tree)?;
        // Only validated harvested tiles and the tree branch ledger contribute to retained twigs.
        if rod {
            twigs = twigs
                .checked_sub(super::crafting::ROD_COST)
                .ok_or(SaveError::Tool)?;
        }
        let can = if len >= V16_LEN {
            match bytes[V15_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Tool),
            }
        } else {
            false
        };
        if can {
            twigs = twigs
                .checked_sub(super::crafting::CAN_COST)
                .ok_or(SaveError::Tool)?;
        }
        let shovel = if len >= V20_LEN {
            match bytes[V19_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Tool),
            }
        } else {
            false
        };
        if w.mature_transplants != 0 && w.fruit_planted == 0 {
            return Err(SaveError::Orchard);
        }
        if (w.fruit_planted > 0 || w.flowers_planted > 0) && !shovel {
            return Err(SaveError::Orchard);
        }
        if shovel {
            twigs = twigs
                .checked_sub(super::crafting::SHOVEL_COST)
                .ok_or(SaveError::Tool)?;
        }
        if len >= V20_LEN {
            for i in 0..w.holes.len() {
                if bytes[V19_LEN - 3 + i / 8] & (1 << (i % 8)) != 0 {
                    if !shovel
                        || w.daily_key == 0
                        || !w.diggable_tile(i as i32 % SIZE, i as i32 / SIZE)
                    {
                        return Err(SaveError::Hole);
                    }
                    w.holes[i] = true;
                }
            }
            if !w.passable(w.x, w.z) {
                return Err(SaveError::Hole);
            }
        }
        if len < V7_LEN {
            w.shells_gathered = u32::from(shells);
        }
        if w.shells_gathered < u32::from(shells) {
            return Err(SaveError::Daily);
        }
        if w.shell_disposed() > u64::from(w.shells_gathered) {
            return Err(SaveError::Trade);
        }
        shells = u16::try_from(
            u64::from(w.shells_gathered)
                .checked_sub(w.shell_disposed())
                .ok_or(SaveError::Trade)?,
        )
        .map_err(|_| SaveError::Trade)?;
        if len >= V14_LEN {
            w.flowers_gathered = at(V13_LEN - 4);
            w.sold_flowers = at(V13_LEN);
            if w.flowers_gathered > 0 && w.daily_key == 0 {
                return Err(SaveError::Garden);
            }
        }
        let mut flowers = u16::try_from(
            u64::from(w.flowers_gathered)
                .checked_sub(
                    u64::from(w.sold_flowers)
                        + u64::from(w.gifted_flowers)
                        + u64::from(w.flowers_planted),
                )
                .ok_or(SaveError::Trade)?,
        )
        .map_err(|_| SaveError::Trade)?;
        if len >= V17_LEN {
            w.fruit_gathered = at(V16_LEN - 4);
            let mut collected_pending = 0;
            for i in 0..w.fruit_states.len() {
                let state = (bytes[V16_LEN + i / 2] >> ((i % 2) * 4)) & 15;
                if state != 0 {
                    if state > 7
                        || w.daily_key == 0
                        || !w.fruit_tree(i as i32 % SIZE, i as i32 / SIZE)
                    {
                        return Err(SaveError::Fruit);
                    }
                    if state & 4 == 0 {
                        collected_pending += 1;
                    }
                    w.fruit_states[i] = state;
                }
            }
            if collected_pending > w.fruit_gathered || (w.fruit_gathered > 0 && w.daily_key == 0) {
                return Err(SaveError::Fruit);
            }
        }
        let mut fruit = u16::try_from(
            u64::from(w.fruit_gathered)
                .checked_sub(w.fruit_disposed())
                .ok_or(SaveError::Fruit)?,
        )
        .map_err(|_| SaveError::Fruit)?;
        if len >= V21_LEN {
            w.fossils_gathered = at(V20_LEN - 4);
            w.fossils_sold = at(V20_LEN);
            let mut found = 0;
            for i in 0..w.excavated.len() {
                if bytes[V20_LEN + 4 + i / 8] & (1 << (i % 8)) != 0 {
                    if !w.fossil_site(i as i32 % SIZE, i as i32 / SIZE) {
                        return Err(SaveError::Fossil);
                    }
                    w.excavated[i] = true;
                    found += 1;
                }
            }
            if found > w.fossils_gathered
                || (w.fossils_gathered > 0 && (!shovel || w.daily_key == 0))
            {
                return Err(SaveError::Fossil);
            }
        }
        if len >= V22_LEN {
            w.fossil_donated = match bytes[V21_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Fossil),
            };
        }
        let mut fossils = u16::try_from(
            u64::from(w.fossils_gathered)
                .checked_sub(u64::from(w.fossils_sold) + u64::from(w.fossil_donated))
                .ok_or(SaveError::Fossil)?,
        )
        .map_err(|_| SaveError::Fossil)?;
        let net = if len >= V23_LEN {
            match bytes[V22_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Tool),
            }
        } else {
            false
        };
        if net {
            twigs = twigs
                .checked_sub(super::crafting::NET_COST)
                .ok_or(SaveError::Tool)?;
        }
        if len >= V26_LEN {
            w.moths_caught = at(V25_LEN - 4);
            w.moths_sold = at(V25_LEN);
        }
        if len >= V23_LEN {
            w.insects_caught = at(V22_LEN - 3);
            w.insects_sold = at(V22_LEN + 1);
            let mut captured = 0;
            let mut moths = 0;
            for i in 0..w.insect_captured.len() {
                if bytes[V22_LEN + 5 + i / 8] & (1 << (i % 8)) != 0 {
                    match w.tree_insect_kind(i as i32 % SIZE, i as i32 / SIZE) {
                        1 => captured += 1,
                        2 => moths += 1,
                        _ => return Err(SaveError::Insect),
                    }
                    w.insect_captured[i] = true;
                }
            }
            if captured > w.insects_caught
                || moths > w.moths_caught
                || ((w.insects_caught > 0 || w.moths_caught > 0) && (!net || w.daily_key == 0))
            {
                return Err(SaveError::Insect);
            }
        }
        if len >= V24_LEN {
            w.insect_donated = match bytes[V23_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Insect),
            };
            w.insects_released = at(V23_LEN - 3);
        }
        if len >= V25_LEN {
            for i in 0..w.insect_fled.len() {
                if bytes[V24_LEN - 4 + i / 8] & (1 << (i % 8)) != 0 {
                    if !w.insect_tree(i as i32 % SIZE, i as i32 / SIZE) || w.insect_captured[i] {
                        return Err(SaveError::Insect);
                    }
                    w.insect_fled[i] = true;
                    w.insect_fled_count += 1;
                }
            }
        }
        let mut insects = u16::try_from(
            u64::from(w.insects_caught)
                .checked_sub(w.insect_disposed())
                .ok_or(SaveError::Insect)?,
        )
        .map_err(|_| SaveError::Insect)?;
        if len >= V27_LEN {
            w.moth_donated = match bytes[V26_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Insect),
            };
            w.moths_released = at(V26_LEN - 3);
        }
        let mut moths = u16::try_from(
            u64::from(w.moths_caught)
                .checked_sub(w.moth_disposed())
                .ok_or(SaveError::Insect)?,
        )
        .map_err(|_| SaveError::Insect)?;
        if len >= V47_LEN {
            w.stones_sold = at(V46_LEN - 4);
            w.home_storage[9] = u16::from_le_bytes([bytes[V46_LEN], bytes[V46_LEN + 1]]);
        }
        if len >= V49_LEN {
            w.wood_sold = at(V48_LEN - 4);
            w.home_storage[10] = u16::from_le_bytes([bytes[V48_LEN], bytes[V48_LEN + 1]]);
        }
        if len >= V38_LEN {
            let count = if len >= V40_LEN {
                9
            } else if len >= V39_LEN {
                4
            } else {
                2
            };
            for (i, stored) in w.home_storage.iter_mut().take(count).enumerate() {
                let pos = V37_LEN - 4 + i * 2;
                *stored = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            }
            if w.home_storage.iter().map(|&v| u32::from(v)).sum::<u32>()
                > u32::from(w.storage_capacity())
            {
                return Err(SaveError::Storage);
            }
            shells = shells
                .checked_sub(w.home_storage[0])
                .ok_or(SaveError::Storage)?;
            twigs = twigs
                .checked_sub(w.home_storage[1])
                .ok_or(SaveError::Storage)?;
            flowers = flowers
                .checked_sub(w.home_storage[2])
                .ok_or(SaveError::Storage)?;
            fruit = fruit
                .checked_sub(w.home_storage[3])
                .ok_or(SaveError::Storage)?;
            fish = fish
                .checked_sub(w.home_storage[4])
                .ok_or(SaveError::Storage)?;
            moonstripe = moonstripe
                .checked_sub(w.home_storage[5])
                .ok_or(SaveError::Storage)?;
            fossils = fossils
                .checked_sub(w.home_storage[6])
                .ok_or(SaveError::Storage)?;
            insects = insects
                .checked_sub(w.home_storage[7])
                .ok_or(SaveError::Storage)?;
            moths = moths
                .checked_sub(w.home_storage[8])
                .ok_or(SaveError::Storage)?;
        }
        if len >= V46_LEN {
            w.stones_gathered = at(V45_LEN - 4);
            let mut today = 0u32;
            for i in 0..w.rock_states.len() {
                let mut state = 0u8;
                for plane in 0..3 {
                    state |= ((bytes[V45_LEN + plane * BIT_BYTES + i / 8] >> (i % 8)) & 1) << plane;
                }
                if state != 0 {
                    if state & 3 == 0
                        || w.daily_key == 0
                        || !shovel
                        || w.cell(i as i32 % SIZE, i as i32 / SIZE).feature != Feature::Stone
                    {
                        return Err(SaveError::Rock);
                    }
                    today += u32::from(state & 3) - u32::from(state & 4 != 0);
                    w.rock_states[i] = state;
                }
            }
            if today > w.stones_gathered || (w.stones_gathered != 0 && !shovel) {
                return Err(SaveError::Rock);
            }
        }
        let axe = if len >= V48_LEN {
            match bytes[V47_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Tool),
            }
        } else {
            false
        };
        if axe {
            twigs = twigs
                .checked_sub(super::crafting::AXE_TWIG_COST)
                .ok_or(SaveError::Tool)?;
        }
        if len >= V48_LEN {
            w.wood_gathered = at(V47_LEN - 3);
            let mut today = 0u32;
            for i in 0..w.wood_states.len() {
                let mut state = 0u8;
                for plane in 0..3 {
                    state |=
                        ((bytes[V47_LEN + 1 + plane * BIT_BYTES + i / 8] >> (i % 8)) & 1) << plane;
                }
                if state != 0 {
                    if state & 3 == 0
                        || w.daily_key == 0
                        || !axe
                        || w.cell(i as i32 % SIZE, i as i32 / SIZE).feature != Feature::Tree
                    {
                        return Err(SaveError::Wood);
                    }
                    today += u32::from(state & 3) - u32::from(state & 4 != 0);
                    w.wood_states[i] = state;
                }
            }
            if today > w.wood_gathered || (w.wood_gathered != 0 && !axe) {
                return Err(SaveError::Wood);
            }
        }
        let lantern = if len >= V50_LEN {
            u16::from_le_bytes([bytes[V49_LEN - 4], bytes[V49_LEN - 3]])
        } else {
            0
        };
        let wood = u16::try_from(
            u64::from(w.wood_gathered)
                .checked_sub(
                    u64::from(w.wood_sold)
                        + u64::from(w.home_storage[10])
                        + u64::from(w.mira_wood_errands)
                        + u64::from(lantern != 0) * u64::from(super::furniture::LANTERN_WOOD),
                )
                .ok_or(SaveError::Wood)?,
        )
        .map_err(|_| SaveError::Wood)?;
        let stones = u16::try_from(
            u64::from(w.stones_gathered)
                .checked_sub(
                    u64::from(w.stones_sold)
                        + u64::from(w.home_storage[9])
                        + u64::from(w.mira_stone_errands)
                        + u64::from(axe) * u64::from(super::crafting::AXE_STONE_COST)
                        + u64::from(lantern != 0) * u64::from(super::furniture::LANTERN_STONE),
                )
                .ok_or(SaveError::Rock)?,
        )
        .map_err(|_| SaveError::Rock)?;
        let expanded = if len >= V54_LEN {
            match bytes[V53_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Journal),
            }
        } else {
            false
        };
        w.pockets = super::pockets::Pockets::from_validated_harvest(
            shells,
            twigs,
            (rod, can, shovel, net, axe, expanded),
            fish,
            moonstripe,
            flowers,
            (fruit, fossils, insects, moths, potted, stones, wood),
        )
        .ok_or(SaveError::Fish)?;
        if copperwake > 0
            && !w
                .pockets
                .insert(super::pockets::Item::Copperwake, copperwake)
        {
            return Err(SaveError::Fish);
        }
        if len >= V37_LEN {
            w.cottage_expanded = match bytes[V36_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Room),
            };
        }
        if !w.cottage_expanded && (w.home_storage != [0; 12] || w.storage_expanded) {
            return Err(SaveError::Storage);
        }
        if len >= V12_LEN {
            w.cottage_layout = bytes[V11_LEN - 4];
            if w.cottage_layout > 1 {
                return Err(SaveError::Room);
            }
        }
        if len >= V11_LEN {
            match bytes[V10_LEN - 4] {
                0 if bytes[V10_LEN - 3..V10_LEN + 7].iter().all(|&b| b == 0) => (),
                1 if w.interact() == super::Action::House => {
                    w.room = Some(
                        super::room::Room::from_saved(
                            at(V10_LEN - 3) as i32,
                            at(V10_LEN + 1) as i32,
                            (
                                i32::from(bytes[V10_LEN + 5] as i8),
                                i32::from(bytes[V10_LEN + 6] as i8),
                            ),
                            w.room_layout(),
                        )
                        .ok_or(SaveError::Room)?,
                    );
                }
                _ => return Err(SaveError::Room),
            }
        }
        if len >= V13_LEN {
            for (i, plot) in w.garden.iter_mut().enumerate() {
                *plot =
                    super::garden::Plot::decode(bytes[V12_LEN - 4 + i]).ok_or(SaveError::Garden)?;
                if *plot != super::garden::Plot::Empty && w.daily_key == 0 {
                    return Err(SaveError::Garden);
                }
            }
        }
        // All retained catches, tools, and earnings ledgers are decoded before
        // testing purchases: a legitimate event reward can pay for a bench or path permit.
        if len >= V71_LEN
            && !w.decode_catch_day(bytes[V69_LEN - 4..V71_LEN - 4].try_into().unwrap())
        {
            return Err(SaveError::CatchDay);
        }
        if w.catch_day_rewards() != 0
            && w.gross_earnings()
                .saturating_sub(u64::from(w.catch_day_rewards()) * super::catch_day::REWARD)
                < super::pier::NORTHLIGHT_COST
        {
            return Err(SaveError::CatchDay);
        }
        if len >= V33_LEN {
            w.path_permit = match bytes[V32_LEN - 4] {
                0 => false,
                1 => true,
                _ => return Err(SaveError::Path),
            };
            if w.path_permit && w.gross_earnings() < super::paths::PATH_PERMIT_COST {
                return Err(SaveError::Path);
            }
            for i in 0..w.paths.len() {
                let low = (bytes[V32_LEN - 3 + i / 8] >> (i % 8)) & 1;
                let high = if len >= V34_LEN {
                    (bytes[V33_LEN - 4 + i / 8] >> (i % 8)) & 1
                } else {
                    0
                };
                let style = low | (high << 1);
                if style != 0 {
                    if !w.path_permit || !w.pathable_tile(i as i32 % SIZE, i as i32 / SIZE) {
                        return Err(SaveError::Path);
                    }
                    w.paths[i] = style;
                }
            }
        }
        if len >= V35_LEN {
            let location = u16::from_le_bytes([bytes[V34_LEN - 4], bytes[V34_LEN - 3]]);
            if location != 0 {
                if w.balance() < super::furniture::BENCH_COST {
                    return Err(SaveError::Furniture);
                }
                if location == 1 {
                    if !w.pockets.store_bench() {
                        return Err(SaveError::Furniture);
                    }
                } else {
                    let tile = i32::from(location) - 2;
                    if tile >= SIZE * SIZE || !w.benchable_tile(tile % SIZE, tile / SIZE) {
                        return Err(SaveError::Furniture);
                    }
                }
                w.bench_location = location;
                if !w.passable(w.x, w.z) {
                    return Err(SaveError::Furniture);
                }
            }
        }
        if len >= V36_LEN {
            let orientation = bytes[V35_LEN - 4];
            if orientation > 3 || (orientation != 0 && w.bench_location == 0) {
                return Err(SaveError::Furniture);
            }
            w.bench_orientation = orientation;
        }
        if len >= V41_LEN {
            w.room_decor = bytes[V40_LEN - 4];
            if w.room_decor > 3 {
                return Err(SaveError::Room);
            }
        }
        if len >= V55_LEN {
            w.woven_rug = bytes[V54_LEN - 4];
            if w.woven_rug > 3 {
                return Err(SaveError::Room);
            }
        }
        if len >= V56_LEN {
            w.rug_pose = bytes[V55_LEN - 4];
            if !w.valid_rug_pose(u32::from(w.rug_pose)) {
                return Err(SaveError::Room);
            }
        }
        if len >= V57_LEN {
            w.side_table = bytes[V56_LEN - 4];
        }
        if len >= V58_LEN {
            w.window_seat = bytes[V57_LEN - 4];
        }
        if !w.valid_side_table(w.side_table(), w.room_layout())
            || !w.valid_window_seat(w.window_seat(), w.room_layout())
        {
            return Err(SaveError::Room);
        }
        if len >= V60_LEN
            && !w.decode_cultivars(bytes[V59_LEN - 4..V60_LEN - 4].try_into().unwrap())
        {
            return Err(SaveError::Garden);
        }
        if len >= V61_LEN {
            let finish = bytes[V60_LEN - 4];
            if finish > 3 || (finish != 0 && !w.cottage_expanded()) {
                return Err(SaveError::Room);
            }
            w.roof_finish = finish;
        }
        if w.gross_earnings() < w.purchase_total() {
            return Err(SaveError::Room);
        }
        if len >= V42_LEN {
            let site = u16::from_le_bytes([bytes[V41_LEN - 4], bytes[V41_LEN - 3]]);
            w.mira_friendship = u16::from_le_bytes([bytes[V41_LEN - 2], bytes[V41_LEN - 1]]);
            w.mira_chat_day = at(V41_LEN);
            if site != 0 {
                let tile = i32::from(site) - 1;
                if !w.cottage_expanded() || !w.mira_site_valid(tile % SIZE, tile / SIZE) {
                    return Err(SaveError::Resident);
                }
                w.mira_site = site;
            } else if w.mira_friendship != 0 || w.mira_chat_day != 0 {
                return Err(SaveError::Resident);
            }
            if w.mira_friendship > 100
                || !super::calendar::CivilTime::valid_day_key(w.mira_chat_day)
                || w.mira_chat_day > w.daily_key
                || (w.mira_friendship == 0) != (w.mira_chat_day == 0)
            {
                return Err(SaveError::Resident);
            }
        }
        if !super::calendar::CivilTime::valid_day_key(w.mira_gift_day)
            || w.mira_gift_day > w.mira_chat_day
        {
            return Err(SaveError::Gift);
        }
        let gift_total =
            u64::from(w.gifted_shells) + u64::from(w.gifted_flowers) + u64::from(w.gifted_fruit);
        if gift_total < u64::from(w.alder_gift_day != 0) + u64::from(w.mira_gift_day != 0) {
            return Err(SaveError::Gift);
        }
        // New material requests must have been available on the accepted day.
        match w.mira_errand_kind {
            3 if !shovel || !matches!(w.mira_errand_accepted % 100, 7 | 21) => {
                return Err(SaveError::Errand);
            }
            4 if !axe || !matches!(w.mira_errand_accepted % 100, 14 | 28) => {
                return Err(SaveError::Errand);
            }
            _ => {}
        }
        if !super::calendar::CivilTime::valid_day_key(w.mira_errand_accepted)
            || !super::calendar::CivilTime::valid_day_key(w.mira_errand_completed)
            || w.mira_errand_accepted > w.mira_chat_day
            || w.mira_errand_completed > w.mira_errand_accepted
            || (w.mira_errands == 0) != (w.mira_errand_completed == 0)
            || (w.mira_errands != 0
                && w.gross_earnings() - w.mira_reward_total() < super::room::EXPANSION_COST)
        {
            return Err(SaveError::Errand);
        }
        if lantern == 1 {
            if !w.pockets.store_lantern() {
                return Err(SaveError::Furniture);
            }
        } else if lantern > 1 {
            let tile = i32::from(lantern) - 2;
            if tile >= SIZE * SIZE
                || (tile % SIZE, tile / SIZE) == (13, 14)
                || !w.benchable_tile(tile % SIZE, tile / SIZE)
            {
                return Err(SaveError::Furniture);
            }
        }
        w.lantern_location = lantern;
        if len >= V51_LEN {
            w.lantern_lit = match bytes[V50_LEN - 4] {
                0 => false,
                1 if lantern > 1 => true,
                _ => return Err(SaveError::Furniture),
            };
        }
        if !w.passable(w.x, w.z) {
            return Err(SaveError::Furniture);
        }
        if len >= V52_LEN {
            w.milestone_claims = u16::from_le_bytes([bytes[V51_LEN - 4], bytes[V51_LEN - 3]]);
            // Earlier catalogs never recognized any of the five new bits.
            if bytes[..4] != HEADER
                && bytes[..4] != V72
                && bytes[..4] != V71
                && w.milestone_claims() & !1023 != 0
            {
                return Err(SaveError::Journal);
            }
        }
        if len >= V53_LEN {
            w.wardrobe = bytes[V52_LEN - 4];
            if w.wardrobe > 4 || (w.wardrobe != 0 && w.milestone_claims == 0) {
                return Err(SaveError::Journal);
            }
        }
        if w.milestone_claims.count_ones() < w.stamp_spent() {
            return Err(SaveError::Journal);
        }
        if len >= V63_LEN && !w.load_fences(bytes[V62_LEN - 4..V63_LEN - 4].try_into().unwrap()) {
            return Err(SaveError::Furniture);
        }
        if !w.valid_care() {
            return Err(SaveError::Journal);
        }
        if len >= V65_LEN && !w.decode_mail(bytes[V64_LEN - 4..V65_LEN - 4].try_into().unwrap()) {
            return Err(SaveError::Mail);
        }
        if len >= V66_LEN && !w.decode_trail(bytes[V65_LEN - 4..V66_LEN - 4].try_into().unwrap()) {
            return Err(SaveError::Trail);
        }
        // Trail history is decoded before validating every claimed lifetime milestone.
        if w.milestone_claims() & !w.milestone_mask() != 0 {
            return Err(SaveError::Journal);
        }
        if len >= V67_LEN {
            let code = u16::from_le_bytes(bytes[V66_LEN - 4..V67_LEN - 4].try_into().unwrap());
            if super::appearance::Appearance::decode(code).is_none() {
                return Err(SaveError::Appearance);
            }
            w.appearance = code;
        }
        Ok(w)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn resign(bytes: &mut [u8]) {
        let n = bytes.len();
        let h = checksum(&bytes[..n - 4]);
        bytes[n - 4..].copy_from_slice(&h.to_le_bytes());
    }
    #[test]
    fn roundtrip() {
        let mut w = World::new(42);
        for _ in 0..10 {
            w.step(100, 0, true);
        }
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.harvested[(z * SIZE + x) as usize] = true;
        assert!(w.pockets.insert_shells(1));
        w.shells_gathered = 1;
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn invalid_snapshots_are_rejected() {
        let valid = World::new(42).save();
        assert_eq!(World::load(&valid[..3]), Err(SaveError::Length));
        let mut b = valid;
        b[0] = 0;
        assert_eq!(World::load(&b), Err(SaveError::Version));
        let mut b = valid;
        b[12] ^= 1;
        assert_eq!(World::load(&b), Err(SaveError::Integrity));
        for (x, z) in [(-1, 16000), (16000, -1), (13000, 13000), (1000, 1000)] {
            let mut b = valid;
            b[8..12].copy_from_slice(&i32::to_le_bytes(x));
            b[12..16].copy_from_slice(&i32::to_le_bytes(z));
            resign(&mut b);
            assert_eq!(World::load(&b), Err(SaveError::Position));
        }
        for (x, z) in [(2, 1), (1, 2), (0, 0)] {
            let mut b = valid;
            b[16] = x;
            b[17] = z;
            resign(&mut b);
            assert_eq!(World::load(&b), Err(SaveError::Facing));
        }
        let mut b = valid;
        b[26] |= 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Harvest));
    }
    #[test]
    fn migrate_legacy_save_and_reject_impossible_legacy_twigs() {
        let w = World::new(42);
        let mut b = w.save()[..OLD_LEN].to_vec();
        b[..4].copy_from_slice(&LEGACY);
        resign(&mut b);
        assert_eq!(World::load(&b), Ok(w));
        b[0] = 0;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Version));
        b[..4].copy_from_slice(&LEGACY);
        let i = (16 * SIZE + 14) as usize;
        b[26 + i / 8] |= 1 << (i % 8);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Harvest));
    }
    #[test]
    fn tool_corruption_and_v2_migration() {
        let w = World::new(42);
        let mut b = w.save();
        b[OLD_LEN - 4] = 2;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tool));
        b[OLD_LEN - 4] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tool));
        let mut b = w.save()[..OLD_LEN].to_vec();
        b[..4].copy_from_slice(&V2);
        resign(&mut b);
        assert_eq!(World::load(&b), Ok(w));
        b[0] = 0;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Version));
    }
    #[test]
    fn v2_twig_generation_history_is_validated() {
        let w = World::new(42);
        let mut b = w.save()[..OLD_LEN].to_vec();
        b[..4].copy_from_slice(&V2);
        let i = (16 * SIZE + 14) as usize;
        b[26 + i / 8] |= 1 << (i % 8);
        resign(&mut b);
        assert_eq!(World::load(&b).unwrap().pockets.twigs(), 1);
        let i = (15 * SIZE + 15) as usize;
        b[26 + i / 8] |= 1 << (i % 8);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Harvest));
    }
    #[test]
    fn fish_roundtrip_full_and_v3_migration() {
        let mut w = World::new(42);
        let mut old = w.save()[..V3_LEN].to_vec();
        old[..4].copy_from_slice(&V3);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[OLD_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fish));
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), super::super::Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_rod(), super::super::crafting::Craft::Built);
        assert!(w.pockets.insert(super::super::pockets::Item::Fish, 19));
        w.fish_caught = 19;
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let mut bad = w.save();
        bad[OLD_LEN - 3] = 20;
        bad[V4_LEN - 4..V4_LEN].copy_from_slice(&20u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fish));
    }
    #[test]
    fn journal_migration_and_validation() {
        let mut w = World::new(42);
        let mut old = w.save()[..V4_LEN].to_vec();
        old[..4].copy_from_slice(&V4);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V4_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_rod();
        assert!(w.pockets.insert(super::super::pockets::Item::Fish, 1));
        w.fish_caught = 3;
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let mut bad = w.save();
        bad[V4_LEN - 4..V4_LEN].fill(0);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
        let mut old = w.save()[..V4_LEN].to_vec();
        old[..4].copy_from_slice(&V4);
        resign(&mut old);
        assert_eq!(World::load(&old).unwrap().fish_caught(), 1);
    }
    #[test]
    fn trade_migration_and_impossible_sales() {
        let w = World::new(42);
        let mut old = w.save()[..V5_LEN].to_vec();
        old[..4].copy_from_slice(&V5);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut b = w.save();
        b[V5_LEN - 4] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Trade));
        let mut b = w.save();
        b[V5_LEN - 2] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Trade));
    }
    #[test]
    fn daily_save_bounds_and_v6_migration() {
        let w = World::new(42);
        let mut old = w.save()[..V6_LEN].to_vec();
        old[..4].copy_from_slice(&V6);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut b = w.save();
        b[V6_LEN - 4..V6_LEN].copy_from_slice(&20270230u32.to_le_bytes());
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Daily));
        let mut b = w.save();
        b[V6_LEN..V6_LEN + 4].copy_from_slice(&100000u32.to_le_bytes());
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Trade));
        let mut w = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Shell)
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE + 500;
        w.pickup();
        let mut b = w.save();
        b[V6_LEN..V6_LEN + 4].fill(0);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Daily));
    }
    #[test]
    fn resident_save_bounds_and_v7_migration() {
        let mut w = World::new(42);
        let mut old = w.save()[..V7_LEN].to_vec();
        old[..4].copy_from_slice(&V7);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        w.refresh_day(super::super::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        assert_eq!(w.greet_alder(), 1);
        for (points, day) in [
            (101, 20270101),
            (1, 20270230),
            (1, 20270102),
            (1, 0),
            (0, 20270101),
        ] {
            let mut b = w.save();
            b[V7_LEN - 4..V7_LEN - 2].copy_from_slice(&u16::to_le_bytes(points));
            b[V7_LEN - 2..V7_LEN + 2].copy_from_slice(&u32::to_le_bytes(day));
            resign(&mut b);
            assert_eq!(World::load(&b), Err(SaveError::Resident));
        }
    }
    #[test]
    fn gift_migration_and_invalid_history() {
        let w = World::new(42);
        let mut old = w.save()[..V8_LEN].to_vec();
        old[..4].copy_from_slice(&V8);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut b = w.save();
        b[V8_LEN] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Gift));
        let mut w = World::new(42);
        w.refresh_day(super::super::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.greet_alder();
        for (d, n, e) in [
            (20270230, 1, SaveError::Gift),
            (20270102, 1, SaveError::Gift),
            (20270101, 0, SaveError::Gift),
            (20270101, 1, SaveError::Trade),
        ] {
            let mut b = w.save();
            b[V8_LEN - 4..V8_LEN].copy_from_slice(&u32::to_le_bytes(d));
            b[V8_LEN..V8_LEN + 4].copy_from_slice(&u32::to_le_bytes(n));
            resign(&mut b);
            assert_eq!(World::load(&b), Err(e));
        }
    }

    #[test]
    fn moonstripe_migration_and_provenance() {
        let mut w = World::new(42);
        let mut old = w.save()[..V9_LEN].to_vec();
        old[..4].copy_from_slice(&V9);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V9_LEN - 2] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
        let mut bad = w.save();
        bad[V9_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_rod();
        assert!(w.pockets.insert(super::super::pockets::Item::Moonstripe, 1));
        w.moonstripe_caught = 3;
        w.sold_moonstripe = 1;
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let mut bad = w.save();
        bad[V9_LEN + 2] = 3;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
    }

    #[test]
    fn indoor_save_migrates_and_validates_scene_anchor_and_collision() {
        let mut w = World::new(42);
        let mut old = w.save()[..V10_LEN].to_vec();
        old[..4].copy_from_slice(&V10);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V10_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
        let mut bad = w.save();
        bad[V10_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        w.step(0, -100, false);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        for (x, z, fx, fz) in [
            (-1, 3000, 0, 1),
            (3000, 5000, 0, 1),
            (500, 500, 0, 1),
            (3000, 3000, 2, 0),
            (3000, 3000, 0, 2),
            (3000, 3000, 0, 0),
        ] {
            let mut bad = w.save();
            bad[V10_LEN - 3..V10_LEN + 1].copy_from_slice(&i32::to_le_bytes(x));
            bad[V10_LEN + 1..V10_LEN + 5].copy_from_slice(&i32::to_le_bytes(z));
            bad[V10_LEN + 5] = fx;
            bad[V10_LEN + 6] = fz;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Room));
        }
        let mut bad = w.save();
        bad[V10_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
    }

    #[test]
    fn decor_migration_and_bad_layout_rejection() {
        let w = World::new(42);
        let mut old = w.save()[..V11_LEN].to_vec();
        old[..4].copy_from_slice(&V11);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V11_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
    }

    #[test]
    fn garden_migration_and_invalid_plot_state() {
        let mut w = World::new(42);
        let mut old = w.save()[..V12_LEN].to_vec();
        old[..4].copy_from_slice(&V12);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V12_LEN - 4] = 0;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        bad[V12_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.garden = [
            crate::garden::Plot::Empty,
            crate::garden::Plot::Sprout,
            crate::garden::Plot::Watered,
            crate::garden::Plot::Bloom,
        ];
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn flower_ledger_migrates_and_rejects_impossible_sales() {
        let mut w = World::new(42);
        let mut old = w.save()[..V13_LEN].to_vec();
        old[..4].copy_from_slice(&V13);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V13_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        bad[V13_LEN] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let mut bad = w.save();
        bad[V13_LEN - 4..V13_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
        w.flowers_gathered = 2;
        w.sold_flowers = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn tree_migration_and_bad_drop_ledger() {
        let mut w = World::new(42);
        let mut old = w.save()[..V14_LEN].to_vec();
        old[..4].copy_from_slice(&V14);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut b = w.save();
        b[V14_LEN] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        let mut b = w.save();
        b[V14_LEN - 4] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let mut b = w.save();
        b[V14_LEN] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.cell(x, z).feature == Feature::Tree)
            .unwrap();
        let i = (z * SIZE + x) as usize;
        let mut b = w.save();
        b[V14_LEN + i / 4] = 3 << ((i % 4) * 2);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        let mut b = w.save();
        b[V14_LEN + i / 4] = 2 << ((i % 4) * 2);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        let mut b = w.save();
        b[V14_LEN - 4..V14_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
        // An old starter twig plus a maximal forged ledger must fail rather than overflow.
        let mut b = w.save();
        let i = (16 * SIZE + 14) as usize;
        b[26 + i / 8] |= 1 << (i % 8);
        b[V14_LEN - 4..V14_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Tree));
    }

    #[test]
    fn watering_tool_migration_and_consumed_material_validation() {
        let mut w = World::new(42);
        let mut old = w.save()[..V15_LEN].to_vec();
        old[..4].copy_from_slice(&V15);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V15_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        bad = w.save();
        bad[V15_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        for (x, z) in [(14, 16), (18, 16), (16, 14)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_can(), crate::crafting::Craft::Built);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        w.toggle_can();
        assert!(!World::load(&w.save()).unwrap().can_equipped());
    }

    #[test]
    fn fruit_migration_and_forged_regrowth_are_rejected() {
        let mut w = World::new(42);
        let mut old = w.save()[..V16_LEN].to_vec();
        old[..4].copy_from_slice(&V16);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut b = w.save();
        b[V16_LEN - 4] = 1;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.fruit_tree(x, z))
            .unwrap();
        let i = (z * SIZE + x) as usize;
        let mut b = w.save();
        b[V16_LEN] = 7;
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
        let mut b = w.save();
        b[V16_LEN + i / 2] = 8 << ((i % 2) * 4);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
        let mut b = w.save();
        b[V16_LEN + i / 2] = 1 << ((i % 2) * 4);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
        let mut b = w.save();
        b[V16_LEN - 4..V16_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
        let mut b = World::new(42).save();
        b[V16_LEN + i / 2] = 7 << ((i % 2) * 4);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Fruit));
    }

    #[test]
    fn flower_gift_migration_and_provenance() {
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.flowers_gathered = 1;
        w.pockets.insert(crate::pockets::Item::DawnBell, 1);
        let mut old = w.save()[..V18_LEN].to_vec();
        old[..4].copy_from_slice(&V18);
        resign(&mut old);
        let mut legacy_expected = w.clone();
        legacy_expected.care = super::super::daily_care::Ledger::default();
        legacy_expected.mail =
            [super::super::mail::Postcard::default(); super::super::mail::CAPACITY];
        assert_eq!(World::load(&old), Ok(legacy_expected));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        w.x = 18500;
        w.z = 15250;
        w.facing = (0, -1);
        w.greet_alder();
        assert_eq!(w.gift_alder_flower(), 1);
        let mut bad = w.save();
        bad[V18_LEN - 4..V18_LEN].copy_from_slice(&2u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
        let mut bad = w.save();
        bad[V18_LEN - 4..V18_LEN].fill(0);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Gift));
    }

    #[test]
    fn fruit_trade_migration_and_invalid_total() {
        let w = World::new(42);
        let mut old = w.save()[..V17_LEN].to_vec();
        old[..4].copy_from_slice(&V17);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V17_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fruit));
        let mut bad = w.save();
        bad[V17_LEN] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Gift));
    }
    #[test]
    fn shovel_and_hole_snapshot_rejects_forged_state() {
        let w = World::new(42);
        let mut old = w.save()[..V19_LEN].to_vec();
        old[..4].copy_from_slice(&V19);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V19_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        bad = w.save();
        bad[V19_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        let hole = |b: &mut [u8], x: usize, z: usize| {
            let i = z * SIZE as usize + x;
            b[V19_LEN - 3 + i / 8] |= 1 << (i % 8);
            resign(b);
        };
        bad = w.save();
        hole(&mut bad, 16, 15);
        assert_eq!(World::load(&bad), Err(SaveError::Hole));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        bad = w.save();
        hole(&mut bad, 16, 15);
        assert_eq!(World::load(&bad), Err(SaveError::Hole));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        bad = w.save();
        hole(&mut bad, 13, 13);
        assert_eq!(World::load(&bad), Err(SaveError::Hole));
        w.x = 16500;
        w.z = 16500;
        bad = w.save();
        hole(&mut bad, 16, 16);
        assert_eq!(World::load(&bad), Err(SaveError::Hole));
    }
    #[test]
    fn fossil_snapshot_migration_and_provenance_rejections() {
        let w = World::new(42);
        let mut old = w.save()[..V20_LEN].to_vec();
        old[..4].copy_from_slice(&V20);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V20_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        bad = w.save();
        bad[V20_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        bad = w.save();
        bad[V20_LEN + 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.fossil_tile(x, z))
            .unwrap();
        let i = (z * SIZE + x) as usize;
        bad = w.save();
        bad[V20_LEN + 4 + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        bad = w.save();
        bad[V20_LEN] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        bad = w.save();
        bad[V20_LEN - 4..V20_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
    }
    #[test]
    fn collection_donation_migration_and_validation() {
        let w = World::new(42);
        let mut old = w.save()[..V21_LEN].to_vec();
        old[..4].copy_from_slice(&V21);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V21_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        bad = w.save();
        bad[V21_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_shovel();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.fossils_gathered = 1;
        w.pockets.insert(crate::pockets::Item::Fossil, 1);
        assert_eq!(w.donate_fossil(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        bad = w.save();
        bad[V20_LEN] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fossil));
    }
    #[test]
    fn insect_snapshot_migrates_and_rejects_invalid_net_or_capture() {
        let w = World::new(42);
        let mut old = w.save()[..V22_LEN].to_vec();
        old[..4].copy_from_slice(&V22);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V22_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        bad = w.save();
        bad[V22_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        bad = w.save();
        bad[V22_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_net();
        bad = w.save();
        bad[V22_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        bad = w.save();
        bad[V22_LEN + 5] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_tree(x, z))
            .unwrap();
        let i = (z * SIZE + x) as usize;
        bad = w.save();
        bad[V22_LEN + 5 + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V22_LEN + 1] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V22_LEN - 3..V22_LEN + 1].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
    }
    #[test]
    fn insect_collection_and_release_snapshot_provenance() {
        let w = World::new(42);
        let mut old = w.save()[..V23_LEN].to_vec();
        old[..4].copy_from_slice(&V23);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V23_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V23_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_net();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.insects_caught = 2;
        w.pockets.insert(crate::pockets::Item::Cedarwing, 2);
        assert_eq!(w.donate_insect(), 1);
        assert_eq!(w.release_insect(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        bad = w.save();
        bad[V23_LEN - 3] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
    }
    #[test]
    fn fleeing_mask_migrates_and_rejects_impossible_or_duplicate_perches() {
        let w = World::new(42);
        let mut old = w.save()[..V24_LEN].to_vec();
        old[..4].copy_from_slice(&V24);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V24_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_net();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_at(x, z))
            .unwrap();
        let i = (z * SIZE + x) as usize;
        w.insect_captured[i] = true;
        w.insects_caught = 1;
        w.pockets.insert(crate::pockets::Item::Cedarwing, 1);
        bad = w.save();
        bad[V24_LEN - 4 + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
    }
    #[test]
    fn moth_snapshot_migration_and_species_specific_provenance() {
        let w = World::new(42);
        let mut old = w.save()[..V25_LEN].to_vec();
        old[..4].copy_from_slice(&V25);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V25_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V25_LEN] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_net();
        bad = w.save();
        bad[V25_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 7, 1, 5, 0).unwrap());
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| w.tree_insect_kind(x, z) == 2)
            .unwrap();
        let i = (z * SIZE + x) as usize;
        bad = w.save();
        bad[V22_LEN + 5 + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V25_LEN - 4..V25_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
    }
    #[test]
    fn moth_collection_snapshot_preserves_provenance() {
        let w = World::new(42);
        let mut old = w.save()[..V26_LEN].to_vec();
        old[..4].copy_from_slice(&V26);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V26_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        bad = w.save();
        bad[V26_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_net();
        w.refresh_day(crate::calendar::CivilTime::new(2027, 7, 1, 5, 0).unwrap());
        w.moths_caught = 2;
        w.pockets.insert(crate::pockets::Item::Ambermoth, 2);
        assert_eq!(w.donate_moth(), 1);
        assert_eq!(w.release_moth(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        bad = w.save();
        bad[V26_LEN - 3] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Insect));
    }
    #[test]
    fn aquarium_donation_mask_migrates_and_rejects_impossible_fish() {
        let w = World::new(42);
        let mut old = w.save()[..V27_LEN].to_vec();
        old[..4].copy_from_slice(&V27);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for flag in [1, 2, 4] {
            let mut bad = w.save();
            bad[V27_LEN - 4] = flag;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Trade));
        }
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            w.pickup();
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.craft_rod();
        w.fish_caught = 1;
        w.moonstripe_caught = 1;
        w.pockets.insert(crate::pockets::Item::Fish, 1);
        w.pockets.insert(crate::pockets::Item::Moonstripe, 1);
        assert_eq!(w.donate_fish(4), 1);
        assert_eq!(w.donate_fish(5), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        let mut bad = w.save();
        bad[V9_LEN + 2] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
    }
    #[test]
    fn orchard_snapshot_validates_sorted_compact_entries_and_occupancy() {
        let w = World::new(42);
        let mut old = w.save()[..V28_LEN].to_vec();
        old[..4].copy_from_slice(&V28);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let entry = |b: &mut [u8], n: usize, x: usize, z: usize, stage: u16| {
            let word = (z * SIZE as usize + x) as u16 | (stage << 10);
            let p = V28_LEN + n * 2;
            b[p..p + 2].copy_from_slice(&word.to_le_bytes());
            resign(b);
        };
        let mut bad = w.save();
        entry(&mut bad, 0, 16, 15, 5);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        bad = w.save();
        entry(&mut bad, 1, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        entry(&mut bad, 1, 16, 15, 2);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        bad = w.save();
        entry(&mut bad, 0, 13, 13, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        bad = w.save();
        bad[V28_LEN - 4] = 1;
        entry(&mut bad, 0, 16, 16, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
    }
    #[test]
    fn potted_sapling_snapshot_migrates_and_requires_legitimate_tool() {
        let w = World::new(42);
        let mut old = w.save()[..V29_LEN].to_vec();
        old[..4].copy_from_slice(&V29);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V29_LEN - 4] = 4;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.fruit_gathered = 1;
        w.fruit_planted = 1;
        w.pockets.store_sapling(1);
        assert_eq!(World::load(&w.save()), Err(SaveError::Orchard));
    }
    #[test]
    fn custom_bed_snapshot_validates_sparse_entries_and_counts() {
        let w = World::new(42);
        let mut old = w.save()[..V30_LEN].to_vec();
        old[..4].copy_from_slice(&V30);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let entry = |b: &mut [u8], n: usize, x: usize, z: usize, stage: u16| {
            let p = V30_LEN + n * 2;
            let word = (z * SIZE as usize + x) as u16 | (stage << 10);
            b[p..p + 2].copy_from_slice(&word.to_le_bytes());
            resign(b);
        };
        let mut bad = w.save();
        entry(&mut bad, 0, 16, 15, 5);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        bad = w.save();
        entry(&mut bad, 1, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        entry(&mut bad, 1, 16, 15, 2);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        entry(&mut bad, 0, 13, 13, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
        bad = w.save();
        entry(&mut bad, 0, 16, 15, 1);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
    }
    #[test]
    fn removed_bed_ledger_migrates_and_cannot_exceed_plantings() {
        let w = World::new(42);
        let mut old = w.save()[..V31_LEN].to_vec();
        old[..4].copy_from_slice(&V31);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V31_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
    }
    #[test]
    fn landscape_permit_snapshot_rejects_unpaid_or_invalid_paths() {
        let w = World::new(42);
        let mut old = w.save()[..V32_LEN].to_vec();
        old[..4].copy_from_slice(&V32);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V32_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Path));
        bad = w.save();
        bad[V32_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Path));
        bad = w.save();
        bad[V32_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Path));
        let mut w = World::new(42);
        w.shells_gathered = 8;
        w.sold_shells = 8;
        w.path_permit = true;
        bad = w.save();
        bad[V32_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Path));
    }
    #[test]
    fn second_path_bitplane_migrates_old_earth_and_rejects_unpaid_materials() {
        let mut w = World::new(42);
        w.sold_shells = 8;
        w.shells_gathered = 8;
        w.path_permit = true;
        let i = (15 * SIZE + 16) as usize;
        w.paths[i] = 1;
        let mut old = w.save()[..V33_LEN].to_vec();
        old[..4].copy_from_slice(&V33);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V33_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Path));
        w.paths[i] = 2;
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn furniture_save_migration_rejects_invalid_cost_location_and_capacity() {
        let mut w = World::new(42);
        let mut old = w.save()[..V34_LEN].to_vec();
        old[..4].copy_from_slice(&V34);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let forged = |w: &World, location: u16| {
            let mut b = w.save();
            b[V34_LEN - 4..V34_LEN - 2].copy_from_slice(&location.to_le_bytes());
            resign(&mut b);
            b
        };
        assert_eq!(World::load(&forged(&w, 1)), Err(SaveError::Furniture));
        w.sold_shells = 5;
        w.shells_gathered = 5;
        assert_eq!(World::load(&forged(&w, 1026)), Err(SaveError::Furniture));
        assert_eq!(World::load(&forged(&w, 2)), Err(SaveError::Furniture));
        assert_eq!(
            World::load(&forged(&w, (16 * SIZE + 16) as u16 + 2)),
            Err(SaveError::Furniture)
        );
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)] {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), super::super::Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.craft_rod(), super::super::crafting::Craft::Built);
        assert!(w.pockets.insert(super::super::pockets::Item::Fish, 19));
        w.fish_caught = 19;
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(World::load(&forged(&w, 1)), Err(SaveError::Furniture));
    }
    #[test]
    fn bench_orientation_migration_and_invalid_states() {
        let w = World::new(42);
        let mut old = w.save()[..V35_LEN].to_vec();
        old[..4].copy_from_slice(&V35);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V35_LEN - 4] = 4;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Furniture));
        bad[V35_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Furniture));
    }
    #[test]
    fn cottage_expansion_save_migrates_and_rejects_unfunded_construction() {
        let w = World::new(42);
        let mut old = w.save()[..V36_LEN].to_vec();
        old[..4].copy_from_slice(&V36);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V36_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
        bad[V36_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
    }
    #[test]
    fn chest_snapshot_validates_capacity_provenance_and_migration() {
        let mut w = World::new(42);
        let mut old = w.save()[..V37_LEN].to_vec();
        old[..4].copy_from_slice(&V37);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V37_LEN - 4..V37_LEN - 2].copy_from_slice(&101u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        bad[V37_LEN - 4..V37_LEN - 2].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        bad = w.save();
        bad[V37_LEN - 2..V37_LEN].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        w.x = 14500;
        w.z = 16500;
        assert_eq!(w.pickup(), super::super::Pickup::CollectedTwig);
        w.home_storage[1] = 1;
        assert!(
            w.pockets
                .remove_material(super::super::pockets::Item::Twig, 1)
        );
        assert_eq!(World::load(&w.save()), Err(SaveError::Storage));
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn garden_storage_migration_and_invalid_provenance() {
        let w = World::new(42);
        let mut old = w.save()[..V38_LEN].to_vec();
        old[..4].copy_from_slice(&V38);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V38_LEN - 4..V38_LEN - 2].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        bad = w.save();
        bad[V38_LEN - 2..V38_LEN].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
    }
    #[test]
    fn stored_catches_migrate_and_cannot_exceed_retained_species_counts() {
        let w = World::new(42);
        let mut old = w.save()[..V39_LEN].to_vec();
        old[..4].copy_from_slice(&V39);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for i in 0..5 {
            let mut bad = w.save();
            let pos = V39_LEN - 4 + i * 2;
            bad[pos..pos + 2].copy_from_slice(&1u16.to_le_bytes());
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Storage));
        }
    }
    #[test]
    fn decor_save_migration_and_invalid_or_unfunded_palette() {
        let w = World::new(42);
        let mut old = w.save()[..V40_LEN].to_vec();
        old[..4].copy_from_slice(&V40);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V40_LEN - 4] = 4;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
        bad[V40_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
    }
    #[test]
    fn neighbor_snapshot_migration_and_corruption_rejected() {
        let mut w = World::new(42);
        let mut old = w.save()[..V41_LEN].to_vec();
        old[..4].copy_from_slice(&V41);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let invalid = |w: &World, site: u16, friend: u16, day: u32| {
            let mut b = w.save();
            b[V41_LEN - 4..V41_LEN - 2].copy_from_slice(&site.to_le_bytes());
            b[V41_LEN - 2..V41_LEN].copy_from_slice(&friend.to_le_bytes());
            b[V41_LEN..V41_LEN + 4].copy_from_slice(&day.to_le_bytes());
            resign(&mut b);
            b
        };
        let site = (14 * SIZE + 20) as u16 + 1;
        assert_eq!(
            World::load(&invalid(&w, site, 0, 0)),
            Err(SaveError::Resident)
        );
        assert_eq!(World::load(&invalid(&w, 0, 1, 0)), Err(SaveError::Resident));
        assert_eq!(World::load(&invalid(&w, 0, 0, 1)), Err(SaveError::Resident));
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(World::load(&invalid(&w, 1, 0, 0)), Err(SaveError::Resident));
        assert_eq!(w.invite_mira(), 1);
        let site = w.mira_site();
        assert_eq!(
            World::load(&invalid(&w, site, 101, 0)),
            Err(SaveError::Resident)
        );
        assert_eq!(
            World::load(&invalid(&w, site, 1, 1)),
            Err(SaveError::Resident)
        );
        let d = crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        let day = d.gameplay_day();
        assert_eq!(
            World::load(&invalid(&w, site, 1, day)),
            Err(SaveError::Resident)
        );
        w.refresh_day(d);
        assert_eq!(
            World::load(&invalid(&w, site, 0, day)),
            Err(SaveError::Resident)
        );
    }
    #[test]
    fn mira_gift_history_migrates_and_invalid_days_rejected() {
        let mut w = World::new(42);
        let mut old = w.save()[..V42_LEN].to_vec();
        old[..4].copy_from_slice(&V42);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.cottage_expanded = true;
        w.sold_shells = 13;
        w.shells_gathered = 14;
        assert_eq!(w.invite_mira(), 1);
        let d = crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        w.refresh_day(d);
        let day = w.daily_key;
        w.mira_friendship = 1;
        w.mira_chat_day = day;
        w.gifted_shells = 1;
        // No valid day or later day than the recipient's greeting cannot be loaded.
        let mut bad = w.save();
        bad[V42_LEN - 4..V42_LEN].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Gift));
        let later = crate::calendar::CivilTime::new(2027, 1, 2, 5, 0)
            .unwrap()
            .gameplay_day();
        bad = w.save();
        bad[V42_LEN - 4..V42_LEN].copy_from_slice(&later.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Gift));
        w.mira_gift_day = day;
        w.alder_chat_day = day;
        w.alder_friendship = 1;
        w.alder_gift_day = day;
        assert_eq!(World::load(&w.save()), Err(SaveError::Gift));
    }
    #[test]
    fn errands_migrate_and_reject_impossible_rewards_or_dates() {
        let mut w = World::new(42);
        let mut old = w.save()[..V43_LEN].to_vec();
        old[..4].copy_from_slice(&V43);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let day = crate::calendar::CivilTime::new(2027, 1, 1, 5, 0)
            .unwrap()
            .gameplay_day();
        let forge = |w: &World, a: u32, c: u32, n: u32| {
            let mut b = w.save();
            b[V43_LEN - 4..V43_LEN].copy_from_slice(&a.to_le_bytes());
            b[V43_LEN..V43_LEN + 4].copy_from_slice(&c.to_le_bytes());
            b[V43_LEN + 4..V43_LEN + 8].copy_from_slice(&n.to_le_bytes());
            b[V44_LEN - 4] = u8::from(a != 0);
            resign(&mut b);
            b
        };
        assert_eq!(World::load(&forge(&w, 1, 0, 0)), Err(SaveError::Errand));
        assert_eq!(World::load(&forge(&w, 0, 1, 0)), Err(SaveError::Errand));
        assert_eq!(World::load(&forge(&w, day, 0, 0)), Err(SaveError::Errand));
        assert_eq!(World::load(&forge(&w, 0, day, 0)), Err(SaveError::Errand));
        w.shells_gathered = 1;
        assert_eq!(World::load(&forge(&w, 0, 0, 1)), Err(SaveError::Errand));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 10;
        w.shells_gathered = 11;
        w.cottage_expanded = true;
        assert_eq!(w.invite_mira(), 1);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.mira_friendship = 1;
        w.mira_chat_day = day;
        assert_eq!(World::load(&forge(&w, day, day, 1)), Err(SaveError::Errand));
    }
    #[test]
    fn rotating_errand_migration_and_invalid_kind_or_count() {
        let w = World::new(42);
        let mut old = w.save()[..V44_LEN].to_vec();
        old[..4].copy_from_slice(&V44);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        let mut legacy = w.save()[..V67_LEN].to_vec();
        legacy[..4].copy_from_slice(&V67);
        legacy[V44_LEN - 4] = 3;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Errand));
        bad[V44_LEN - 4] = 5;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Errand));
        bad[V44_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Errand));
        bad = w.save();
        bad[V44_LEN - 3..V44_LEN + 1].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Errand));
        bad[V43_LEN + 4..V43_LEN + 8].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Errand));
    }
    #[test]
    fn rock_snapshot_migration_and_corrupt_state_or_ledger() {
        let w = World::new(42);
        let mut old = w.save()[..V45_LEN].to_vec();
        old[..4].copy_from_slice(&V45);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let (mut w, x, z) = crate::rocks::tests::beside_rock();
        let i = (z * SIZE + x) as usize;
        let mut bad = w.save();
        bad[V45_LEN + 2 * BIT_BYTES + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
        bad = w.save();
        bad[V45_LEN + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
        bad = w.save();
        bad[V45_LEN] |= 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
        w.dig_action();
        assert_eq!(World::load(&w.save()).unwrap().rock_hits(x, z), 1);
        w.pickup();
        let mut bad = w.save();
        bad[V45_LEN - 4..V45_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
        let mut no_day = w.clone();
        no_day.daily_key = 0;
        assert_eq!(World::load(&no_day.save()), Err(SaveError::Rock));
        let mut no_tool = World::new(42);
        no_tool.stones_gathered = 1;
        assert_eq!(World::load(&no_tool.save()), Err(SaveError::Rock));
        no_tool.stones_gathered = 0;
        no_tool.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        no_tool.rock_states[i] = 5;
        assert_eq!(World::load(&no_tool.save()), Err(SaveError::Rock));
    }
    #[test]
    fn stone_sale_storage_migrate_and_cannot_exceed_harvest() {
        let w = World::new(42);
        let mut old = w.save()[..V46_LEN].to_vec();
        old[..4].copy_from_slice(&V46);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V46_LEN - 4..V46_LEN].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
        bad = w.save();
        bad[V46_LEN..V46_LEN + 2].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Rock));
    }
    #[test]
    fn wood_snapshot_migration_and_forgery() {
        let w = World::new(42);
        let mut old = w.save()[..V47_LEN].to_vec();
        old[..4].copy_from_slice(&V47);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V47_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        bad[V47_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Tool));
        let w = crate::wood::tests::with_axe();
        let i = (0..SIZE * SIZE)
            .find(|&i| w.cell(i % SIZE, i / SIZE).feature == Feature::Tree)
            .unwrap() as usize;
        let mut bad = w.save();
        bad[V47_LEN + 1 + 2 * BIT_BYTES + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
        bad = w.save();
        bad[V47_LEN + 1 + i / 8] |= 1 << (i % 8);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
        bad = w.save();
        bad[V47_LEN + 1] |= 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
        bad = w.save();
        bad[V47_LEN - 3..V47_LEN + 1].copy_from_slice(&u32::MAX.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
        let mut w = World::new(42);
        w.wood_states[i] = 5;
        assert_eq!(World::load(&w.save()), Err(SaveError::Wood));
        w.refresh_day(crate::calendar::CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        w.wood_states[i] = 5;
        assert_eq!(World::load(&w.save()), Err(SaveError::Wood));
        w.wood_states[i] = 0;
        w.wood_gathered = 1;
        assert_eq!(World::load(&w.save()), Err(SaveError::Wood));
    }
    #[test]
    fn wood_sale_storage_migration_and_forged_disposal() {
        let w = World::new(42);
        let mut old = w.save()[..V48_LEN].to_vec();
        old[..4].copy_from_slice(&V48);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = w.save();
        bad[V48_LEN - 4..V48_LEN].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
        bad = w.save();
        bad[V48_LEN..V48_LEN + 2].copy_from_slice(&1u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Wood));
    }
    #[test]
    fn lantern_snapshot_migration_and_forgery() {
        use crate::{crafting::Craft, pockets::Item};
        let mut w = crate::wood::tests::with_axe();
        let mut old = w.save()[..V49_LEN].to_vec();
        old[..4].copy_from_slice(&V49);
        resign(&mut old);
        let mut legacy_expected = w.clone();
        legacy_expected.care = super::super::daily_care::Ledger::default();
        legacy_expected.mail =
            [super::super::mail::Postcard::default(); super::super::mail::CAPACITY];
        assert_eq!(World::load(&old), Ok(legacy_expected));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let forged = |w: &World, location: u16| {
            let mut b = w.save();
            b[V49_LEN - 4..V49_LEN - 2].copy_from_slice(&location.to_le_bytes());
            resign(&mut b);
            b
        };
        assert_eq!(World::load(&forged(&w, 1)), Err(SaveError::Wood));
        assert!(w.pockets.insert(Item::Wood, 3));
        w.wood_gathered = 3;
        assert_eq!(World::load(&forged(&w, 1)), Err(SaveError::Rock));
        assert!(w.pockets.insert(Item::Stone, 1));
        w.stones_gathered += 1;
        assert_eq!(World::load(&forged(&w, 1026)), Err(SaveError::Furniture));
        assert_eq!(World::load(&forged(&w, 2)), Err(SaveError::Furniture));
        assert_eq!(
            World::load(&forged(&w, (14 * SIZE + 13) as u16 + 2)),
            Err(SaveError::Furniture)
        );
        w.x = 16500;
        w.z = 16500;
        assert_eq!(
            World::load(&forged(&w, (16 * SIZE + 16) as u16 + 2)),
            Err(SaveError::Furniture)
        );
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.tree_twigs_gathered += 5;
        assert!(w.pockets.insert(Item::Twig, 5));
        assert_eq!(w.craft_rod(), Craft::Built);
        w.fish_caught = 17;
        let mut bad = forged(&w, 1);
        bad[V3_LEN - 4..V3_LEN - 2].copy_from_slice(&17u16.to_le_bytes());
        resign(&mut bad);
        // Rod and the two other tools plus seventeen fish use every slot.
        assert_eq!(World::load(&bad), Err(SaveError::Furniture));
        bad[0] = 0;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Version));
    }
    #[test]
    fn lantern_light_snapshot_and_legacy() {
        let w = World::new(42);
        let mut old = w.save()[..V50_LEN].to_vec();
        old[..4].copy_from_slice(&V50);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for value in [1, 2] {
            let mut bad = w.save();
            bad[V50_LEN - 4] = value;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Furniture));
        }
    }
    #[test]
    fn claimed_milestone_requires_real_progress() {
        let w = World::new(42);
        let mut old = w.save()[..V51_LEN].to_vec();
        old[..4].copy_from_slice(&V51);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for value in [1u16, 1024] {
            let mut bad = w.save();
            bad[V51_LEN - 4..V51_LEN - 2].copy_from_slice(&value.to_le_bytes());
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Journal));
        }
    }
    #[test]
    fn wardrobe_snapshot_requires_claimed_stamp() {
        let w = World::new(42);
        let mut old = w.save()[..V52_LEN].to_vec();
        old[..4].copy_from_slice(&V52);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for value in [1, 5] {
            let mut bad = w.save();
            bad[V52_LEN - 4] = value;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Journal));
        }
    }
    #[test]
    fn dw72_snack_upgrade_and_forged_charge_ledgers_are_bounded() {
        for stage in [4, 5] {
            let mut bad = World::new(42).save();
            bad[V29_LEN - 4] = stage;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        }
        let old = include_str!("../../../web/tests/fixtures/dw72-developed-interchange.hex").trim();
        let new = include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        let w = World::load_hex(old).unwrap();
        assert_eq!(w.save_hex(), new);
        assert_eq!(w.transplant_charges(), 0);
        let mut bad = w.save()[..V72_LEN].to_vec();
        bad[..4].copy_from_slice(b"DW99");
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V72_LEN..V72_LEN + 4].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fruit));
        let mut bad = World::new(42).save();
        bad[V72_LEN - 4..V72_LEN].copy_from_slice(&4u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fruit));
        let mut bad = World::new(42).save();
        bad[V72_LEN - 4..V72_LEN].copy_from_slice(&1u32.to_le_bytes());
        bad[V72_LEN..V72_LEN + 4].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Orchard));
        let mut bad = World::new(42).save();
        bad[V72_LEN - 4..V72_LEN].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Fruit));
    }
    #[test]
    fn dw71_chest_capacity_upgrade_migrates_and_rejects_unfunded_state() {
        let old = include_str!("../../../web/tests/fixtures/dw71-developed-interchange.hex").trim();
        let new = include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        let w = World::load_hex(old).unwrap();
        assert_eq!(w.save_hex(), new);
        assert_eq!(w.storage_capacity(), 100);
        let mut wrong = w.save()[..V71_LEN].to_vec();
        wrong[..4].copy_from_slice(b"DW99");
        resign(&mut wrong);
        assert_eq!(World::load(&wrong), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V71_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        bad[V71_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Storage));
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        w.storage_expanded = true;
        assert_eq!(World::load(&w.save()), Err(SaveError::Journal));
    }
    #[test]
    fn dw70_stamp_catalog_upgrade_preserves_old_claims_and_rejects_new_bits_in_old_documents() {
        let old = include_str!("../../../web/tests/fixtures/dw70-developed-interchange.hex").trim();
        let new = include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        let w = World::load_hex(old).unwrap();
        assert_eq!(w.save_hex(), new);
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        assert_eq!(w.claim_milestone(13), 1);
        let mut bad = w.save()[..V71_LEN].to_vec();
        bad[..4].copy_from_slice(&V70);
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
        bad[..4].copy_from_slice(&V71);
        resign(&mut bad);
        assert_eq!(World::load(&bad).unwrap().save(), w.save());
        let mut future = w.save();
        future[V51_LEN - 4..V51_LEN - 2].copy_from_slice(&(1u16 << 15).to_le_bytes());
        resign(&mut future);
        assert_eq!(World::load(&future), Err(SaveError::Journal));
    }
    #[test]
    fn dw69_migration_preserves_pier_and_defaults_catch_day() {
        let old = include_str!("../../../web/tests/fixtures/dw69-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut old = World::new(42).save()[..V69_LEN].to_vec();
        old[..4].copy_from_slice(&V69);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V69_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::CatchDay));
    }
    #[test]
    fn dw68_migration_defaults_unbuilt_pier_and_rejects_invalid_or_unpaid_pier() {
        let old = include_str!("../../../web/tests/fixtures/dw68-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut old = World::new(42).save()[..V68_LEN].to_vec();
        old[..4].copy_from_slice(&V68);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V68_LEN - 4] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
        bad[V68_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Room));
    }
    #[test]
    fn dw67_migration_preserves_existing_errands_and_appearance_and_rejects_forged_material_counts()
    {
        let old = include_str!("../../../web/tests/fixtures/dw67-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut old = World::new(42).save()[..V67_LEN].to_vec();
        old[..4].copy_from_slice(&V67);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V67_LEN - 4..V67_LEN].copy_from_slice(&1u32.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Errand));
    }
    #[test]
    fn dw66_migration_keeps_trail_and_defaults_appearance() {
        let old = include_str!("../../../web/tests/fixtures/dw66-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let trail = World::load_hex(
            include_str!("../../../web/tests/fixtures/trail-final-station.hex").trim(),
        )
        .unwrap();
        let t = super::super::calendar::CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        assert_eq!(trail.trail_review(t).visits, 7);
        assert_eq!(trail.appearance_code(), 0);
        let mut old = World::new(42).save()[..V66_LEN].to_vec();
        old[..4].copy_from_slice(&V66);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V66_LEN - 4..V67_LEN - 4].copy_from_slice(&1024u16.to_le_bytes());
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Appearance));
    }
    #[test]
    fn dw65_migration_preserves_mail_and_rejects_invalid_trail() {
        let old = include_str!("../../../web/tests/fixtures/dw65-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mail = include_str!("../../../web/tests/fixtures/mail-counter.hex").trim();
        let w = World::load_hex(mail).unwrap();
        assert_eq!(w.unread_mail(), 1);
        assert_eq!(
            w.trail_review(super::super::calendar::CivilTime::default_epoch())
                .completed,
            0
        );
        assert_eq!(World::load(&w.save()), Ok(w));
        let mut old = World::new(42).save()[..V65_LEN].to_vec();
        old[..4].copy_from_slice(&V65);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut invalid = World::new(42).save();
        invalid[V65_LEN] = 1;
        resign(&mut invalid);
        assert_eq!(World::load(&invalid), Err(SaveError::Trail));
    }
    #[test]
    fn dw64_migration_preserves_other_state_and_never_invents_postcards() {
        let old = include_str!("../../../web/tests/fixtures/dw64-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        let w = World::load_hex(old).unwrap();
        assert_eq!(w.unread_mail(), 0);
        assert_eq!(w.save_hex(), expected);
        let mut old = World::new(42).save()[..V64_LEN].to_vec();
        old[..4].copy_from_slice(&V64);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut invalid = World::new(42).save();
        invalid[V64_LEN] = 128;
        resign(&mut invalid);
        assert_eq!(World::load(&invalid), Err(SaveError::Mail));
    }
    #[test]
    fn dw63_migrates_without_new_fish_and_rejects_forged_copperwake() {
        let old = include_str!("../../../web/tests/fixtures/dw63-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V63_LEN].to_vec();
        legacy[..4].copy_from_slice(&V63);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        for i in [V63_LEN - 4, V63_LEN, V63_LEN + 4, V63_LEN + 6, V63_LEN + 8] {
            let mut bad = World::new(42).save();
            bad[i] = 1;
            resign(&mut bad);
            assert!(World::load(&bad).is_err());
        }
        let mut bad = World::new(42).save();
        bad[V63_LEN + 8] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Trade));
        let mut w = World::new(42);
        w.refresh_day(crate::calendar::CivilTime::new(2027, 6, 1, 5, 0).unwrap());
        w.tree_twigs_gathered = 5;
        w.pockets = crate::pockets::Pockets::from_validated_harvest(
            0,
            0,
            (true, false, false, false, false, false),
            19,
            0,
            0,
            (0, 0, 0, 0, 0, 0, 0),
        )
        .unwrap();
        w.fish_caught = 19;
        let mut full = w.save();
        full[V63_LEN - 4] = 1;
        full[V63_LEN + 4] = 1;
        resign(&mut full);
        assert_eq!(World::load(&full), Err(SaveError::Fish));
    }
    #[test]
    fn dw62_defaults_fence_kit_and_rejects_invalid_fence_flags() {
        let old = include_str!("../../../web/tests/fixtures/dw62-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V62_LEN].to_vec();
        legacy[..4].copy_from_slice(&V62);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        for n in [1, 2] {
            let mut bad = World::new(42).save();
            bad[V62_LEN - 4] = n;
            resign(&mut bad);
            assert!(World::load(&bad).is_err());
        }
        let mut bad = World::new(42).save();
        bad[V62_LEN - 3] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Furniture));
    }
    #[test]
    fn dw61_migrates_without_inventing_daily_rewards_and_rejects_bad_state() {
        let old = include_str!("../../../web/tests/fixtures/dw61-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V61_LEN].to_vec();
        legacy[..4].copy_from_slice(&V61);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V61_LEN - 3] = 2;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
        let mut bad = World::new(42).save();
        bad[V61_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Journal));
    }
    #[test]
    fn dw60_defaults_original_roof_and_rejects_unearned_or_unknown_finishes() {
        let old = include_str!("../../../web/tests/fixtures/dw60-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V60_LEN].to_vec();
        legacy[..4].copy_from_slice(&V60);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        for value in [1, 4, 255] {
            let mut bad = World::new(42).save();
            bad[V60_LEN - 4] = value;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Room));
        }
    }
    #[test]
    fn dw59_migrates_original_coral_gardens_and_rejects_invalid_color_record() {
        let old = include_str!("../../../web/tests/fixtures/dw59-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V59_LEN].to_vec();
        legacy[..4].copy_from_slice(&V59);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        let mut bad = World::new(42).save();
        bad[V59_LEN - 4] = 1;
        resign(&mut bad);
        assert_eq!(World::load(&bad), Err(SaveError::Garden));
    }
    #[test]
    fn dw58_defaults_market_and_rejects_malformed_domain_ledger() {
        let old = include_str!("../../../web/tests/fixtures/dw58-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V58_LEN].to_vec();
        legacy[..4].copy_from_slice(&V58);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        let mut corrupt = World::new(42).save();
        corrupt[V58_LEN - 4] = 1;
        resign(&mut corrupt);
        assert_eq!(World::load(&corrupt), Err(SaveError::Trade));
    }
    #[test]
    fn dw57_migration_and_unpaid_or_invalid_window_seat() {
        let old = include_str!("../../../web/tests/fixtures/dw57-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V57_LEN].to_vec();
        legacy[..4].copy_from_slice(&V57);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        for value in [1, 2, 130] {
            let mut corrupt = World::new(42).save();
            corrupt[V57_LEN - 4] = value;
            resign(&mut corrupt);
            assert_eq!(World::load(&corrupt), Err(SaveError::Room));
        }
    }
    #[test]
    fn dw56_migration_preserves_room_and_table_load_rejects_blocked_or_unpaid_placement() {
        let old = include_str!("../../../web/tests/fixtures/dw56-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut legacy = World::new(42).save()[..V56_LEN].to_vec();
        legacy[..4].copy_from_slice(&V56);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(World::new(42)));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        for value in [1, 2, 66] {
            let mut corrupt = World::new(42).save();
            corrupt[V56_LEN - 4] = value;
            resign(&mut corrupt);
            assert_eq!(World::load(&corrupt), Err(SaveError::Room));
        }
    }
    #[test]
    fn dw55_rug_defaults_to_center_and_invalid_unowned_or_out_of_bounds_pose_is_rejected() {
        let old = include_str!("../../../web/tests/fixtures/dw55-developed-interchange.hex").trim();
        let expected =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(old).unwrap().save_hex(), expected);
        let mut w = World::load_hex(old).unwrap();
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.buy_woven_rug(), 1);
        let mut legacy = w.save()[..V55_LEN].to_vec();
        legacy[..4].copy_from_slice(&V55);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(w.clone()));
        legacy[0] = 0;
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Err(SaveError::Version));
        let mut corrupt = w.save();
        corrupt[V55_LEN - 4] = 129;
        resign(&mut corrupt);
        assert_eq!(World::load(&corrupt), Err(SaveError::Room));
        let mut unowned = World::new(42).save();
        unowned[V55_LEN - 4] = 1;
        resign(&mut unowned);
        assert_eq!(World::load(&unowned), Err(SaveError::Room));
    }
    #[test]
    fn dw54_developed_island_migrates_and_rug_rejects_invalid_or_unpaid_state() {
        let historical =
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim();
        let canonical =
            include_str!("../../../web/tests/fixtures/dw73-developed-interchange.hex").trim();
        let prior = World::load_hex(historical).unwrap();
        assert_eq!(prior.save_hex(), canonical);
        assert_eq!(prior.woven_rug(), 0);
        assert_eq!(prior.balance(), 80);
        assert_eq!(prior.stored_material(1), 1);
        let mut old = World::new(42).save()[..V54_LEN].to_vec();
        old[..4].copy_from_slice(&V54);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(World::new(42)));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        let mut widened = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        widened.x = 13500;
        widened.z = 14250;
        widened.facing = (0, -1);
        for id in 0..10 {
            widened.claim_milestone(id);
        }
        assert_eq!(widened.redeem_pocket_upgrade(), 1);
        assert_eq!(widened.pockets.capacity(), 30);
        let mut legacy = widened.save()[..V54_LEN].to_vec();
        legacy[..4].copy_from_slice(&V54);
        resign(&mut legacy);
        assert_eq!(World::load(&legacy), Ok(widened));
        for value in [1, 4] {
            let mut bad = World::new(42).save();
            bad[V54_LEN - 4] = value;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Room));
        }
    }
    #[test]
    fn pocket_upgrade_snapshot_requires_two_unspent_stamps() {
        let w = World::new(42);
        let mut old = w.save()[..V53_LEN].to_vec();
        old[..4].copy_from_slice(&V53);
        resign(&mut old);
        assert_eq!(World::load(&old), Ok(w.clone()));
        old[0] = 0;
        resign(&mut old);
        assert_eq!(World::load(&old), Err(SaveError::Version));
        for value in [1, 2] {
            let mut bad = w.save();
            bad[V53_LEN - 4] = value;
            resign(&mut bad);
            assert_eq!(World::load(&bad), Err(SaveError::Journal));
        }
    }
}
