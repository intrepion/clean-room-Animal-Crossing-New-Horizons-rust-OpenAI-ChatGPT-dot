//! Fixed-size, versioned local snapshots, independent of platform storage.
use super::{Feature, SIZE, TILE, World};

const HEADER: [u8; 4] = *b"DW02";
const LEGACY: [u8; 4] = *b"DW01";
const BIT_BYTES: usize = (SIZE * SIZE) as usize / 8;
pub const SAVE_LEN: usize = 26 + BIT_BYTES + 4;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    Length,
    Version,
    Integrity,
    Position,
    Facing,
    Harvest,
}
fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2166136261u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    })
}
impl World {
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
        let hash = checksum(&out[..SAVE_LEN - 4]);
        out[SAVE_LEN - 4..].copy_from_slice(&hash.to_le_bytes());
        out
    }
    pub fn load(bytes: &[u8]) -> Result<Self, SaveError> {
        let bytes: &[u8; SAVE_LEN] = bytes.try_into().map_err(|_| SaveError::Length)?;
        let legacy = bytes[..4] == LEGACY;
        if !legacy && bytes[..4] != HEADER {
            return Err(SaveError::Version);
        }
        let at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        if checksum(&bytes[..SAVE_LEN - 4]) != at(SAVE_LEN - 4) {
            return Err(SaveError::Integrity);
        }
        let mut w = Self::new(at(4));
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
                    Feature::Twig if !legacy => twigs += 1,
                    _ => return Err(SaveError::Harvest),
                }
                w.harvested[i] = true;
            }
        }
        // Only validated shell cells can contribute; the 180-cell sand annulus and four twigs fit 19 stacks.
        w.pockets = super::pockets::Pockets::from_validated_harvest(shells, twigs);
        Ok(w)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn resign(bytes: &mut [u8; SAVE_LEN]) {
        let h = checksum(&bytes[..SAVE_LEN - 4]);
        bytes[SAVE_LEN - 4..].copy_from_slice(&h.to_le_bytes());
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
        assert_eq!(World::load(&w.save()), Ok(w));
    }
    #[test]
    fn invalid_snapshots_are_rejected() {
        let valid = World::new(42).save();
        assert_eq!(World::load(&valid[..SAVE_LEN - 1]), Err(SaveError::Length));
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
        let mut b = w.save();
        b[..4].copy_from_slice(&LEGACY);
        resign(&mut b);
        assert_eq!(World::load(&b), Ok(w));
        let i = (16 * SIZE + 14) as usize;
        b[26 + i / 8] |= 1 << (i % 8);
        resign(&mut b);
        assert_eq!(World::load(&b), Err(SaveError::Harvest));
    }
}
