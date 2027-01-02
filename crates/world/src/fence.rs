//! Original cedar fence kit: eight reusable segments, solid tile collision,
//! checked placement, and a bounded connectivity check at explicit review time.
use super::{Action, Feature, Ground, SIZE, TILE, World};
pub const COST: u64 = 100;
pub const CAPACITY: usize = 8;
pub(super) const RECORD_BYTES: usize = 1 + 2 * CAPACITY;
const TILES: usize = (SIZE * SIZE) as usize;
/// Derived two-bit lookup cache; never serialized or trusted at restore.
pub(super) const INDEX_BYTES: usize = TILES / 4;
fn index(x: i32, z: i32) -> Option<usize> {
    if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
        return None;
    }
    Some((z * SIZE + x) as usize)
}
fn decode(code: u16) -> Option<(usize, u32)> {
    if code == 0 || usize::from(code) > 2 * TILES {
        return None;
    }
    let n = usize::from(code - 1);
    Some((n / 2, (n % 2 + 1) as u32))
}
fn encode(tile: usize, style: u32) -> u16 {
    (2 * tile + style as usize) as u16
}
fn flood(walk: &[bool; TILES], start: usize, excluded: Option<usize>) -> (usize, [bool; TILES]) {
    let mut seen = [false; TILES];
    let mut pending = [0u16; TILES];
    let mut n = 0;
    let mut cursor = 0;
    if walk[start] && excluded != Some(start) {
        seen[start] = true;
        pending[n] = start as u16;
        n += 1;
    }
    while cursor < n {
        let tile = usize::from(pending[cursor]);
        cursor += 1;
        let x = (tile % SIZE as usize) as i32;
        let z = (tile / SIZE as usize) as i32;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(next) = index(x + dx, z + dz)
                && walk[next]
                && !seen[next]
                && excluded != Some(next)
            {
                seen[next] = true;
                pending[n] = next as u16;
                n += 1;
            }
        }
    }
    (n, seen)
}
impl World {
    pub fn fence_owned(&self) -> bool {
        self.fence_owned
    }
    pub fn fence_stock(&self) -> u32 {
        if self.fence_owned {
            (CAPACITY - self.fences.iter().filter(|&&n| n != 0).count()) as u32
        } else {
            0
        }
    }
    pub fn fence_style_at(&self, x: i32, z: i32) -> u32 {
        if !self.fence_owned {
            return 0;
        }
        let Some(tile) = index(x, z) else {
            return 0;
        };
        u32::from((self.fence_cache[tile / 4] >> ((tile % 4) * 2)) & 3)
    }
    fn rebuild_fence_cache(&mut self) {
        self.fence_cache.fill(0);
        for &code in &self.fences {
            if let Some((tile, style)) = decode(code) {
                self.fence_cache[tile / 4] |= (style as u8) << ((tile % 4) * 2);
            }
        }
    }
    /// 1 purchased, 2 not counter, 3 owned, 4 insufficient coins.
    pub fn buy_fence_kit(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.fence_owned {
            return 3;
        }
        if self.balance() < COST {
            return 4;
        }
        self.fence_owned = true;
        1
    }
    pub fn fence_target(&self) -> u32 {
        if !self.fence_owned
            || self.room.is_some()
            || self.active_tool() != 0
            || self.path_mode
            || self.bench_resting
        {
            return 0;
        }
        let x = (self.x + self.facing.0 * 750).div_euclid(TILE);
        let z = (self.z + self.facing.1 * 750).div_euclid(TILE);
        index(x, z).map_or(0, |i| 1 + i as u32)
    }
    fn fence_site(&self, x: i32, z: i32) -> bool {
        if (x, z) == (13, 14) || (x, z) == (18, 15) {
            return false;
        }
        if self.mira_at(x, z - 1) {
            return false;
        }
        self.benchable_tile(x, z)
    }
    fn fence_keeps_routes(&self, target: usize) -> bool {
        let mut walk = [false; TILES];
        for (i, open) in walk.iter_mut().enumerate() {
            let x = (i % SIZE as usize) as i32;
            let z = (i / SIZE as usize) as i32;
            let c = self.cell(x, z);
            *open = c.ground != Ground::Sea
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
                && !self.hole_at(x, z);
        }
        let Some(start) = index(self.x.div_euclid(TILE), self.z.div_euclid(TILE)) else {
            return false;
        };
        let (before, seen) = flood(&walk, start, None);
        if !seen[target] {
            return false;
        }
        let (after, _) = flood(&walk, start, Some(target));
        after + 1 == before
    }
    fn fence_player_overlap(&self, tile: usize) -> bool {
        [-180, 180].into_iter().any(|dx| {
            [-180, 180].into_iter().any(|dz| {
                index(
                    (self.x + dx).div_euclid(TILE),
                    (self.z + dz).div_euclid(TILE),
                ) == Some(tile)
            })
        })
    }
    /// 0 unavailable/no change, 1 place/rotate, 2 lift, 3 blocked, 4 no stock,
    /// 5 stale target or finish, 6 would isolate previously reachable land, 7 invalid.
    pub fn fence_preview(&self, target: u32, expected: u32, desired: u32) -> u32 {
        if desired > 2 || expected > 2 {
            return 7;
        }
        if self.fence_target() == 0 {
            return 0;
        }
        if self.fence_target() != target {
            return 5;
        }
        let i = (target - 1) as usize;
        let x = (i % SIZE as usize) as i32;
        let z = (i / SIZE as usize) as i32;
        let current = self.fence_style_at(x, z);
        if current != expected {
            return 5;
        }
        if current == desired {
            return 0;
        }
        if current != 0 {
            return if desired == 0 { 2 } else { 1 };
        }
        if !self.fence_site(x, z) || self.fence_player_overlap(i) {
            return 3;
        }
        if self.fence_stock() == 0 {
            return 4;
        }
        if !self.fence_keeps_routes(i) {
            return 6;
        }
        1
    }
    pub fn change_fence(&mut self, target: u32, expected: u32, desired: u32) -> u32 {
        let result = self.fence_preview(target, expected, desired);
        if matches!(result, 1 | 2) {
            let tile = (target - 1) as usize;
            if expected != 0 {
                let old = encode(tile, expected);
                let slot = self
                    .fences
                    .iter_mut()
                    .find(|v| **v == old)
                    .expect("reviewed fence");
                *slot = 0;
            }
            if desired != 0 {
                let slot = self
                    .fences
                    .iter_mut()
                    .find(|v| **v == 0)
                    .expect("reviewed stock");
                *slot = encode(tile, desired);
            }
            self.fences
                .sort_unstable_by_key(|&v| if v == 0 { u16::MAX } else { v });
            self.rebuild_fence_cache();
        }
        result
    }
    pub(super) fn encode_fences(&self) -> [u8; RECORD_BYTES] {
        let mut b = [0; RECORD_BYTES];
        b[0] = u8::from(self.fence_owned);
        for (i, v) in self.fences.iter().enumerate() {
            b[1 + 2 * i..3 + 2 * i].copy_from_slice(&v.to_le_bytes());
        }
        b
    }
    pub(super) fn load_fences(&mut self, bytes: [u8; RECORD_BYTES]) -> bool {
        if bytes[0] > 1 || self.fence_owned != (bytes[0] == 1) {
            return false;
        }
        let mut fences = [0; CAPACITY];
        let mut last = None;
        let mut trailing = false;
        for (i, slot) in fences.iter_mut().enumerate() {
            *slot = u16::from_le_bytes(bytes[1 + 2 * i..3 + 2 * i].try_into().unwrap());
            if *slot == 0 {
                trailing = true;
                continue;
            }
            let Some((tile, _)) = decode(*slot) else {
                return false;
            };
            if !self.fence_owned || trailing || last.is_some_and(|p| tile <= p) {
                return false;
            }
            let x = (tile % SIZE as usize) as i32;
            let z = (tile / SIZE as usize) as i32;
            if !self.fence_site(x, z) || self.fence_player_overlap(tile) {
                return false;
            }
            last = Some(tile);
        }
        self.fences = fences;
        self.rebuild_fence_cache();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn counter(w: &mut World) {
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
    }
    fn funded() -> World {
        let mut w = World::new(42);
        counter(&mut w);
        w.sold_shells = 10;
        w.shells_gathered = 10;
        assert_eq!(w.buy_fence_kit(), 1);
        w
    }
    #[test]
    fn fence_and_invitation_order_preserves_a_loadable_accessible_mira_site() {
        let mut w = World::new(42);
        counter(&mut w);
        w.sold_shells = 20;
        w.shells_gathered = 20;
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert_eq!(w.buy_fence_kit(), 1);
        let mut before = w.clone();
        w.x = 20500;
        w.z = 16500;
        w.facing = (0, -1);
        let target = w.fence_target();
        assert_eq!(target, 1 + 15 * 32 + 20);
        assert_eq!(w.change_fence(target, 0, 1), 1);
        counter(&mut w);
        assert_eq!(w.invite_mira(), 1);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert!(!w.mira_at(20, 14));
        assert!(!w.mira_at(20, 15));
        assert_eq!(before.invite_mira(), 1);
        assert!(before.mira_at(20, 14));
        before.x = 20500;
        before.z = 16500;
        before.facing = (0, -1);
        assert_eq!(before.change_fence(target, 0, 1), 3);
        assert_eq!(World::load(&before.save()), Ok(before));
    }
    #[test]
    fn kit_purchase_placement_rotation_lift_and_review_are_conserved() {
        let mut w = World::new(42);
        assert_eq!(w.fence_stock(), 0);
        assert_eq!(w.fence_style_at(16, 15), 0);
        assert_eq!(w.fence_target(), 0);
        assert_eq!(w.buy_fence_kit(), 2);
        counter(&mut w);
        assert_eq!(w.buy_fence_kit(), 4);
        w = funded();
        assert_eq!(w.buy_fence_kit(), 3);
        assert_eq!(w.fence_stock(), 8);
        assert_eq!(w.balance(), 300);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let t = w.fence_target();
        assert_eq!(t, 1 + 15 * 32 + 16);
        let before = w.clone();
        for (target, expected, desired, result) in [
            (t + 1, 0, 1, 5),
            (t, 1, 2, 5),
            (t, 0, 3, 7),
            (t, 3, 0, 7),
            (t, 0, 0, 0),
        ] {
            assert_eq!(w.change_fence(target, expected, desired), result);
            assert_eq!(w, before);
        }
        assert_eq!(w.change_fence(t, 0, 1), 1);
        assert_eq!(w.fence_style_at(16, 15), 1);
        assert_eq!(w.cell(16, 15).feature, Feature::Fence);
        assert!(!w.passable(16500, 15500));
        assert_eq!(w.interact(), Action::Nothing);
        assert_eq!(w.fence_stock(), 7);
        assert_eq!(w.change_fence(t, 1, 2), 1);
        assert_eq!(w.fence_style_at(16, 15), 2);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.change_fence(t, 2, 0), 2);
        assert_eq!(w.fence_stock(), 8);
        assert_eq!(w.balance(), 300);
        assert!(w.passable(16500, 15500));
        assert_eq!(w.fence_style_at(-1, 15), 0);
        assert_eq!(w.fence_style_at(16, 32), 0);
    }
    #[test]
    fn reject_disconnected_land_and_reserved_or_overlapping_targets() {
        let mut w = funded();
        w.facing = (0, 1);
        assert!(!w.fence_site(13, 14));
        assert!(!w.fence_site(18, 15));
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let t = w.fence_target();
        w.holes.fill(true);
        for i in [16 + 16 * 32, 16 + 15 * 32, 16 + 14 * 32] {
            w.holes[i] = false;
        }
        assert_eq!(w.change_fence(t, 0, 1), 6);
        w.holes.fill(false);
        w.x = 16500;
        w.z = 16050;
        w.facing = (0, -1);
        assert_eq!(w.change_fence(t, 0, 1), 3);
        w.x = -1000;
        w.z = -1000;
        assert_eq!(w.fence_target(), 0);
        assert_eq!(w.change_fence(t, 0, 1), 0);
        assert!(!w.fence_keeps_routes(0));
        w.x = 16500;
        w.z = 16500;
        assert!(!w.fence_keeps_routes(0));
        let mut walk = [false; TILES];
        walk[0] = true;
        assert_eq!(flood(&walk, 0, Some(0)).0, 0);
    }
    #[test]
    fn blocked_modes_stock_and_malformed_fence_records() {
        let mut w = funded();
        assert!(w.enter_cottage());
        assert_eq!(w.fence_target(), 0);
        assert!(w.leave_cottage());
        w.rod_equipped = true;
        assert_eq!(w.fence_target(), 0);
        w.rod_equipped = false;
        w.path_mode = true;
        assert_eq!(w.fence_target(), 0);
        w.path_mode = false;
        w.bench_resting = true;
        assert_eq!(w.fence_target(), 0);
        w.bench_resting = false;
        w.x = 13500;
        w.z = 15250;
        w.facing = (0, -1);
        let door = w.fence_target();
        assert_eq!(w.change_fence(door, 0, 1), 3);
        w.mira_site = (10 + 10 * SIZE + 1) as u16;
        assert!(!w.fence_site(10, 11));
        w.mira_site = 0;
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let target = w.fence_target();
        let mut all = [0; CAPACITY];
        let mut n = 0;
        for z in 0..SIZE {
            for x in 0..SIZE {
                let i = index(x, z).unwrap();
                if i != (target - 1) as usize
                    && w.fence_site(x, z)
                    && !w.fence_player_overlap(i)
                    && n < CAPACITY
                {
                    all[n] = encode(i, 1);
                    n += 1;
                }
            }
        }
        assert_eq!(n, CAPACITY);
        w.fences = all;
        w.rebuild_fence_cache();
        assert_eq!(w.fence_stock(), 0);
        assert_eq!(w.change_fence(target, 0, 1), 4);
        let valid = w.encode_fences();
        w.fences = [0; CAPACITY];
        w.rebuild_fence_cache();
        assert!(w.load_fences(valid));
        assert_eq!(w.fence_stock(), 0);
        w.fences = [0; CAPACITY];
        w.rebuild_fence_cache();
        let mut bad = valid;
        bad[0] = 2;
        assert!(!w.load_fences(bad));
        bad = valid;
        bad[0] = 0;
        assert!(!w.load_fences(bad));
        bad = valid;
        bad[1..3].copy_from_slice(&u16::MAX.to_le_bytes());
        assert!(!w.load_fences(bad));
        bad = valid;
        bad[1..3].fill(0);
        assert!(!w.load_fences(bad));
        bad = valid;
        bad[3..5].copy_from_slice(&all[0].to_le_bytes());
        assert!(!w.load_fences(bad));
        bad = [0; RECORD_BYTES];
        bad[0] = 1;
        bad[1..3].copy_from_slice(&encode(13 + 14 * 32, 1).to_le_bytes());
        assert!(!w.load_fences(bad));
        bad[1..3].copy_from_slice(&encode(16 + 16 * 32, 1).to_le_bytes());
        assert!(!w.load_fences(bad));
        w.fence_owned = false;
        bad[0] = 0;
        assert!(!w.load_fences(bad));
        assert_eq!(decode(u16::MAX), None);
        let mut walk = [false; TILES];
        assert_eq!(flood(&walk, 0, None).0, 0);
        walk[0] = true;
        walk[1] = true;
        walk[32] = true;
        assert_eq!(flood(&walk, 0, None).0, 3);
        assert_eq!(flood(&walk, 0, Some(1)).0, 2);
    }
    #[test]
    fn derived_cache_matches_linear_reference_for_every_tile_rotation_and_restore() {
        let mut w = funded();
        for z in 0..SIZE {
            for x in 0..SIZE {
                let idx = index(x, z).unwrap();
                for style in 1..=2 {
                    w.fences = [0; CAPACITY];
                    w.fences[0] = encode(idx, style);
                    w.rebuild_fence_cache();
                    for tile in 0..TILES {
                        let reference = w
                            .fences
                            .iter()
                            .find_map(|&code| {
                                decode(code).and_then(|(i, s)| (i == tile).then_some(s))
                            })
                            .unwrap_or(0);
                        assert_eq!(
                            w.fence_style_at((tile % 32) as i32, (tile / 32) as i32),
                            reference
                        );
                    }
                }
            }
        }
        w.fences = [0; CAPACITY];
        w.rebuild_fence_cache();
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let t = w.fence_target();
        assert_eq!(w.change_fence(t, 0, 2), 1);
        let bytes = w.save();
        let restored = World::load(&bytes).unwrap();
        assert_eq!(restored.fence_cache, w.fence_cache);
        assert_eq!(restored.save(), bytes);
        assert_eq!(w.change_fence(t, 2, 0), 2);
        assert_eq!(w.fence_cache, [0; INDEX_BYTES]);
    }
}
