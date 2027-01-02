//! Starter cottage: a bounded, separate indoor scene, using the shared fixed step.
use super::{Action, TILE, World};
pub const WIDTH: i32 = 6;
pub const DEPTH: i32 = 5;
pub const EXPANSION_COST: u64 = 500;
pub const DECOR_COST: u64 = 180;
pub const RUG_COST: u64 = 80;
pub const TABLE_COST: u64 = 120;
pub const SEAT_COST: u64 = 160;
type SolidCells = [Option<(i32, i32)>; 3];
/// Floor-only rug footprint. Coordinates describe an integer tile anchor.
/// The actual motif is inset inside the footprint and never changes collision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RugPlacement {
    pub x: u32,
    pub z: u32,
    pub turned: bool,
}
impl RugPlacement {
    pub fn footprint(self) -> (u32, u32) {
        if self.turned { (3, 4) } else { (4, 3) }
    }
    /// 0 preserves original centered default, 1 stowed, 2..129 packed anchors.
    pub fn packed(self) -> Option<u32> {
        if self.x >= 8 || self.z >= 8 {
            return None;
        }
        Some(2 + self.x + 8 * self.z + 64 * u32::from(self.turned))
    }
    fn unpack(value: u32) -> Option<Self> {
        if !(2..=129).contains(&value) {
            return None;
        }
        let value = value - 2;
        Some(Self {
            x: value % 8,
            z: (value / 8) % 8,
            turned: value >= 64,
        })
    }
    fn fits(self, width: u32, depth: u32) -> bool {
        let (w, d) = self.footprint();
        self.x + w <= width && self.z + d < depth // last floor row is reserved for the door
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub x: i32,
    pub z: i32,
    pub facing: (i32, i32),
    pub resting: bool,
}
impl Room {
    pub(super) fn from_saved(x: i32, z: i32, facing: (i32, i32), layout: u8) -> Option<Self> {
        let (width, depth) = Self::size(layout);
        if !(180..=width * TILE - 180).contains(&x)
            || !(180..=depth * TILE - 180).contains(&z)
            || !Self::passable(x, z, layout)
            || !(-1..=1).contains(&facing.0)
            || !(-1..=1).contains(&facing.1)
            || facing == (0, 0)
        {
            return None;
        }
        Some(Self {
            x,
            z,
            facing,
            resting: false,
        })
    }
    fn new(layout: u8) -> Self {
        let (width, depth) = Self::size(layout);
        Self {
            x: width * TILE / 2,
            z: depth * TILE - 750,
            facing: (0, -1),
            resting: false,
        }
    }
    pub fn size(layout: u8) -> (i32, i32) {
        if layout >= 2 { (8, 7) } else { (WIDTH, DEPTH) }
    }
    /// Furniture IDs are shared by collision and platform rendering.
    pub fn furniture(x: i32, z: i32, layout: u8) -> u32 {
        let (width, _) = Self::size(layout);
        let offset = i32::from(layout & 1);
        if layout >= 2 && x == width / 2 && z == 0 {
            return 3;
        }
        if (0..2).contains(&z) {
            if x == offset {
                return 1;
            }
            if x == width - 1 - offset {
                return 2;
            }
        }
        0
    }
    fn passable(x: i32, z: i32, layout: u8) -> bool {
        Self::passable_with_solids(x, z, layout, [None; 3])
    }
    fn passable_with_solids(x: i32, z: i32, layout: u8, solids: SolidCells) -> bool {
        let (width, depth) = Self::size(layout);
        [-180, 180].into_iter().all(|dx| {
            [-180, 180].into_iter().all(|dz| {
                let tx = (x + dx).div_euclid(TILE);
                let tz = (z + dz).div_euclid(TILE);
                (0..width).contains(&tx)
                    && (0..depth).contains(&tz)
                    && Self::furniture(tx, tz, layout) == 0
                    && !solids.contains(&Some((tx, tz)))
            })
        })
    }
    pub(super) fn walk(
        &mut self,
        dx: i32,
        dz: i32,
        facing: (i32, i32),
        layout: u8,
        solids: SolidCells,
    ) {
        self.facing = facing;
        self.resting = false;
        if Self::passable_with_solids(self.x + dx, self.z, layout, solids) {
            self.x += dx;
        }
        if Self::passable_with_solids(self.x, self.z + dz, layout, solids) {
            self.z += dz;
        }
    }
    pub fn at_door(self, layout: u8) -> bool {
        let (width, depth) = Self::size(layout);
        let center = width * TILE / 2;
        (center - 500..center + 500).contains(&self.x) && self.z >= (depth - 1) * TILE
    }
}
/// A single original solid side-table footprint. Keep the entire door row clear
/// and all walkable centers connected, with access to each fixed furnishing.
#[cfg(test)]
fn table_fits(layout: u8, table: (i32, i32)) -> bool {
    solids_fit(layout, [Some(table), None, None])
}
/// Validate the complete occupied floor, not each furnishing in isolation.
fn neighbors(bits: u64) -> u64 {
    const FIRST: u64 = 0x0101_0101_0101_0101;
    const LAST: u64 = 0x8080_8080_8080_8080;
    ((bits & !FIRST) >> 1) | ((bits & !LAST) << 1) | (bits << 8) | (bits >> 8)
}
fn solids_fit(layout: u8, solids: SolidCells) -> bool {
    let (w, d) = Room::size(layout);
    let offset = u32::from(layout & 1);
    let left = 0x101u64 << offset;
    let right = 0x101u64 << (w as u32 - 1 - offset);
    let chest = if layout >= 2 { 1u64 << (w / 2) } else { 0 };
    let floor = if layout >= 2 {
        0x00ff_ffff_ffff_ffff
    } else {
        0x0000_003f_3f3f_3f3f
    };
    let mut occupied = left | right | chest;
    for cell in solids.into_iter().flatten() {
        let (x, z) = cell;
        if !(0..w).contains(&x) || !(0..d - 1).contains(&z) {
            return false;
        }
        let bit = 1u64 << (z * 8 + x);
        if occupied & bit != 0 {
            return false;
        }
        occupied |= bit;
    }
    let open = floor & !occupied;
    let mut seen = 1u64 << ((d - 1) * 8 + w / 2);
    loop {
        let expanded = seen | (neighbors(seen) & open);
        if expanded == seen {
            break;
        }
        seen = expanded;
    }
    if seen != open {
        return false;
    }
    let adjacent = neighbors(open);
    adjacent & left != 0 && adjacent & right != 0 && (chest == 0 || adjacent & chest != 0)
}
#[cfg(test)]
fn reference_solids_fit(layout: u8, solids: SolidCells) -> bool {
    let (w, d) = Room::size(layout);
    for (i, cell) in solids.iter().enumerate() {
        let Some((x, z)) = *cell else {
            continue;
        };
        if !(0..w).contains(&x)
            || !(0..d - 1).contains(&z)
            || Room::furniture(x, z, layout) != 0
            || solids[..i].contains(cell)
        {
            return false;
        }
    }
    let open = |x: i32, z: i32| {
        (0..w).contains(&x)
            && (0..d).contains(&z)
            && !solids.contains(&Some((x, z)))
            && Room::furniture(x, z, layout) == 0
    };
    let start = ((d - 1) * 8 + w / 2) as usize;
    let mut seen = 1u64 << start;
    let mut queue = [0usize; 64];
    queue[0] = start;
    let mut read = 0;
    let mut len = 1;
    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    while read < len {
        let i = queue[read];
        read += 1;
        let x = (i % 8) as i32;
        let z = (i / 8) as i32;
        for (dx, dz) in directions {
            let (nx, nz) = (x + dx, z + dz);
            if !open(nx, nz) {
                continue;
            }
            let n = (nz * 8 + nx) as usize;
            if seen & (1u64 << n) == 0 {
                seen |= 1u64 << n;
                queue[len] = n;
                len += 1;
            }
        }
    }
    let mut required = 0u8;
    let mut accessible = 0u8;
    for z in 0..d {
        for x in 0..w {
            if open(x, z) && seen & (1u64 << ((z * 8 + x) as usize)) == 0 {
                return false;
            }
            let fixed = Room::furniture(x, z, layout);
            if fixed != 0 {
                required |= 1 << fixed;
                if directions.into_iter().any(|(dx, dz)| open(x + dx, z + dz)) {
                    accessible |= 1 << fixed;
                }
            }
        }
    }
    required == accessible
}
/// Newly reviewed arrangements leave at least one cardinal seat approach.
/// Historic saves still use the original final floor connectivity validator.
/// Move or stow an obstruction to recover an inaccessible historic seat.
fn seat_has_approach(layout: u8, solids: SolidCells) -> bool {
    if solids[1].is_none() {
        return true;
    }
    let (w, d) = Room::size(layout);
    solids[1..].iter().flatten().any(|&(x, z)| {
        [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .any(|(dx, dz)| {
                let (nx, nz) = (x + dx, z + dz);
                (0..w).contains(&nx)
                    && (0..d).contains(&nz)
                    && Room::furniture(nx, nz, layout) == 0
                    && !solids.contains(&Some((nx, nz)))
            })
    })
}
fn seat_cells(code: u32) -> [Option<(i32, i32)>; 2] {
    if !(2..=129).contains(&code) {
        return [None, None];
    }
    let n = code - 2;
    let x = (n % 8) as i32;
    let z = ((n / 8) % 8) as i32;
    let (dx, dz) = if n >= 64 { (0, 1) } else { (1, 0) };
    [Some((x, z)), Some((x + dx, z + dz))]
}
impl World {
    /// 0 unowned, 1 stowed, 2..65 are tile positions.
    pub fn side_table(&self) -> u32 {
        u32::from(self.side_table)
    }
    pub fn side_table_position(&self) -> Option<(i32, i32)> {
        let code = self.side_table();
        if code < 2 {
            return None;
        }
        let n = code - 2;
        Some(((n % 8) as i32, (n / 8) as i32))
    }
    /// Buy one solid furnishing with actual island coins.
    pub fn buy_side_table(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.side_table != 0 {
            return 3;
        }
        if self.balance() < TABLE_COST {
            return 4;
        }
        self.side_table = 1;
        1
    }
    /// 1 ready, 0 unavailable, 2 invalid or blocks movement/access, 3 stale.
    /// Move only the proposed selector; an invalid floor cell can be inspected
    /// but cannot be committed. The last row remains the door boundary.
    pub fn adjust_side_table_pose(&self, candidate: u32, dx: i32, dz: i32) -> Option<u32> {
        if self.room.is_none() || self.side_table == 0 || !(1..=65).contains(&candidate) {
            return None;
        }
        let (width, depth) = self.room_size();
        let (x, z) = if candidate == 1 {
            (width / 2, 2)
        } else {
            let n = candidate - 2;
            ((n % 8) as i32, (n / 8) as i32)
        };
        let x = (x + dx.clamp(-1, 1)).clamp(0, width - 1);
        let z = (z + dz.clamp(-1, 1)).clamp(0, depth - 1);
        Some(2 + (x + 8 * z) as u32)
    }
    pub fn side_table_preview(&self, expected: u32, desired: u32) -> u32 {
        if self.room.is_none() || self.side_table == 0 {
            return 0;
        }
        if expected != self.side_table() {
            return 3;
        }
        if !(1..=65).contains(&desired) {
            return 2;
        }
        let table = (desired >= 2).then(|| {
            let n = desired - 2;
            ((n % 8) as i32, (n / 8) as i32)
        });
        let [a, b] = self.window_seat_cells();
        if !self.valid_new_solids(self.room_layout(), [table, a, b]) {
            return 2;
        }
        1
    }
    pub fn change_side_table(&mut self, expected: u32, desired: u32) -> u32 {
        let result = self.side_table_preview(expected, desired);
        if result == 1 {
            self.side_table = desired as u8;
        }
        result
    }
    pub(super) fn valid_side_table(&self, desired: u32, layout: u8) -> bool {
        if desired <= 1 {
            return true;
        }
        if desired > 65 {
            return false;
        }
        let n = desired - 2;
        let table = ((n % 8) as i32, (n / 8) as i32);
        let [a, b] = seat_cells(self.window_seat());
        self.valid_solids(layout, [Some(table), a, b])
    }
    /// 0 unowned, 1 stowed, 2..129 packed two-tile seat anchors and rotation.
    pub fn window_seat(&self) -> u32 {
        u32::from(self.window_seat)
    }
    pub fn window_seat_cells(&self) -> [Option<(i32, i32)>; 2] {
        seat_cells(self.window_seat())
    }
    pub(super) fn room_solids(&self) -> SolidCells {
        let [a, b] = self.window_seat_cells();
        [self.side_table_position(), a, b]
    }
    fn valid_solids(&self, layout: u8, solids: SolidCells) -> bool {
        solids_fit(layout, solids)
            && self
                .room
                .is_none_or(|r| Room::passable_with_solids(r.x, r.z, layout, solids))
    }
    fn valid_new_solids(&self, layout: u8, solids: SolidCells) -> bool {
        self.valid_solids(layout, solids) && seat_has_approach(layout, solids)
    }
    pub(super) fn valid_window_seat(&self, desired: u32, layout: u8) -> bool {
        if desired <= 1 {
            return true;
        }
        if desired > 129 {
            return false;
        }
        let [a, b] = seat_cells(desired);
        self.valid_solids(layout, [self.side_table_position(), a, b])
    }
    pub fn buy_window_seat(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.window_seat != 0 {
            return 3;
        }
        if self.balance() < SEAT_COST {
            return 4;
        }
        self.window_seat = 1;
        1
    }
    /// Inspect a bounded, possibly blocked two-cell anchor without changing the island.
    pub fn adjust_window_seat_pose(
        &self,
        candidate: u32,
        dx: i32,
        dz: i32,
        rotate: bool,
    ) -> Option<u32> {
        if self.room.is_none_or(|r| r.resting)
            || self.window_seat == 0
            || !(1..=129).contains(&candidate)
        {
            return None;
        }
        let (w, d) = self.room_size();
        let (x, z, turned) = if candidate == 1 {
            (w / 2, 2, false)
        } else {
            let n = candidate - 2;
            ((n % 8) as i32, ((n / 8) % 8) as i32, n >= 64)
        };
        let x = (x + dx.clamp(-1, 1)).clamp(0, w - 1);
        let z = (z + dz.clamp(-1, 1)).clamp(0, d - 1);
        Some(2 + (x + 8 * z) as u32 + 64 * u32::from(turned ^ rotate))
    }
    pub fn window_seat_preview(&self, expected: u32, desired: u32) -> u32 {
        if self.room.is_none_or(|room| room.resting) || self.window_seat == 0 {
            return 0;
        }
        if expected != self.window_seat() {
            return 3;
        }
        if !(1..=129).contains(&desired) {
            return 2;
        }
        let [a, b] = seat_cells(desired);
        if !self.valid_new_solids(self.room_layout(), [self.side_table_position(), a, b]) {
            return 2;
        }
        1
    }
    pub fn change_window_seat(&mut self, expected: u32, desired: u32) -> u32 {
        let result = self.window_seat_preview(expected, desired);
        if result == 1 {
            self.window_seat = desired as u8;
        }
        result
    }
    /// Stable portable reviewed position code, independent from the selected pattern.
    pub fn rug_pose(&self) -> u32 {
        u32::from(self.rug_pose)
    }
    /// Visible rug placement even while outdoors, or none when unowned/stowed.
    pub fn rug_placement(&self) -> Option<RugPlacement> {
        if self.woven_rug == 0 || self.rug_pose == 1 {
            return None;
        }
        if self.rug_pose == 0 {
            let (width, _) = self.room_size();
            return Some(RugPlacement {
                x: ((width - 4) / 2) as u32,
                z: 1,
                turned: false,
            });
        }
        RugPlacement::unpack(u32::from(self.rug_pose))
    }
    /// Read a proposed valid visible footprint without changing the current rug.
    pub fn preview_rug_placement(&self, desired: u32) -> Option<RugPlacement> {
        if self.woven_rug == 0 || desired == 1 || !self.valid_rug_pose(desired) {
            return None;
        }
        if desired == 0 {
            let (width, _) = self.room_size();
            return Some(RugPlacement {
                x: ((width - 4) / 2) as u32,
                z: 1,
                turned: false,
            });
        }
        RugPlacement::unpack(desired)
    }
    /// Nudge or rotate a valid reviewed candidate, clamping to the legal footprint.
    pub fn adjust_rug_pose(&self, candidate: u32, dx: i32, dz: i32, rotate: bool) -> Option<u32> {
        if self.room.is_none() || self.woven_rug == 0 || !self.valid_rug_pose(candidate) {
            return None;
        }
        let p = self.preview_rug_placement(if candidate == 1 { 0 } else { candidate })?;
        let turned = p.turned ^ rotate;
        let (width, depth) = self.room_size();
        let (w, d) = RugPlacement { x: 0, z: 0, turned }.footprint();
        RugPlacement {
            x: (p.x as i32 + dx.clamp(-1, 1)).clamp(0, width - w as i32) as u32,
            z: (p.z as i32 + dz.clamp(-1, 1)).clamp(0, depth - 1 - d as i32) as u32,
            turned,
        }
        .packed()
    }
    /// Validate the complete proposed pose without mutating furniture, player, or balance.
    /// 1 ready, 0 unavailable, 2 out of bounds, 3 stale reviewed position.
    pub fn rug_pose_preview(&self, expected: u32, desired: u32) -> u32 {
        if self.room.is_none() || self.woven_rug == 0 {
            return 0;
        }
        if expected != self.rug_pose() {
            return 3;
        }
        if !self.valid_rug_pose(desired) {
            return 2;
        }
        1
    }
    pub fn change_rug_pose(&mut self, expected: u32, desired: u32) -> u32 {
        let result = self.rug_pose_preview(expected, desired);
        if result == 1 {
            self.rug_pose = desired as u8;
        }
        result
    }
    pub(super) fn valid_rug_pose(&self, desired: u32) -> bool {
        if desired == 0 {
            return true;
        }
        if self.woven_rug == 0 {
            return false;
        }
        if desired == 1 {
            return true;
        }
        let (w, d) = self.room_size();
        RugPlacement::unpack(desired).is_some_and(|p| p.fits(w as u32, d as u32))
    }
    /// 0 not owned, 1 tidegrass, 2 sunset, 3 storm.
    pub fn woven_rug(&self) -> u8 {
        self.woven_rug
    }
    /// 1 purchased, 2 not at counter, 3 already owned, 4 insufficient coins.
    pub fn buy_woven_rug(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.woven_rug != 0 {
            return 3;
        }
        if self.balance() < RUG_COST {
            return 4;
        }
        self.woven_rug = 1;
        1
    }
    /// A reviewed design change never spends coins or changes collision.
    /// 1 changed, 0 unavailable, 2 invalid design, 3 stale review.
    pub fn change_woven_rug(&mut self, expected: u32, design: u32) -> u32 {
        if self.room.is_none() || self.woven_rug == 0 {
            return 0;
        }
        if !(1..=3).contains(&design) {
            return 2;
        }
        if expected != u32::from(self.woven_rug) {
            return 3;
        }
        self.woven_rug = design as u8;
        1
    }
    /// 0 unowned, 1 original palette, 2 sea-glass, 3 evening ochre.
    pub fn room_decor(&self) -> u8 {
        self.room_decor
    }
    pub fn buy_decor(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.room_decor != 0 {
            return 3;
        }
        if self.balance() < DECOR_COST {
            return 4;
        }
        self.room_decor = 1;
        1
    }
    pub fn cycle_room_decor(&mut self) -> u32 {
        if self.room.is_none() || self.room_decor == 0 {
            return 0;
        }
        self.room_decor = self.room_decor % 3 + 1;
        u32::from(self.room_decor)
    }
    /// 0 original clay, 1 seaglass, 2 juniper, 3 dusk plum.
    /// Expanded cottages may choose a finish at the outdoor counter, without further cost.
    pub fn roof_finish(&self) -> u32 {
        u32::from(self.roof_finish)
    }
    /// 0 unavailable, 1 changed, 2 invalid finish, 3 stale review.
    pub fn change_roof_finish(&mut self, expected: u32, desired: u32) -> u32 {
        if !self.cottage_expanded || self.interact() != Action::House {
            return 0;
        }
        if desired > 3 {
            return 2;
        }
        if self.roof_finish() != expected {
            return 3;
        }
        self.roof_finish = desired as u8;
        1
    }
    pub fn cottage_expanded(&self) -> bool {
        self.cottage_expanded
    }
    pub fn room_layout(&self) -> u8 {
        self.cottage_layout + 2 * u8::from(self.cottage_expanded)
    }
    pub fn room_size(&self) -> (i32, i32) {
        Room::size(self.room_layout())
    }
    pub fn buy_cottage_expansion(&mut self) -> u32 {
        if self.interact() != Action::House {
            return 2;
        }
        if self.cottage_expanded {
            return 3;
        }
        if self.balance() < EXPANSION_COST {
            return 4;
        }
        // The larger layout introduces a storage chest at (4, 0).
        // Retain legal placements; stow (never discard) an obstructing item.
        let expanded_layout = self.cottage_layout + 2;
        let table = self.side_table_position();
        if !self.valid_solids(expanded_layout, [table, None, None]) {
            self.side_table = 1;
        }
        if !self.valid_new_solids(expanded_layout, self.room_solids()) {
            self.window_seat = 1;
        }
        self.cottage_expanded = true;
        1
    }
    pub fn cottage_layout(&self) -> u8 {
        self.cottage_layout
    }
    pub fn cottage_furniture(&self, x: i32, z: i32) -> u32 {
        if self.side_table_position() == Some((x, z)) {
            4
        } else if self.window_seat_cells().contains(&Some((x, z))) {
            5
        } else {
            Room::furniture(x, z, self.room_layout())
        }
    }
    /// Swap to another curated furniture arrangement only if indoors and the player fits.
    pub fn arrange_cottage(&mut self, layout: u32) -> u32 {
        let Some(room) = self.room else {
            return 0;
        };
        if layout > 1 {
            return 2;
        }
        if room.resting
            || !self.valid_new_solids(
                layout as u8 + 2 * u8::from(self.cottage_expanded),
                self.room_solids(),
            )
        {
            return 3;
        }
        self.cottage_layout = layout as u8;
        1
    }
    /// A=rest, stand, read, or report no furniture in reach. The room location
    /// stays on a safe floor tile, so standing and saving never trap the player.
    pub fn use_furniture(&mut self) -> u32 {
        let has_collection = self.collection_mask() != 0;
        let layout = self.room_layout();
        let seat = self.window_seat_cells();
        let Some(room) = self.room.as_mut() else {
            return 0;
        };
        if room.resting {
            room.resting = false;
            return 2;
        }
        let x = (room.x + room.facing.0 * 750).div_euclid(TILE);
        let z = (room.z + room.facing.1 * 750).div_euclid(TILE);
        let furniture = if seat.contains(&Some((x, z))) {
            1
        } else {
            Room::furniture(x, z, layout)
        };
        match furniture {
            1 => {
                room.resting = true;
                1
            }
            2 => {
                if has_collection {
                    5
                } else {
                    3
                }
            }
            3 => 6,
            _ => 4,
        }
    }
    pub fn room(&self) -> Option<Room> {
        self.room
    }
    /// Enter from the actual cottage counter, never remotely or with an equipped rod.
    pub fn enter_cottage(&mut self) -> bool {
        if self.room.is_some()
            || self.equipped()
            || self.can_equipped()
            || self.shovel_equipped()
            || self.net_equipped()
            || self.axe_equipped()
            || self.path_mode()
            || self.interact() != Action::House
        {
            return false;
        }
        self.room = Some(Room::new(self.room_layout()));
        true
    }
    pub fn leave_cottage(&mut self) -> bool {
        if !self
            .room
            .is_some_and(|room| room.at_door(self.room_layout()))
        {
            return false;
        }
        self.room = None;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn donated_collection_is_accessible_at_shelf_not_remotely() {
        let mut w = World::new(42);
        assert_eq!(w.collection_mask(), 0);
        w.fossil_donated = true;
        w.insect_donated = true;
        assert_eq!(w.collection_mask(), 12);
        assert_eq!(w.use_furniture(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        w.room = Some(Room {
            x: 5500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.context_hint(), 33);
        assert_eq!(w.use_furniture(), 5);
    }
    #[test]
    fn separate_room_collision_and_door_only_exit() {
        let mut w = World::new(42);
        assert!(!w.enter_cottage());
        assert!(!w.leave_cottage());
        assert!(!Room::passable(-1, 3000, 0));
        assert!(!Room::passable(6000, 3000, 0));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.rod_equipped = true;
        assert!(!w.enter_cottage());
        w.rod_equipped = false;
        w.shovel_equipped = true;
        assert!(!w.enter_cottage());
        w.shovel_equipped = false;
        w.path_mode = true;
        assert!(!w.enter_cottage());
        w.path_mode = false;
        w.net_equipped = true;
        assert!(!w.enter_cottage());
        w.net_equipped = false;
        let before = w.clone();
        assert!(w.enter_cottage());
        assert!(!w.enter_cottage());
        assert_eq!(w.interact(), Action::Nothing);
        assert_eq!(w.pickup(), crate::Pickup::Nothing);
        assert_eq!(w.toggle_rod(), 0);
        for _ in 0..60 {
            w.step(0, -100, true);
        }
        assert!(!w.leave_cottage());
        assert_eq!(w.room().unwrap().z, 250);
        for _ in 0..80 {
            w.step(-100, 0, true);
        }
        assert!(w.room().unwrap().x >= 1180);
        for _ in 0..80 {
            w.step(100, 0, true);
        }
        assert!(w.room().unwrap().x <= 4820);
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.room().unwrap().z <= 4820);
        for _ in 0..80 {
            w.step(-100, 0, true);
            if w.room().unwrap().at_door(0) {
                break;
            }
        }
        assert!(w.leave_cottage());
        assert_eq!((w.x, w.z, w.facing), (before.x, before.z, before.facing));
        let mut loaded = World::load(&w.save()).unwrap();
        assert!(loaded.enter_cottage());
        assert_eq!(World::load(&loaded.save()).unwrap(), loaded);
    }

    #[test]
    fn arranging_furniture_changes_collision_and_persists_outdoors() {
        let mut w = World::new(42);
        assert_eq!(w.arrange_cottage(1), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.arrange_cottage(2), 2);
        w.room = Some(Room {
            x: 1500,
            z: 500,
            facing: (0, 1),
            resting: false,
        });
        assert_eq!(w.arrange_cottage(1), 3);
        assert_eq!(w.cottage_layout(), 0);
        w.room = Some(Room::new(0));
        assert_eq!(w.arrange_cottage(1), 1);
        assert_eq!(w.cottage_furniture(0, 0), 0);
        assert_eq!(w.cottage_furniture(1, 1), 1);
        assert_eq!(w.cottage_furniture(4, 1), 2);
        assert_eq!(w.cottage_furniture(3, 3), 0);
        assert!(!Room::passable(1500, 500, 1));
        assert!(Room::passable(500, 500, 1));
        assert!(w.leave_cottage());
        assert_eq!(World::load(&w.save()), Ok(w));
    }

    #[test]
    fn bed_rest_and_books_are_reachable_and_safe() {
        let mut w = World::new(42);
        assert_eq!(w.use_furniture(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.enter_cottage();
        assert_eq!(w.use_furniture(), 4);
        w.room = Some(Room {
            x: 500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.use_furniture(), 1);
        assert!(w.room().unwrap().resting);
        assert_eq!(w.arrange_cottage(1), 3);
        w.step(0, 0, false);
        assert!(w.room().unwrap().resting);
        assert_eq!(w.use_furniture(), 2);
        assert!(!w.room().unwrap().resting);
        w.use_furniture();
        w.step(0, -100, false);
        assert!(!w.room().unwrap().resting);
        w.use_furniture();
        let saved = World::load(&w.save()).unwrap();
        assert!(!saved.room().unwrap().resting);
        assert_eq!(saved.room().unwrap().x, w.room().unwrap().x);
        w.room = Some(Room {
            x: 5500,
            z: 2250,
            facing: (0, -1),
            resting: false,
        });
        assert_eq!(w.use_furniture(), 3);
    }
    #[test]
    fn expanded_cottage_roof_finish_is_reviewed_free_and_independent_of_interior() {
        let mut w = World::new(42);
        assert_eq!(w.roof_finish(), 0);
        assert_eq!(w.change_roof_finish(0, 1), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 20;
        w.shells_gathered = 20;
        assert_eq!(w.change_roof_finish(0, 1), 0);
        assert_eq!(w.buy_cottage_expansion(), 1);
        let before = w.clone();
        assert_eq!(w.change_roof_finish(0, 4), 2);
        assert_eq!(w.change_roof_finish(2, 1), 3);
        assert_eq!(w, before);
        for design in [1, 2, 3, 0] {
            let old = w.roof_finish();
            assert_eq!(w.change_roof_finish(old, design), 1);
            assert_eq!(w.roof_finish(), design);
            assert_eq!(w.balance(), before.balance());
            assert_eq!(
                (w.x, w.z, w.facing, w.room_layout(), w.pockets),
                (
                    before.x,
                    before.z,
                    before.facing,
                    before.room_layout(),
                    before.pockets
                )
            );
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
        }
        assert_eq!(w.change_roof_finish(0, 2), 1);
        assert!(w.enter_cottage());
        assert_eq!(w.change_roof_finish(2, 1), 0);
        assert!(w.leave_cottage());
        assert_eq!(w.roof_finish(), 2);
    }
    #[test]
    fn cottage_expansion_purchases_actual_floor_space_and_preserves_it() {
        let mut w = World::new(42);
        assert_eq!(w.buy_cottage_expansion(), 2);
        assert_eq!(w.room_size(), (6, 5));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_cottage_expansion(), 4);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert!(w.cottage_expanded());
        assert_eq!(w.balance(), 20);
        assert_eq!(w.buy_cottage_expansion(), 3);
        assert_eq!(w.room_size(), (8, 7));
        assert!(w.enter_cottage());
        assert_eq!((w.room().unwrap().x, w.room().unwrap().z), (4000, 6250));
        assert!(w.leave_cottage());
        assert!(w.enter_cottage());
        for _ in 0..55 {
            w.step(100, 0, false);
        }
        assert!(w.room().unwrap().x > 6000);
        assert!(!w.leave_cottage());
        let copy = World::load(&w.save()).unwrap();
        assert_eq!(copy, w);
        assert_eq!(w.cottage_furniture(7, 0), 2);
        assert_eq!(w.arrange_cottage(1), 1);
        assert_eq!(w.cottage_furniture(6, 0), 2);
    }
    #[test]
    fn new_placement_cannot_enclose_seat_and_historic_save_can_recover() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 20;
        w.shells_gathered = 20;
        assert_eq!(w.buy_window_seat(), 1);
        assert_eq!(w.buy_side_table(), 1);
        assert!(w.enter_cottage());
        assert_eq!(w.arrange_cottage(1), 1);
        let seat = 66;
        let table = 18;
        let cells = [Some((0, 2)), Some((0, 0)), Some((0, 1))];
        assert!(solids_fit(1, cells));
        assert!(!seat_has_approach(1, cells));
        assert_eq!(w.change_window_seat(1, seat), 1);
        let before = w.clone();
        assert_eq!(w.side_table_preview(1, table), 2);
        assert_eq!(w.change_side_table(1, table), 2);
        assert_eq!(w, before);
        // Legacy portable state is intentionally still valid and recoverable.
        w.side_table = table as u8;
        let mut historic = World::load(&w.save()).unwrap();
        assert_eq!(historic, w);
        assert_eq!(historic.change_window_seat(seat, 1), 2);
        assert_eq!(historic.change_side_table(table, 1), 1);
        assert_eq!(historic.window_seat(), seat);
        // Reach the once-blocked approach using only cardinal walking from the doorway.
        for _ in 0..45 {
            historic.step(-100, 0, true);
        }
        for _ in 0..45 {
            historic.step(0, -100, true);
        }
        assert_eq!(historic.context_hint(), 13);
        assert_eq!(historic.use_furniture(), 1);
        assert_eq!(historic.use_furniture(), 2);
        // Restore original doorway position for subsequent arrangement checks.
        historic.room = Some(Room::new(1));
        assert_eq!(historic.balance(), 520);
        assert_eq!(historic.change_window_seat(seat, 1), 1);
        assert_eq!(historic.change_side_table(1, table), 2);
        assert_eq!(historic.change_window_seat(1, seat), 1);
        assert_eq!(historic.change_window_seat(seat, 1), 1);
        assert_eq!(historic.window_seat(), 1);
    }
    #[test]
    fn two_tile_window_seat_can_rotate_and_rest_without_blocking_other_furniture() {
        let mut w = World::new(42);
        assert_eq!(w.buy_window_seat(), 2);
        assert_eq!(w.window_seat_cells(), [None, None]);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_window_seat(), 4);
        assert!(w.enter_cottage());
        assert_eq!(w.window_seat_preview(0, 1), 0);
        assert!(w.leave_cottage());
        w.sold_shells = 16;
        w.shells_gathered = 16;
        assert_eq!(w.buy_window_seat(), 1);
        assert_eq!(w.buy_window_seat(), 3);
        assert_eq!(w.buy_side_table(), 1);
        assert_eq!(w.balance(), 360);
        assert_eq!(w.window_seat_preview(1, 2), 0);
        assert!(w.enter_cottage());
        assert_eq!(w.window_seat_preview(2, 1), 3);
        assert_eq!(w.window_seat_preview(1, 0), 2);
        assert_eq!(w.window_seat_preview(1, 130), 2);
        assert_eq!(w.window_seat_preview(1, 2), 2);
        assert_eq!(w.window_seat_preview(1, 2 + 7), 2);
        assert_eq!(w.window_seat_preview(1, 2 + 8 * 4), 2);
        let pose = 2 + 2 + 8 * 2;
        assert_eq!(w.change_window_seat(1, pose), 1);
        assert_eq!(w.window_seat_cells(), [Some((2, 2)), Some((3, 2))]);
        assert_eq!(w.cottage_furniture(3, 2), 5);
        assert_eq!(w.change_side_table(1, pose), 2);
        assert_eq!(w.change_side_table(1, 2 + 4 + 8 * 2), 1);
        assert_eq!(w.change_window_seat(pose, 2 + 3 + 8 * 2), 2);
        for _ in 0..60 {
            w.step(0, -100, true);
        }
        assert!(w.room().unwrap().z >= 3180);
        assert_eq!(w.context_hint(), 13);
        assert_eq!(w.use_furniture(), 1);
        assert_eq!(w.change_window_seat(pose, 1), 0);
        assert_eq!(w.use_furniture(), 2);
        let rotated = 2 + 2 + 8 + 64;
        assert_eq!(w.change_window_seat(pose, rotated), 1);
        assert_eq!(w.window_seat_cells(), [Some((2, 1)), Some((2, 2))]);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.change_window_seat(rotated, 1), 1);
        assert_eq!(w.window_seat_cells(), [None, None]);
        assert_eq!(w.balance(), 360);
    }
    #[test]
    fn expansion_and_arrangement_never_overlap_a_two_tile_seat() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w.sold_shells = 20;
        w.shells_gathered = 20;
        assert_eq!(w.buy_window_seat(), 1);
        assert!(w.enter_cottage());
        // Framed window layout moves the bed into column 1.
        assert_eq!(w.change_window_seat(1, 3), 1);
        assert_eq!(w.arrange_cottage(1), 3);
        // The expanded chest will occupy (4,0).
        assert_eq!(w.change_window_seat(3, 2 + 3), 1);
        assert!(w.leave_cottage());
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert_eq!(w.window_seat(), 1);
        assert_eq!(w.balance(), 140);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }
    #[test]
    fn expansion_preserves_every_legal_placement_or_stows_without_losing_ownership() {
        for layout in 0..2 {
            let mut retained = 0;
            let mut stowed = 0;
            for pose in 0..=65 {
                let mut w = World::new(42);
                w.x = 13500;
                w.z = 14250;
                w.facing = (0, -1);
                w.cottage_layout = layout;
                w.sold_shells = 16;
                w.shells_gathered = 16;
                if !w.valid_side_table(pose, layout) {
                    continue;
                }
                w.side_table = pose as u8;
                let before = w.clone();
                let will_fit = w.valid_side_table(pose, layout + 2);
                assert_eq!(crate::improvements::preview(&w, 1), 1);
                assert_eq!(w, before);
                assert_eq!(w.buy_cottage_expansion(), 1);
                assert_eq!(w.balance(), before.balance() - EXPANSION_COST);
                if will_fit {
                    retained += 1;
                    assert_eq!(w.side_table(), pose);
                } else {
                    stowed += 1;
                    assert_eq!(w.side_table(), 1);
                }
                assert_eq!(World::load(&w.save()), Ok(w.clone()));
                assert!(w.enter_cottage());
                assert_eq!(w.room_size(), (8, 7));
                if pose != 0 {
                    assert_eq!(w.side_table_preview(w.side_table(), 1), 1);
                }
            }
            assert!(retained > 10);
            if layout == 0 {
                assert!(stowed > 0);
            } else {
                assert_eq!(stowed, 0);
            }
        }
    }
    #[test]
    fn bit_floor_matches_reference_for_every_anchor_rotation_and_layout() {
        for layout in 0..4 {
            let (w, d) = Room::size(layout);
            for table in std::iter::once(None)
                .chain((-1..=d).flat_map(|z| (-1..=w).map(move |x| Some((x, z)))))
            {
                for pose in 1..=129 {
                    let [a, b] = seat_cells(pose);
                    let cells = [table, a, b];
                    assert_eq!(
                        solids_fit(layout, cells),
                        reference_solids_fit(layout, cells),
                        "{layout} {cells:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn solid_side_table_can_be_bought_once_and_cannot_block_the_door_or_player() {
        let mut w = World::new(42);
        assert_eq!(w.buy_side_table(), 2);
        assert_eq!(w.side_table_position(), None);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_side_table(), 4);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == crate::Feature::Shell {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), crate::Pickup::Collected);
                }
            }
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_bundle(1), 1);
        let balance = w.balance();
        assert!(balance >= TABLE_COST);
        assert_eq!(w.buy_side_table(), 1);
        assert_eq!(w.buy_side_table(), 3);
        assert_eq!(w.balance(), balance - TABLE_COST);
        assert_eq!(w.change_side_table(1, 2), 0);
        assert!(w.enter_cottage());
        let before = w.clone();
        assert_eq!(w.side_table_preview(1, 2 + 8 * 4), 2); // door row
        assert_eq!(w.side_table_preview(1, 2), 2); // bed
        assert_eq!(w.side_table_preview(1, 66), 2);
        assert_eq!(w.side_table_preview(1, 0), 2);
        assert_eq!(w.change_side_table(2, 1), 3);
        assert_eq!(w, before);
        let target = 2 + 3 + 8 * 2;
        assert_eq!(w.side_table_preview(1, target), 1);
        assert_eq!(w.change_side_table(1, target), 1);
        assert_eq!(w.cottage_furniture(3, 2), 4);
        // Walking north along the table's column must stop before the occupied tile.
        for _ in 0..65 {
            w.step(0, -100, true);
        }
        let r = w.room().unwrap();
        assert!(r.z >= 3180);
        assert_eq!(r.x, 3000);
        let snapshot = w.save();
        assert_eq!(World::load(&snapshot), Ok(w.clone()));
        // A reviewed attempt to move onto the current player footprint is rejected.
        let (x, z) = (r.x / 1000, r.z / 1000);
        assert_eq!(w.side_table_preview(target, 2 + (x + 8 * z) as u32), 2);
        assert_eq!(w.change_side_table(target, 1), 1);
        assert_eq!(w.cottage_furniture(3, 2), 0);
        for _ in 0..65 {
            w.step(0, -100, true);
        }
        assert!(w.room().unwrap().z < 2000);
        assert_eq!(w.balance(), balance - TABLE_COST);
    }
    #[test]
    fn all_table_placement_cells_are_bounded_and_fixed_furniture_remains_accessible() {
        for layout in 0..4 {
            let (w, d) = Room::size(layout);
            assert!(!table_fits(layout, (-1, 0)));
            assert!(!table_fits(layout, (0, -1)));
            assert!(!table_fits(layout, (w, 0)));
            assert!(!table_fits(layout, (0, d - 1)));
            let mut valid = 0;
            for z in 0..d {
                for x in 0..w {
                    if table_fits(layout, (x, z)) {
                        valid += 1;
                        assert_eq!(Room::furniture(x, z, layout), 0);
                        assert!(z < d - 1);
                    }
                }
            }
            assert!(valid > 10);
        }
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.enter_cottage());
        assert_eq!(w.side_table_preview(0, 1), 0);
        assert!(w.valid_side_table(1, 0));
        // Old layout permits (1,0), new layout uses that cell for the bed.
        w.side_table = 3;
        assert_eq!(w.arrange_cottage(1), 3);
        assert_eq!(w.cottage_layout(), 0);
    }
    #[test]
    fn rug_pose_review_rotation_stowing_and_expansion_preserve_player_and_currency() {
        let mut empty = World::new(42);
        assert_eq!(empty.rug_placement(), None);
        assert_eq!(empty.change_rug_pose(0, 1), 0);
        empty.x = 13500;
        empty.z = 14250;
        empty.facing = (0, -1);
        assert!(empty.enter_cottage());
        assert_eq!(empty.rug_pose_preview(0, 1), 0);
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.buy_woven_rug(), 1);
        assert!(w.enter_cottage());
        assert_eq!(w.adjust_rug_pose(1, 1, 0, false), Some(13));
        assert_eq!(
            w.rug_placement(),
            Some(RugPlacement {
                x: 2,
                z: 1,
                turned: false
            })
        );
        let room = w.room();
        let before = w.clone();
        assert_eq!(
            RugPlacement {
                x: 8,
                z: 0,
                turned: false
            }
            .packed(),
            None
        );
        assert_eq!(
            RugPlacement {
                x: 0,
                z: 8,
                turned: true
            }
            .packed(),
            None
        );
        assert_eq!(w.rug_pose_preview(1, 2), 3);
        for invalid in [130, 500, 2 + 7, 2 + 8 * 6, 2 + 64 + 8 * 5] {
            assert_eq!(w.change_rug_pose(0, invalid), 2);
        }
        assert_eq!(w, before);
        for p in [
            RugPlacement {
                x: 0,
                z: 0,
                turned: false,
            },
            RugPlacement {
                x: 5,
                z: 2,
                turned: true,
            },
        ] {
            let packed = p.packed().unwrap();
            let expected = w.rug_pose();
            assert_eq!(w.rug_pose_preview(expected, packed), 1);
            assert_eq!(w.change_rug_pose(expected, packed), 1);
            assert_eq!(w.rug_placement(), Some(p));
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
        }
        assert_eq!(w.change_rug_pose(w.rug_pose(), 1), 1);
        assert_eq!(w.rug_placement(), None);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(w.change_rug_pose(1, 0), 1);
        assert_eq!(
            w.rug_placement(),
            Some(RugPlacement {
                x: 2,
                z: 1,
                turned: false
            })
        );
        assert_eq!(w.balance(), 0);
        assert_eq!(w.room(), room);
        assert_eq!(w.woven_rug(), 1);
        assert_eq!(w.stored_material(1), 1);
    }
    #[test]
    fn woven_rug_costs_real_coins_once_and_reviewed_patterns_do_not_move_the_player() {
        let mut w = World::new(42);
        assert_eq!(w.buy_woven_rug(), 2);
        assert_eq!(w.change_woven_rug(0, 1), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_woven_rug(), 4);
        assert!(w.enter_cottage());
        assert_eq!(w.change_woven_rug(0, 1), 0);
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.balance(), 80);
        assert_eq!(w.buy_woven_rug(), 1);
        assert_eq!(w.balance(), 0);
        assert_eq!(w.buy_woven_rug(), 3);
        assert_eq!(w.change_woven_rug(1, 2), 0);
        assert!(w.enter_cottage());
        let position = w.room();
        assert_eq!(w.change_woven_rug(1, 0), 2);
        assert_eq!(w.change_woven_rug(1, 4), 2);
        assert_eq!(w.change_woven_rug(2, 3), 3);
        for design in [2, 3, 1] {
            assert_eq!(w.change_woven_rug(u32::from(w.woven_rug()), design), 1);
            assert_eq!(w.woven_rug(), design as u8);
            assert_eq!(w.balance(), 0);
            assert_eq!(w.room(), position);
            assert_eq!(World::load(&w.save()), Ok(w.clone()));
        }
        assert_eq!(w.stored_material(1), 1);
    }
    #[test]
    fn decor_kit_uses_earned_coins_and_applies_without_altering_layout() {
        let mut w = World::new(42);
        assert_eq!(w.buy_decor(), 2);
        assert_eq!(w.cycle_room_decor(), 0);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.buy_decor(), 4);
        w.sold_shells = 5;
        w.shells_gathered = 5;
        assert!(w.enter_cottage());
        assert_eq!(w.cycle_room_decor(), 0);
        assert!(w.leave_cottage());
        assert_eq!(w.buy_decor(), 1);
        assert_eq!(w.balance(), 20);
        assert_eq!(w.buy_decor(), 3);
        assert_eq!(w.cycle_room_decor(), 0);
        assert!(w.enter_cottage());
        let room = w.room();
        for style in [2, 3, 1, 2] {
            assert_eq!(w.cycle_room_decor(), style);
            assert_eq!(w.room_decor(), style as u8);
            assert_eq!(w.room(), room);
        }
        assert_eq!(World::load(&w.save()), Ok(w));
    }
}
