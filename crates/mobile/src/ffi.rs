//! Bounded C ABI for native Swift and Kotlin/JNI adapters. No pointer is retained.
use super::{ClockFrame, Frame, Sessions};
use driftwillow_world::calendar::CivilTime;
use std::sync::{Mutex, MutexGuard, OnceLock};
static REGISTRY: OnceLock<Mutex<Sessions>> = OnceLock::new();
fn lock(sessions: &Mutex<Sessions>) -> Option<MutexGuard<'_, Sessions>> {
    sessions.lock().ok()
}
fn access<T>(default: T, op: impl FnOnce(&mut Sessions) -> T) -> T {
    lock(REGISTRY.get_or_init(|| Mutex::new(Sessions::default())))
        .map_or(default, |mut sessions| op(&mut sessions))
}
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MobileFrameV1 {
    pub valid: u32,
    pub indoor: u32,
    pub x: i32,
    pub z: i32,
    pub facing_x: i32,
    pub facing_z: i32,
    pub width: i32,
    pub depth: i32,
    pub tick: u64,
    pub coins: u64,
    pub pockets: u32,
    pub capacity: u32,
    pub active_tool: u32,
    pub resting: u32,
}
impl From<Frame> for MobileFrameV1 {
    fn from(f: Frame) -> Self {
        Self {
            valid: 1,
            indoor: u32::from(f.indoor),
            x: f.x,
            z: f.z,
            facing_x: f.fx,
            facing_z: f.fz,
            width: f.width,
            depth: f.depth,
            tick: f.tick,
            coins: f.coins,
            pockets: f.pockets as u32,
            capacity: f.capacity as u32,
            active_tool: f.tool,
            resting: u32::from(f.resting),
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MobileClockV1 {
    pub valid: u32,
    pub date: u32,
    pub minute: u32,
    pub gameplay_day: u32,
    pub phase: u32,
    pub season: u32,
    pub weather: u32,
    pub advanced: u32,
    pub watered: u32,
}
impl From<ClockFrame> for MobileClockV1 {
    fn from(f: ClockFrame) -> Self {
        Self {
            valid: 1,
            date: f.date,
            minute: f.minute,
            gameplay_day: f.gameplay_day,
            phase: f.phase,
            season: f.season,
            weather: f.weather,
            advanced: u32::from(f.advanced),
            watered: f.watered,
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_clock(id: u64) -> MobileClockV1 {
    access(MobileClockV1::default(), |s| {
        s.clock(id)
            .map_or_else(MobileClockV1::default, MobileClockV1::from)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_set_clock(
    id: u64,
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
) -> MobileClockV1 {
    let Some(time) = CivilTime::new(year, month, day, hour, minute) else {
        return MobileClockV1::default();
    };
    access(MobileClockV1::default(), |s| {
        s.sync_clock(id, time)
            .map_or_else(MobileClockV1::default, MobileClockV1::from)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_abi_version() -> u32 {
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_create(seed: u32) -> u64 {
    access(0, |s| s.create(seed).unwrap_or(0))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_destroy(id: u64) -> u32 {
    access(0, |s| u32::from(s.close(id)))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_step(id: u64, dx: i32, dz: i32, run: u32) -> u32 {
    if run > 1 {
        return 0;
    }
    access(0, |s| u32::from(s.step(id, dx, dz, run == 1)))
}
/// Advance at most six exact simulation ticks, returning UINT32_MAX for invalid requests.
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_drive(id: u64, elapsed_ns: u64, dx: i32, dz: i32, run: u32) -> u32 {
    if run > 1 {
        return u32::MAX;
    }
    access(u32::MAX, |s| {
        s.drive(id, elapsed_ns, dx, dz, run == 1)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_reset_driver(id: u64) -> u32 {
    access(0, |s| u32::from(s.reset_driver(id)))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_frame(id: u64) -> MobileFrameV1 {
    access(MobileFrameV1::default(), |s| {
        s.frame(id)
            .map_or_else(MobileFrameV1::default, MobileFrameV1::from)
    })
}
/// Packed ground and feature, or UINT32_MAX on invalid handle/coordinate.
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_tile(id: u64, x: i32, z: i32) -> u32 {
    access(u32::MAX, |s| s.tile(id, x, z).unwrap_or(u32::MAX))
}
/// Return the number of packed outdoor island tiles, or zero for an invalid handle.
/// Null or insufficient capacity returns the required count without writing.
///
/// # Safety
/// When out is non-null and capacity is sufficient, the caller must supply
/// writable, correctly aligned space for that many u32 values. No pointer is retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_tiles(id: u64, out: *mut u32, capacity: usize) -> usize {
    let Some(tiles) = access(None, |sessions| sessions.tiles(id)) else {
        return 0;
    };
    let count = tiles.len();
    if !out.is_null() && capacity >= count {
        // SAFETY: caller provides aligned writable capacity; source is our stack array.
        unsafe {
            std::ptr::copy_nonoverlapping(tiles.as_ptr(), out, count);
        }
    }
    count
}
/// Packed slot words: lower 16 bits item code, upper 16 bits count; zero empty.
/// Null or short capacity queries 30 words without writing.
/// # Safety
/// Caller supplies aligned writable space for 30 words when capacity is sufficient.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_pockets(id: u64, out: *mut u32, capacity: usize) -> usize {
    let Some(slots) = access(None, |s| s.pockets(id)) else {
        return 0;
    };
    let count = slots.len();
    if !out.is_null() && capacity >= count {
        // SAFETY: caller contract and private stack source.
        unsafe {
            std::ptr::copy_nonoverlapping(slots.as_ptr(), out, count);
        }
    }
    count
}
/// Coherent 34-word pocket and landscaping review. Null/short storage queries size only.
/// # Safety
/// A non-null sufficient buffer must provide aligned writable capacity for 34 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_snack_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    let Some(words) = access(None, |s| s.snack_review(id)) else {
        return 0;
    };
    if !out.is_null() && capacity >= words.len() {
        // SAFETY: caller provides writable capacity and source is a private stack array.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, words.len());
        }
    }
    words.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_eat_reviewed(
    id: u64,
    index: usize,
    expected: u32,
    charges: u32,
) -> u32 {
    access(u32::MAX, |s| {
        s.eat_reviewed(id, index, expected, charges)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_activate_pocket(id: u64, index: usize, expected: u32) -> u32 {
    access(u32::MAX, |s| {
        s.activate_pocket(id, index, expected).unwrap_or(u32::MAX)
    })
}
/// UINT32_MAX indicates an invalid session; zero is a legitimate game hint/result.
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_hint(id: u64) -> u32 {
    access(u32::MAX, |s| s.hint(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_pickup(id: u64) -> u32 {
    access(u32::MAX, |s| s.pickup(id).unwrap_or(u32::MAX))
}
/// Five-word friendship portrait review; null or short buffer queries count.
/// # Safety
/// Non-null sufficient output must provide five aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_friendship_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    let Some(words) = access(None, |s| s.friendship_review(id)) else {
        return 0;
    };
    if !out.is_null() && capacity >= 5 {
        // SAFETY: aligned caller-provided capacity and private source array.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 5);
        }
    }
    5
}
/// Coherent four-word tool review; null or short buffer queries size without writing.
/// # Safety
/// A non-null sufficient buffer must supply four aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_tool_ring_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    let Some(words) = access(None, |s| s.tool_ring_review(id)) else {
        return 0;
    };
    if !out.is_null() && capacity >= 4 {
        // SAFETY: caller provides capacity, source is our stack array.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 4);
        }
    }
    4
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_choose_tool(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.choose_tool(id, expected, desired).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_cycle_tool(id: u64, direction: i32) -> u32 {
    access(u32::MAX, |s| {
        s.cycle_tool(id, direction).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_net_aiming(id: u64) -> u32 {
    access(u32::MAX, |s| s.net_aiming(id).map_or(u32::MAX, u32::from))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_net_press(id: u64) -> u64 {
    access(0, |s| s.net_press(id).unwrap_or(0))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_net_release(id: u64, token: u64) -> u32 {
    access(u32::MAX, |s| s.net_release(id, token).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_net_cancel(id: u64) -> u32 {
    access(u32::MAX, |s| s.net_cancel(id).map_or(u32::MAX, u32::from))
}
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MobileToolActionV1 {
    pub valid: u32,
    pub kind: u32,
    pub code: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_tool_action(id: u64) -> MobileToolActionV1 {
    access(MobileToolActionV1::default(), |s| {
        s.tool_action(id)
            .map_or_else(MobileToolActionV1::default, |result| MobileToolActionV1 {
                valid: 1,
                kind: result.kind as u32,
                code: result.code,
            })
    })
}
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MobileInteractionV1 {
    pub valid: u32,
    pub kind: u32,
    pub code: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_interact(id: u64) -> MobileInteractionV1 {
    access(MobileInteractionV1::default(), |s| {
        s.interact(id)
            .map_or_else(MobileInteractionV1::default, |result| MobileInteractionV1 {
                valid: 1,
                kind: result.kind as u32,
                code: result.code,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_recipe_preview(id: u64, recipe: u32) -> u32 {
    access(u32::MAX, |s| {
        s.recipe_preview(id, recipe).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_craft_recipe(id: u64, recipe: u32) -> u32 {
    access(u32::MAX, |s| s.craft_recipe(id, recipe).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_improvement_preview(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.improvement_preview(id, item).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_purchase_improvement(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.purchase_improvement(id, item).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_island_stamps(id: u64) -> u32 {
    access(u32::MAX, |s| s.island_stamps(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_landscape_state(id: u64) -> u32 {
    access(u32::MAX, |s| s.landscape_state(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_toggle_landscape(id: u64) -> u32 {
    access(u32::MAX, |s| s.toggle_landscape(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_select_landscape_material(id: u64, style: u32) -> u32 {
    access(u32::MAX, |s| {
        s.select_landscape_material(id, style)
            .map(u32::from)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_improvement_cost(item: u32) -> u32 {
    driftwillow_world::improvements::COST
        .get(item as usize)
        .map_or(u32::MAX, |&cost| cost as u32)
}
/// Eight aligned u32 values, versioned daily goal review.
/// # Safety
/// A sufficient non-null output must point to eight aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_care_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.care_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 8 {
            return 8;
        }
        // SAFETY: the caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 8);
        }
        8
    })
}
/// Twenty aligned u32 values, versioned nature collection review.
/// # Safety
/// A sufficient non-null output must point to twenty aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_collection_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(fields) = s.collection_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 20 {
            return 20;
        }
        // SAFETY: the caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 20);
        }
        20
    })
}
/// Eighteen aligned u32 words for the local postcard archive.
/// # Safety
/// Sufficient non-null output points to eighteen aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_mail_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(words) = s.mail_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 18 {
            return 18;
        }
        // SAFETY: caller provides writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 18);
        }
        18
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_read_mail(id: u64, day: u32, kind: u32) -> u32 {
    access(u32::MAX, |s| s.read_mail(id, day, kind).unwrap_or(u32::MAX))
}
/// ASCII bytes, without a trailing NUL. Null or short output is a length query.
/// # Safety
/// A sufficient non-null buffer must permit writing the returned byte count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_mail_text(kind: u32, out: *mut u8, capacity: usize) -> usize {
    let Some(text) = driftwillow_world::mail::postcard_text(kind) else {
        return 0;
    };
    let length = text.len();
    if !out.is_null() && capacity >= length {
        // SAFETY: caller provides writable capacity; catalog storage is static.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, length);
        }
    }
    length
}
/// Six words: upcoming date, minute, condition, twice. Unavailable slots are
/// all u32::MAX. Invalid handles and short or null buffers do not write.
/// # Safety
/// A non-null output with capacity >= 6 must point to six writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_weather_outlook(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(slots) = s.weather_outlook(id) else {
            return 0;
        };
        if out.is_null() || capacity < 6 {
            return 6;
        }
        let mut words = [u32::MAX; 6];
        for (i, slot) in slots.into_iter().enumerate() {
            if let Some(slot) = slot {
                words[i * 3..i * 3 + 3].copy_from_slice(&[
                    slot.day,
                    slot.minute,
                    slot.weather as u32,
                ]);
            }
        }
        // SAFETY: caller guarantees writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 6);
        }
        6
    })
}
/// Two five-word event windows. Invalid handles and insufficient capacity never write.
/// # Safety
/// Non-null output with sufficient capacity must point to ten aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_island_events(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.island_events(id) else {
            return 0;
        };
        if out.is_null() || capacity < 10 {
            return 10;
        }
        // SAFETY: caller supplies sufficient writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 10);
        }
        10
    })
}
/// Eight words: version, rating, total, five measures. Read-only.
/// # Safety
/// Sufficient non-null output points to eight aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_island_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.island_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 8 {
            return 8;
        }
        // SAFETY: caller supplies sufficient writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 8);
        }
        8
    })
}
/// Bounded ASCII measure title or guidance.
/// # Safety
/// Sufficient non-null output must be writable for the returned size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_island_review_text(
    index: u32,
    part: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    let text = match part {
        0 => driftwillow_world::island_review::measure_name(index),
        1 => driftwillow_world::island_review::suggestion(index),
        _ => None,
    };
    let Some(text) = text else {
        return 0;
    };
    let n = text.len();
    if !out.is_null() && capacity >= n {
        // SAFETY: caller guarantees writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, n);
        }
    }
    n
}
/// Two words: current appearance code and at-home availability.
/// # Safety
/// Sufficient non-null output must point to two writable words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_appearance_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(fields) = s.appearance_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 2 {
            return 2;
        }
        // SAFETY: caller supplies sufficient writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 2);
        }
        2
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_appearance_change(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_appearance(id, expected, desired)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_appearance_palette(code: u32, index: u32) -> u32 {
    u16::try_from(code)
        .ok()
        .and_then(driftwillow_world::appearance::Appearance::decode)
        .and_then(|a| a.palette().get(index as usize).copied())
        .unwrap_or(u32::MAX)
}
/// ASCII option name; null and short buffers query size.
/// # Safety
/// Sufficient non-null output must be writable for the returned size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_appearance_text(
    group: u32,
    index: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    let Some(text) = driftwillow_world::appearance::option_name(group, index) else {
        return 0;
    };
    let n = text.len();
    if !out.is_null() && capacity >= n {
        // SAFETY: caller guarantees writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, n);
        }
    }
    n
}
/// Six words: day, on-pier, caught, claimed, pennants, completed.
/// # Safety
/// Sufficient non-null output must point to six aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_catch_day_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(fields) = s.catch_day_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 6 {
            return 6;
        }
        // SAFETY: caller supplies sufficient writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 6);
        }
        6
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_catch_day_claim(id: u64, day: u32) -> u32 {
    access(u32::MAX, |s| s.claim_catch_day(id, day).unwrap_or(u32::MAX))
}
/// Five words: open day, standing station, visit bits, keepsake bits, completed trails.
/// # Safety
/// With sufficient capacity, non-null output must point to five writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_trail_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.trail_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 5 {
            return 5;
        }
        // SAFETY: caller supplies sufficient writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 5);
        }
        5
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_trail_stamp(id: u64, day: u32, station: u32) -> u32 {
    access(u32::MAX, |s| {
        s.stamp_trail(id, day, station).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_trail_tile(station: u32) -> u32 {
    station
        .checked_sub(1)
        .and_then(|i| driftwillow_world::trail::STATIONS.get(i as usize))
        .map_or(0, |&(x, z)| (z * 32 + x + 1) as u32)
}
/// ASCII station name, null and short buffers query size.
/// # Safety
/// Sufficient non-null output must be writable for the returned size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_trail_text(
    station: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    let Some(text) = driftwillow_world::trail::station_name(station) else {
        return 0;
    };
    let n = text.len();
    if !out.is_null() && capacity >= n {
        // SAFETY: caller guarantees writable capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, n);
        }
    }
    n
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_conversation_code(id: u64) -> u32 {
    access(u32::MAX, |s| s.conversation_code(id).unwrap_or(u32::MAX))
}
/// ASCII dialogue. Null and short buffers query the byte count.
/// # Safety
/// A non-null buffer with sufficient capacity must be valid for that many writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_dialogue_text(
    resident: u32,
    code: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    let Some(text) = driftwillow_world::resident::dialogue_text(resident, code) else {
        return 0;
    };
    let n = text.len();
    if !out.is_null() && capacity >= n {
        // SAFETY: caller guarantees capacity.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, n);
        }
    }
    n
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_wildlife_mask(id: u64) -> u32 {
    access(u32::MAX, |s| s.wildlife_mask(id).unwrap_or(u32::MAX))
}
/// ASCII field-guide text. Null and short buffers query required length.
/// # Safety
/// Sufficient non-null output must point to the returned writable byte count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_wildlife_text(
    index: u32,
    part: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    let Some(text) = driftwillow_world::wildlife::field_guide_text(index, part) else {
        return 0;
    };
    let n = text.len();
    if !out.is_null() && capacity >= n {
        // SAFETY: caller guarantees capacity; immutable catalog storage.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), out, n);
        }
    }
    n
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_claim_care_reward(id: u64, day: u32) -> u32 {
    access(u32::MAX, |s| {
        s.claim_care_reward(id, day).unwrap_or(u32::MAX)
    })
}
/// Seven aligned u32 review values for the facing fence tile.
/// # Safety
/// A sufficient non-null output must point to seven aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_fence_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.fence_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 7 {
            return 7;
        }
        // SAFETY: the caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 7);
        }
        7
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_fence(id: u64, target: u32, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_fence(id, target, expected, desired)
            .unwrap_or(u32::MAX)
    })
}
/// Three aligned u32 words: version, availability, roof finish.
/// # Safety
/// A sufficient non-null output must point to three aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_roof_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.roof_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 3 {
            return 3;
        }
        // SAFETY: the caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 3);
        }
        3
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_roof_finish(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_roof_finish(id, expected, desired)
            .unwrap_or(u32::MAX)
    })
}
/// Five u32 words: version, available, unlocked strains, and target coordinates.
/// # Safety
/// A sufficient non-null output must point to five aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_cultivar_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(fields) = s.cultivar_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 5 {
            return 5;
        }
        // SAFETY: the caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 5);
        }
        5
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_plant_cultivar(id: u64, x: u32, z: u32, design: u32) -> u32 {
    access(u32::MAX, |s| {
        s.plant_cultivar(id, x, z, design).unwrap_or(u32::MAX)
    })
}
/// Nine aligned u64 words. Short/null buffers report the required length without writing.
/// # Safety
/// A non-null buffer of sufficient capacity must be valid for nine writable u64 values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_market_review(id: u64, out: *mut u64, capacity: usize) -> usize {
    access(0, |s| {
        let Some(fields) = s.market_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 9 {
            return 9;
        }
        // SAFETY: caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(fields.as_ptr(), out, 9);
        }
        9
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_market_trade(
    id: u64,
    slot: u32,
    price: u32,
    held: u32,
    balance: u64,
    count: u32,
) -> u32 {
    access(u32::MAX, |s| {
        s.market_trade(id, slot, price, held, balance, count)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_sale_quote(id: u64, kind: u32) -> u32 {
    access(u32::MAX, |s| s.sale_quote(id, kind).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_sell_reviewed(id: u64, kind: u32, expected: u32) -> u32 {
    access(u32::MAX, |s| {
        s.sell_reviewed(id, kind, expected).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_donation_preview(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.donation_preview(id, item).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_donate(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| s.donate(id, item).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_milestone_state(id: u64) -> u32 {
    access(u32::MAX, |s| s.milestone_state(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_milestone_progress(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.milestone_progress(id, item).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_claim_milestone(id: u64, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.claim_milestone(id, item).unwrap_or(u32::MAX)
    })
}
/// Coherent neighbor menu snapshot. Valid session with no nearby neighbor has resident=0.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileResidentV1 {
    pub valid: u32,
    pub resident: u32,
    pub day: u32,
    pub line: u32,
    pub friendship: u32,
    pub shell: u32,
    pub flower: u32,
    pub fruit: u32,
    pub errand: u32,
    pub errand_kind: u32,
    pub reward: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_resident_review(id: u64) -> MobileResidentV1 {
    access(MobileResidentV1::default(), |s| {
        s.resident_review(id)
            .map_or_else(MobileResidentV1::default, |r| MobileResidentV1 {
                valid: 1,
                resident: r.resident,
                day: r.day,
                line: r.line,
                friendship: r.friendship,
                shell: r.gifts[0],
                flower: r.gifts[1],
                fruit: r.gifts[2],
                errand: r.errand,
                errand_kind: r.errand_kind,
                reward: r.reward,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_gift_reviewed(id: u64, who: u32, day: u32, item: u32) -> u32 {
    access(u32::MAX, |s| {
        s.gift_reviewed(id, who, day, item).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_errand_reviewed(id: u64, day: u32, status: u32, kind: u32) -> u32 {
    access(u32::MAX, |s| {
        s.errand_reviewed(id, day, status, kind).unwrap_or(u32::MAX)
    })
}
/// 24 words: at-chest, total stored, eleven held counts, eleven stored counts.
/// Null or too-short caller storage returns required capacity without writing.
///
/// # Safety
/// Non-null sufficient output must point to writable storage for 24 u32 values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_storage_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(r) = s.storage_review(id) else {
            return 0;
        };
        const N: usize = 24;
        if out.is_null() || capacity < N {
            return N;
        }
        let mut words = [0u32; N];
        words[0] = u32::from(r.at_chest);
        words[1] = r.total;
        for (i, (held, stored)) in r.held.into_iter().zip(r.stored).take(11).enumerate() {
            words[2 + i] = u32::from(held);
            words[13 + i] = u32::from(stored);
        }
        // SAFETY: caller guarantees enough aligned writable memory.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, N);
        }
        N
    })
}
/// 26 words: at-chest, total stored, twelve held counts, twelve stored counts.
/// Null or too-short caller storage returns required capacity without writing.
///
/// # Safety
/// Non-null sufficient output must point to writable storage for 26 u32 values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_storage_review_v2(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(r) = s.storage_review(id) else {
            return 0;
        };
        const N: usize = 26;
        if out.is_null() || capacity < N {
            return N;
        }
        let mut words = [0u32; N];
        words[0] = u32::from(r.at_chest);
        words[1] = r.total;
        for (i, (held, stored)) in r.held.into_iter().zip(r.stored).enumerate() {
            words[2 + i] = u32::from(held);
            words[14 + i] = u32::from(stored);
        }
        // SAFETY: caller guarantees enough aligned writable memory.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, N);
        }
        N
    })
}
/// v3 preserves the first 26 review words, then appends actual chest capacity (100 or 200).
/// # Safety
/// A non-null buffer with sufficient capacity must contain 27 aligned writable u32 values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_storage_review_v3(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(r) = s.storage_review(id) else {
            return 0;
        };
        const N: usize = 27;
        if out.is_null() || capacity < N {
            return N;
        }
        let mut words = [0u32; N];
        words[0] = u32::from(r.at_chest);
        words[1] = r.total;
        for (i, (held, stored)) in r.held.into_iter().zip(r.stored).enumerate() {
            words[2 + i] = u32::from(held);
            words[14 + i] = u32::from(stored);
        }
        words[26] = r.capacity;
        // SAFETY: sufficient aligned writable buffer supplied.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, N);
        }
        N
    })
}
/// v4 is one coherent capacity and maximum-quantity observation, 51 words.
/// # Safety
/// A sufficient non-null output buffer must contain 51 aligned writable u32 values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_storage_review_v4(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(words) = s.storage_review_v4(id) else {
            return 0;
        };
        const N: usize = 51;
        if out.is_null() || capacity < N {
            return N;
        }
        // SAFETY: caller supplies a sufficient aligned writable buffer.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, N);
        }
        N
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_storage_preview(id: u64, kind: u32, count: u32, deposit: u32) -> u32 {
    if deposit > 1 {
        return u32::MAX;
    }
    access(u32::MAX, |s| {
        s.storage_preview(id, kind, count, deposit == 1)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_storage_transfer_reviewed(
    id: u64,
    kind: u32,
    count: u32,
    deposit: u32,
    expected: u64,
) -> u32 {
    if deposit > 1 {
        return u32::MAX;
    }
    access(u32::MAX, |s| {
        s.storage_transfer_reviewed(id, kind, count, deposit == 1, expected)
            .unwrap_or(u32::MAX)
    })
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileStyleV1 {
    pub valid: u32,
    pub indoors: u32,
    pub expanded: u32,
    pub layout: u32,
    pub decor: u32,
    pub outfit: u32,
    pub next_layout_status: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_style_review(id: u64) -> MobileStyleV1 {
    access(MobileStyleV1::default(), |s| {
        s.style_review(id)
            .map_or_else(MobileStyleV1::default, |r| MobileStyleV1 {
                valid: 1,
                indoors: u32::from(r.indoors),
                expanded: u32::from(r.expanded),
                layout: r.layout,
                decor: r.decor,
                outfit: r.outfit,
                next_layout_status: r.next_layout_status,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_style(id: u64, kind: u32, expected: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_style(id, kind, expected).unwrap_or(u32::MAX)
    })
}
/// 1030 words: outdoor x,z, indoors, day, bench and lantern location,
/// followed by 1024 north-up atlas tiles. Null or insufficient output queries count.
///
/// # Safety
/// Non-null sufficient output must point to writable aligned storage for 1030 u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_atlas_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(r) = s.atlas_review(id) else {
            return 0;
        };
        const N: usize = 1030;
        if out.is_null() || capacity < N {
            return N;
        }
        let header = [
            r.outdoor_x as u32,
            r.outdoor_z as u32,
            u32::from(r.indoors),
            r.day,
            r.bench_location,
            r.lantern_location,
        ];
        // SAFETY: caller guarantees the full output allocation; copies use disjoint ranges.
        unsafe {
            std::ptr::copy_nonoverlapping(header.as_ptr(), out, 6);
            std::ptr::copy_nonoverlapping(r.tiles.as_ptr(), out.add(6), 1024);
        }
        N
    })
}
/// 28 words: day, discovery count, exhibit count, and five records
/// (kind, lifetime, retained in pockets, retained in chest, exhibited).
///
/// # Safety
/// Non-null sufficient output must point to 28 aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_nature_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(r) = s.nature_review(id) else {
            return 0;
        };
        const N: usize = 28;
        if out.is_null() || capacity < N {
            return N;
        }
        let mut words = [0; N];
        words[..3].copy_from_slice(&[r.day, r.discovered, r.exhibited]);
        for (i, entry) in r.entries.into_iter().enumerate() {
            words[3 + i * 5..8 + i * 5].copy_from_slice(&[
                entry.kind,
                entry.lifetime,
                entry.held,
                entry.stored,
                u32::from(entry.donated),
            ]);
        }
        // SAFETY: the caller guarantees the output allocation.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, N);
        }
        N
    })
}
/// Separate scalar rug review preserves the existing v1 style ABI.
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_rug_style(id: u64) -> u32 {
    access(u32::MAX, |s| s.rug_style(id).unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_rug(id: u64, expected: u32, design: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_rug(id, expected, design).unwrap_or(u32::MAX)
    })
}
/// 7 words: valid, design, indoors, width, depth, current pose, visible pose.
/// # Safety
/// Non-null sufficient output must point to 7 aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_rug_pose_review(
    id: u64,
    out: *mut u32,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(words) = s.rug_pose_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 7 {
            return 7;
        }
        // SAFETY: caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 7);
        }
        7
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_adjust_rug_pose(
    id: u64,
    candidate: u32,
    dx: i32,
    dz: i32,
    rotate: u32,
) -> u32 {
    if rotate > 1 {
        return u32::MAX;
    }
    access(u32::MAX, |s| {
        s.adjust_rug_pose(id, candidate, dx, dz, rotate == 1)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_preview_rug_pose(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.preview_rug_pose(id, expected, desired)
            .unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_rug_pose(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_rug_pose(id, expected, desired).unwrap_or(u32::MAX)
    })
}
/// Nine words: version, available, width, depth, pose, horizontal and vertical masks.
/// # Safety
/// Non-null sufficient output must point to nine aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_seat_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(words) = s.seat_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 9 {
            return 9;
        }
        // SAFETY: caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 9);
        }
        9
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_preview_seat(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.preview_seat(id, expected, desired).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_seat(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_seat(id, expected, desired).unwrap_or(u32::MAX)
    })
}
/// 7 words: valid, indoors, width, depth, current table pose, valid mask low/high.
/// # Safety
/// Non-null sufficient output must point to 7 aligned writable u32 words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_table_review(id: u64, out: *mut u32, capacity: usize) -> usize {
    access(0, |s| {
        let Some(words) = s.table_review(id) else {
            return 0;
        };
        if out.is_null() || capacity < 7 {
            return 7;
        }
        // SAFETY: caller guarantees writable storage.
        unsafe {
            std::ptr::copy_nonoverlapping(words.as_ptr(), out, 7);
        }
        7
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_preview_table(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.preview_table(id, expected, desired).unwrap_or(u32::MAX)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_change_table(id: u64, expected: u32, desired: u32) -> u32 {
    access(u32::MAX, |s| {
        s.change_table(id, expected, desired).unwrap_or(u32::MAX)
    })
}
/// 35 native floats: sky RGB, terrain uniform 16 floats, actor uniform 16 floats.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MobileCameraV1 {
    pub valid: u32,
    pub sky: [f32; 3],
    pub terrain: [f32; 16],
    pub actor: [f32; 16],
}
fn uniform_floats(bytes: [u8; 64]) -> [f32; 16] {
    std::array::from_fn(|i| f32::from_ne_bytes(bytes.as_chunks::<4>().0[i]))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_camera(id: u64, view: u32, width: u32, height: u32) -> MobileCameraV1 {
    access(MobileCameraV1::default(), |s| {
        s.camera(id, view, width, height)
            .map_or_else(MobileCameraV1::default, |f| MobileCameraV1 {
                valid: 1,
                sky: f.sky,
                terrain: uniform_floats(f.terrain),
                actor: uniform_floats(f.actor),
            })
    })
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileGeometryV1 {
    pub token: u64,
    pub terrain_bytes: u32,
    pub actor_bytes: u32,
    pub stride: u32,
    pub reserved: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_prepare_geometry(id: u64) -> MobileGeometryV1 {
    access(MobileGeometryV1::default(), |s| {
        s.prepare_geometry(id)
            .map_or_else(MobileGeometryV1::default, |g| MobileGeometryV1 {
                token: g.token,
                terrain_bytes: g.terrain_bytes as u32,
                actor_bytes: g.actor_bytes as u32,
                stride: super::geometry::VERTEX_STRIDE as u32,
                reserved: 0,
            })
    })
}
/// Copy the mesh pinned by token; null or short buffer returns required bytes without writes.
/// # Safety
/// Non-null sufficient output must be valid writable storage; pointer is never retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_geometry_copy(
    id: u64,
    token: u64,
    kind: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    access(0, |s| {
        let Some(bytes) = s.geometry_bytes(id, token, kind) else {
            return 0;
        };
        if !out.is_null() && capacity >= bytes.len() {
            // SAFETY: caller contract, valid distinct source.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
            }
        }
        bytes.len()
    })
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileGeometryRefreshV1 {
    pub geometry: MobileGeometryV1,
    pub changed: u32,
    pub reserved: u32,
}
/// Zero changed bits means no CPU geometry allocation or GPU upload is needed.
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_refresh_geometry(id: u64) -> MobileGeometryRefreshV1 {
    access(MobileGeometryRefreshV1::default(), |s| {
        s.refresh_geometry(id)
            .map_or_else(MobileGeometryRefreshV1::default, |(g, changed)| {
                MobileGeometryRefreshV1 {
                    geometry: MobileGeometryV1 {
                        token: g.token,
                        terrain_bytes: g.terrain_bytes as u32,
                        actor_bytes: g.actor_bytes as u32,
                        stride: super::geometry::VERTEX_STRIDE as u32,
                        reserved: 0,
                    },
                    changed,
                    reserved: 0,
                }
            })
    })
}
/// Reusable positional controller report. Optional codes have independent validity flags.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileControlsV1 {
    pub valid: u32,
    pub running: u32,
    pub pockets: u32,
    pub camera: u32,
    pub pause: u32,
    pub pickup_valid: u32,
    pub pickup: u32,
    pub action_valid: u32,
    pub action_tool: u32,
    pub action_kind: u32,
    pub action_code: u32,
    pub catch_valid: u32,
    pub catch_code: u32,
    pub tool_valid: u32,
    pub tool: u32,
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_controls(id: u64, mask: u32) -> MobileControlsV1 {
    access(MobileControlsV1::default(), |s| {
        s.controls(id, mask)
            .map_or_else(MobileControlsV1::default, |f| {
                let (tool, kind, code) = f.action.unwrap_or((false, 0, 0));
                MobileControlsV1 {
                    valid: 1,
                    running: u32::from(f.running),
                    pockets: u32::from(f.pockets),
                    camera: u32::from(f.camera),
                    pause: u32::from(f.pause),
                    pickup_valid: u32::from(f.pickup.is_some()),
                    pickup: f.pickup.unwrap_or(0),
                    action_valid: u32::from(f.action.is_some()),
                    action_tool: u32::from(tool),
                    action_kind: kind,
                    action_code: code,
                    catch_valid: u32::from(f.catch.is_some()),
                    catch_code: f.catch.unwrap_or(0),
                    tool_valid: u32::from(f.tool.is_some()),
                    tool: f.tool.unwrap_or(0),
                }
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_controls_profile(id: u64, profile: u32) -> u32 {
    access(0, |s| u32::from(s.controls_profile(id, profile)))
}
#[unsafe(no_mangle)]
pub extern "C" fn dw_mobile_axis(value: f32) -> i32 {
    super::controls::axis(value)
}
/// Return required bytes, or zero on an invalid handle. No trailing NUL.
/// A null output or insufficient capacity returns the required size without writing.
///
/// # Safety
/// When out is non-null and capacity is at least the returned size, the caller
/// must provide writable, non-aliased memory for at least that many bytes for
/// this call. No pointer is retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_snapshot(id: u64, out: *mut u8, capacity: usize) -> usize {
    let Some(snapshot) = access(None, |s| s.snapshot(id)) else {
        return 0;
    };
    let required = snapshot.len();
    if !out.is_null() && capacity >= required {
        // SAFETY: caller supplies a valid writable allocation; source is an independent String.
        unsafe {
            std::ptr::copy_nonoverlapping(snapshot.as_ptr(), out, required);
        }
    }
    required
}
/// Validate and restore the portable snapshot; zero indicates unchanged state.
///
/// # Safety
/// The caller must supply readable memory of length bytes whenever the pointer
/// is non-null and length is between 1 and 8192. No pointer is retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_restore(id: u64, input: *const u8, length: usize) -> u32 {
    if input.is_null() || length == 0 || length > 8192 {
        return 0;
    }
    // SAFETY: limits and null checked; readable memory is the caller contract.
    let bytes = unsafe { std::slice::from_raw_parts(input, length) };
    let Ok(snapshot) = std::str::from_utf8(bytes) else {
        return 0;
    };
    access(0, |s| u32::from(s.restore(id, snapshot)))
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobileBackupV1 {
    pub valid: u32,
    pub gameplay_day: u32,
    pub canonical_bytes: u32,
    pub frame: MobileFrameV1,
}
/// Inspect one bounded portable save. No live session is read or mutated.
///
/// # Safety
/// Non-null input with length 1..8192 must point to readable memory for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_inspect_backup(
    input: *const u8,
    length: usize,
) -> MobileBackupV1 {
    if input.is_null() || length == 0 || length > 8192 {
        return MobileBackupV1::default();
    }
    // SAFETY: bounded readable range supplied by caller.
    let bytes = unsafe { std::slice::from_raw_parts(input, length) };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return MobileBackupV1::default();
    };
    super::inspect_backup(text).map_or_else(MobileBackupV1::default, |r| MobileBackupV1 {
        valid: 1,
        gameplay_day: r.gameplay_day,
        canonical_bytes: r.canonical_bytes as u32,
        frame: r.frame.into(),
    })
}
/// 1 restored, 2 invalid input, 3 stale baseline, 0 unknown handle.
///
/// # Safety
/// Both non-null pointers with lengths 1..8192 must point to readable memory for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dw_mobile_restore_reviewed(
    id: u64,
    input: *const u8,
    length: usize,
    expected: *const u8,
    expected_length: usize,
) -> u32 {
    if input.is_null()
        || length == 0
        || length > 8192
        || expected.is_null()
        || expected_length == 0
        || expected_length > 8192
    {
        return 2;
    }
    // SAFETY: both caller-supplied ranges are non-null and bounded.
    let (proposal, baseline) = unsafe {
        (
            std::slice::from_raw_parts(input, length),
            std::slice::from_raw_parts(expected, expected_length),
        )
    };
    let (Ok(proposed), Ok(expected)) =
        (std::str::from_utf8(proposal), std::str::from_utf8(baseline))
    else {
        return 2;
    };
    access(0, |s| s.restore_reviewed(id, proposed, expected))
}
#[cfg(test)]
mod tests {
    use super::*;
    static SERIAL: Mutex<()> = Mutex::new(());
    #[test]
    fn backup_review_is_bounded_and_stale_confirmation_cannot_replace_newer_state() {
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        let original = access(None, |s| s.snapshot(id)).unwrap();
        let old = include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim();
        let invalid = [255u8];
        let huge = [b'0'; 8193];
        // SAFETY: actual allocated byte slices or deliberate null/length checks.
        unsafe {
            assert_eq!(
                dw_mobile_inspect_backup(std::ptr::null(), 4),
                MobileBackupV1::default()
            );
            assert_eq!(
                dw_mobile_inspect_backup(old.as_ptr(), 0),
                MobileBackupV1::default()
            );
            assert_eq!(
                dw_mobile_inspect_backup(huge.as_ptr(), huge.len()),
                MobileBackupV1::default()
            );
            assert_eq!(
                dw_mobile_inspect_backup(invalid.as_ptr(), 1),
                MobileBackupV1::default()
            );
            assert_eq!(
                dw_mobile_inspect_backup(b"bad".as_ptr(), 3),
                MobileBackupV1::default()
            );
            let r = dw_mobile_inspect_backup(old.as_ptr(), old.len());
            assert_eq!(r.valid, 1);
            assert_eq!(r.frame.coins, 40);
            assert_eq!(r.canonical_bytes, 5974);
            assert_eq!(
                dw_mobile_restore_reviewed(
                    id,
                    std::ptr::null(),
                    1,
                    original.as_ptr(),
                    original.len()
                ),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(id, old.as_ptr(), 0, original.as_ptr(), original.len()),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(
                    id,
                    huge.as_ptr(),
                    huge.len(),
                    original.as_ptr(),
                    original.len()
                ),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(id, old.as_ptr(), old.len(), std::ptr::null(), 1),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(id, old.as_ptr(), old.len(), original.as_ptr(), 0),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(id, old.as_ptr(), old.len(), huge.as_ptr(), huge.len()),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(
                    id,
                    invalid.as_ptr(),
                    1,
                    original.as_ptr(),
                    original.len()
                ),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(id, old.as_ptr(), old.len(), invalid.as_ptr(), 1),
                2
            );
            assert_eq!(
                dw_mobile_restore_reviewed(
                    0,
                    old.as_ptr(),
                    old.len(),
                    original.as_ptr(),
                    original.len()
                ),
                0
            );
            assert_eq!(dw_mobile_step(id, 100, 0, 0), 1);
            let newer = access(None, |s| s.snapshot(id)).unwrap();
            assert_eq!(
                dw_mobile_restore_reviewed(
                    id,
                    old.as_ptr(),
                    old.len(),
                    original.as_ptr(),
                    original.len()
                ),
                3
            );
            assert_eq!(access(None, |s| s.snapshot(id)).unwrap(), newer);
            assert_eq!(
                dw_mobile_restore_reviewed(
                    id,
                    old.as_ptr(),
                    old.len(),
                    newer.as_ptr(),
                    newer.len()
                ),
                1
            );
            assert_eq!(dw_mobile_frame(id), r.frame);
        }
        assert_eq!(dw_mobile_destroy(id), 1);
    }
    #[test]
    fn ffi_returns_bounded_independent_frames_and_portable_saves() {
        let _serial = SERIAL.lock().unwrap();
        assert_eq!(dw_mobile_abi_version(), 1);
        let a = dw_mobile_create(42);
        let b = dw_mobile_create(7);
        assert_ne!(a, 0);
        assert_ne!(b, 0);
        assert_ne!(a, b);
        let before = dw_mobile_frame(a);
        let other = dw_mobile_frame(b);
        assert_eq!(
            (before.valid, before.x, before.z, before.capacity),
            (1, 16500, 16500, 20)
        );
        assert_eq!(dw_mobile_step(a, 100, 0, 0), 1);
        assert_eq!(dw_mobile_frame(a).x, 16560);
        assert_eq!(dw_mobile_step(a, 0, 0, 2), 0);
        assert_ne!(dw_mobile_hint(a), u32::MAX);
        assert_eq!(dw_mobile_pickup(a), 0);
        assert_eq!(dw_mobile_recipe_preview(a, 3), 4);
        assert_eq!(dw_mobile_craft_recipe(a, 3), 4);
        assert_eq!(dw_mobile_recipe_preview(0, 3), u32::MAX);
        assert_eq!(dw_mobile_craft_recipe(0, 3), u32::MAX);
        assert_eq!(dw_mobile_improvement_preview(a, 0), 2);
        assert_eq!(dw_mobile_purchase_improvement(a, 0), 2);
        assert_eq!(dw_mobile_island_stamps(a), 0);
        assert_eq!(dw_mobile_landscape_state(a), 256);
        assert_eq!(dw_mobile_toggle_landscape(a), 0);
        assert_eq!(dw_mobile_select_landscape_material(a, 1), 0);
        assert_eq!(dw_mobile_improvement_preview(0, 0), u32::MAX);
        assert_eq!(dw_mobile_purchase_improvement(0, 0), u32::MAX);
        assert_eq!(dw_mobile_island_stamps(0), u32::MAX);
        assert_eq!(dw_mobile_landscape_state(0), u32::MAX);
        assert_eq!(dw_mobile_toggle_landscape(0), u32::MAX);
        assert_eq!(dw_mobile_select_landscape_material(0, 1), u32::MAX);
        assert_eq!(dw_mobile_improvement_cost(3), 300);
        assert_eq!(dw_mobile_improvement_cost(10), 100);
        assert_eq!(dw_mobile_improvement_cost(11), 240);
        assert_eq!(dw_mobile_improvement_cost(13), u32::MAX);
        assert_eq!(dw_mobile_sale_quote(a, 0), 0);
        assert_eq!(dw_mobile_sell_reviewed(a, 0, 0), 2);
        let mut care = [99u32; 9];
        // SAFETY: aligned output or count-only query.
        unsafe {
            assert_eq!(dw_mobile_care_review(a, std::ptr::null_mut(), 0), 8);
            assert_eq!(dw_mobile_care_review(a, care.as_mut_ptr(), 7), 8);
            assert_eq!(care, [99; 9]);
            assert_eq!(dw_mobile_care_review(a, care.as_mut_ptr(), 9), 8);
            assert_eq!(care[0], 1);
            assert_eq!(care[8], 99);
            assert_eq!(dw_mobile_care_review(0, care.as_mut_ptr(), 9), 0);
            let mut collection = [99u32; 21];
            assert_eq!(dw_mobile_collection_review(a, std::ptr::null_mut(), 0), 20);
            assert_eq!(
                dw_mobile_collection_review(a, collection.as_mut_ptr(), 19),
                20
            );
            assert_eq!(collection, [99; 21]);
            assert_eq!(
                dw_mobile_collection_review(a, collection.as_mut_ptr(), 21),
                20
            );
            assert_eq!(collection[0], 1);
            assert_eq!(collection[20], 99);
            assert_eq!(
                dw_mobile_collection_review(0, collection.as_mut_ptr(), 21),
                0
            );
        }
        let mut mail = [99u32; 19];
        let mut text = [99u8; 129];
        // SAFETY: valid caller supplies aligned buffers, or uses a null size query.
        unsafe {
            assert_eq!(dw_mobile_mail_review(a, std::ptr::null_mut(), 0), 18);
            assert_eq!(dw_mobile_mail_review(a, mail.as_mut_ptr(), 17), 18);
            assert_eq!(mail, [99; 19]);
            assert_eq!(dw_mobile_mail_review(a, mail.as_mut_ptr(), 19), 18);
            assert_eq!(mail[18], 99);
            assert_eq!(dw_mobile_mail_review(0, mail.as_mut_ptr(), 19), 0);
            let length = dw_mobile_mail_text(1, std::ptr::null_mut(), 0);
            assert!(length > 0);
            assert!(length <= 128);
            assert_eq!(
                dw_mobile_mail_text(1, text.as_mut_ptr(), length - 1),
                length
            );
            assert_eq!(text, [99; 129]);
            assert_eq!(dw_mobile_mail_text(1, text.as_mut_ptr(), 129), length);
            assert_eq!(
                &text[..length],
                driftwillow_world::mail::postcard_text(1)
                    .unwrap()
                    .as_bytes()
            );
            assert_eq!(text[length], 99);
            assert_eq!(dw_mobile_mail_text(0, text.as_mut_ptr(), 129), 0);
        }
        // SAFETY: writable buffers supplied for exact capacity; null only queries.
        unsafe {
            let mut events = [123u32; 11];
            assert_eq!(dw_mobile_island_events(0, events.as_mut_ptr(), 11), 0);
            assert_eq!(dw_mobile_island_events(a, std::ptr::null_mut(), 0), 10);
            assert_eq!(dw_mobile_island_events(a, events.as_mut_ptr(), 9), 10);
            assert_eq!(events, [123; 11]);
            assert_eq!(dw_mobile_island_events(a, events.as_mut_ptr(), 11), 10);
            assert_eq!(events[10], 123);
            assert_eq!(
                (
                    events[0], events[1], events[2], events[5], events[6], events[7]
                ),
                (20000101, 300, 1320, 20000116, 480, 1020)
            );
            let mut weather = [123u32; 7];
            assert_eq!(dw_mobile_weather_outlook(0, weather.as_mut_ptr(), 7), 0);
            assert_eq!(dw_mobile_weather_outlook(a, std::ptr::null_mut(), 0), 6);
            assert_eq!(dw_mobile_weather_outlook(a, weather.as_mut_ptr(), 5), 6);
            assert_eq!(weather, [123; 7]);
            assert_eq!(dw_mobile_weather_outlook(a, weather.as_mut_ptr(), 7), 6);
            assert_eq!(weather[6], 123);
            assert_eq!(
                (weather[0], weather[1], weather[3], weather[4]),
                (20000101, 900, 20000101, 1080)
            );
            assert!(weather[2] < 4);
        }
        // SAFETY: exact writable arrays or explicit query.
        unsafe {
            let mut trail = [99u32; 6];
            assert_eq!(dw_mobile_trail_review(0, trail.as_mut_ptr(), 6), 0);
            assert_eq!(dw_mobile_trail_review(a, std::ptr::null_mut(), 0), 5);
            assert_eq!(dw_mobile_trail_review(a, trail.as_mut_ptr(), 4), 5);
            assert_eq!(trail, [99; 6]);
            assert_eq!(dw_mobile_trail_review(a, trail.as_mut_ptr(), 6), 5);
            assert_eq!(trail[5], 99);
            let mut text = [99u8; 65];
            let n = dw_mobile_trail_text(4, std::ptr::null_mut(), 0);
            assert_eq!(dw_mobile_trail_text(4, text.as_mut_ptr(), n - 1), n);
            assert_eq!(text, [99; 65]);
            assert_eq!(dw_mobile_trail_text(4, text.as_mut_ptr(), 65), n);
            assert_eq!(text[n], 99);
            assert_eq!(&text[..n], b"West shell cove");
            assert_eq!(dw_mobile_trail_text(5, text.as_mut_ptr(), 65), 0);
        }
        // SAFETY: exact writable arrays or explicit query.
        unsafe {
            let mut words = [99u32; 3];
            assert_eq!(dw_mobile_appearance_review(0, words.as_mut_ptr(), 3), 0);
            assert_eq!(dw_mobile_appearance_review(a, std::ptr::null_mut(), 0), 2);
            assert_eq!(dw_mobile_appearance_review(a, words.as_mut_ptr(), 1), 2);
            assert_eq!(words, [99; 3]);
            assert_eq!(dw_mobile_appearance_review(a, words.as_mut_ptr(), 3), 2);
            assert_eq!(words[2], 99);
            let mut text = [99u8; 65];
            let n = dw_mobile_appearance_text(3, 3, std::ptr::null_mut(), 0);
            assert_eq!(dw_mobile_appearance_text(3, 3, text.as_mut_ptr(), n - 1), n);
            assert_eq!(text, [99; 65]);
            assert_eq!(dw_mobile_appearance_text(3, 3, text.as_mut_ptr(), 65), n);
            assert_eq!(text[n], 99);
            assert_eq!(&text[..n], b"Short bun");
            assert_eq!(dw_mobile_appearance_text(4, 0, text.as_mut_ptr(), 65), 0);
        }
        // SAFETY: real writable arrays or explicit size queries.
        unsafe {
            let mut review = [99u32; 9];
            assert_eq!(dw_mobile_island_review(0, review.as_mut_ptr(), 9), 0);
            assert_eq!(dw_mobile_island_review(a, std::ptr::null_mut(), 0), 8);
            assert_eq!(dw_mobile_island_review(a, review.as_mut_ptr(), 7), 8);
            assert_eq!(review, [99; 9]);
            assert_eq!(dw_mobile_island_review(a, review.as_mut_ptr(), 9), 8);
            assert_eq!(review[8], 99);
            let mut text = [99u8; 129];
            let n = dw_mobile_island_review_text(0, 0, std::ptr::null_mut(), 0);
            assert_eq!(
                dw_mobile_island_review_text(0, 0, text.as_mut_ptr(), n - 1),
                n
            );
            assert_eq!(text, [99; 129]);
            assert_eq!(
                dw_mobile_island_review_text(0, 0, text.as_mut_ptr(), 129),
                n
            );
            assert_eq!(&text[..n], b"Growing spaces");
            assert_eq!(text[n], 99);
            assert!(dw_mobile_island_review_text(0, 1, text.as_mut_ptr(), 129) > 0);
            assert_eq!(
                dw_mobile_island_review_text(5, 0, text.as_mut_ptr(), 129),
                0
            );
            assert_eq!(
                dw_mobile_island_review_text(0, 2, text.as_mut_ptr(), 129),
                0
            );
        }
        assert_eq!(dw_mobile_appearance_change(0, 0, 0), u32::MAX);
        assert_ne!(dw_mobile_appearance_change(a, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_appearance_palette(0, 0), 0xE6B997);
        assert_eq!(dw_mobile_appearance_palette(0, 3), u32::MAX);
        assert_eq!(dw_mobile_appearance_palette(65536, 0), u32::MAX);
        assert_eq!(dw_mobile_appearance_palette(7, 0), u32::MAX);
        assert_eq!(dw_mobile_trail_tile(0), 0);
        assert_eq!(dw_mobile_trail_tile(1), 80);
        assert_eq!(dw_mobile_trail_stamp(a, 0, 0), 0);
        // SAFETY: actual writable arrays or explicit count query.
        unsafe {
            let mut catch_day = [99u32; 7];
            assert_eq!(dw_mobile_catch_day_review(0, catch_day.as_mut_ptr(), 7), 0);
            assert_eq!(dw_mobile_catch_day_review(a, std::ptr::null_mut(), 0), 6);
            assert_eq!(dw_mobile_catch_day_review(a, catch_day.as_mut_ptr(), 5), 6);
            assert_eq!(catch_day, [99; 7]);
            assert_eq!(dw_mobile_catch_day_review(a, catch_day.as_mut_ptr(), 7), 6);
            assert_eq!(catch_day[6], 99);
        }
        assert_eq!(dw_mobile_catch_day_claim(a, 0), 0);
        assert_eq!(dw_mobile_catch_day_claim(0, 0), u32::MAX);
        assert_eq!(dw_mobile_trail_stamp(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_conversation_code(a), 0);
        assert_eq!(dw_mobile_conversation_code(0), u32::MAX);
        // SAFETY: writable arrays, or null for size query.
        unsafe {
            let mut line = [99u8; 129];
            let n = dw_mobile_dialogue_text(2, 18, std::ptr::null_mut(), 0);
            assert!((20..=128).contains(&n));
            assert_eq!(dw_mobile_dialogue_text(2, 18, line.as_mut_ptr(), n - 1), n);
            assert_eq!(line, [99; 129]);
            assert_eq!(dw_mobile_dialogue_text(2, 18, line.as_mut_ptr(), 129), n);
            assert_eq!(line[n], 99);
            assert_eq!(
                &line[..n],
                driftwillow_world::resident::dialogue_text(2, 18)
                    .unwrap()
                    .as_bytes()
            );
            assert_eq!(dw_mobile_dialogue_text(2, 19, line.as_mut_ptr(), 129), 0);
        }
        assert_eq!(dw_mobile_wildlife_mask(a), 1);
        assert_eq!(dw_mobile_wildlife_mask(0), u32::MAX);
        let mut guide = [99u8; 65];
        // SAFETY: callers provide writable buffers or null for a size query.
        unsafe {
            let n = dw_mobile_wildlife_text(5, 1, std::ptr::null_mut(), 0);
            assert!(n > 0);
            assert!(n <= 64);
            assert_eq!(dw_mobile_wildlife_text(5, 1, guide.as_mut_ptr(), n - 1), n);
            assert_eq!(guide, [99; 65]);
            assert_eq!(dw_mobile_wildlife_text(5, 1, guide.as_mut_ptr(), 65), n);
            assert_eq!(guide[n], 99);
            assert_eq!(
                &guide[..n],
                driftwillow_world::wildlife::SPECIMEN_WINDOWS[5].as_bytes()
            );
            assert_eq!(dw_mobile_wildlife_text(6, 0, guide.as_mut_ptr(), 65), 0);
        }
        assert_eq!(dw_mobile_read_mail(a, 0, 0), 2);
        assert_eq!(dw_mobile_read_mail(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_claim_care_reward(a, 0), 0);
        assert_eq!(dw_mobile_claim_care_reward(0, 0), u32::MAX);
        let mut fence = [99u32; 8];
        // SAFETY: aligned output or count-only query.
        unsafe {
            assert_eq!(dw_mobile_fence_review(a, std::ptr::null_mut(), 0), 7);
            assert_eq!(dw_mobile_fence_review(a, fence.as_mut_ptr(), 6), 7);
            assert_eq!(fence, [99; 8]);
            assert_eq!(dw_mobile_fence_review(a, fence.as_mut_ptr(), 8), 7);
            assert_eq!(fence[0], 1);
            assert_eq!(fence[7], 99);
            assert_eq!(dw_mobile_fence_review(0, fence.as_mut_ptr(), 8), 0);
        }
        assert_eq!(dw_mobile_change_fence(a, 0, 0, 1), 0);
        assert_eq!(dw_mobile_change_fence(0, 0, 0, 1), u32::MAX);
        let mut roof = [99u32; 4];
        // SAFETY: aligned array or count-only query.
        unsafe {
            assert_eq!(dw_mobile_roof_review(a, std::ptr::null_mut(), 0), 3);
            assert_eq!(dw_mobile_roof_review(a, roof.as_mut_ptr(), 2), 3);
            assert_eq!(roof, [99; 4]);
            assert_eq!(dw_mobile_roof_review(a, roof.as_mut_ptr(), 4), 3);
            assert_eq!(roof[0], 1);
            assert_eq!(roof[3], 99);
            assert_eq!(dw_mobile_roof_review(0, roof.as_mut_ptr(), 4), 0);
        }
        assert_eq!(dw_mobile_change_roof_finish(a, 0, 1), 0);
        assert_eq!(dw_mobile_change_roof_finish(0, 0, 1), u32::MAX);
        let mut cultivar = [99u32; 6];
        // SAFETY: actual aligned output or count query.
        unsafe {
            assert_eq!(dw_mobile_cultivar_review(a, std::ptr::null_mut(), 0), 5);
            assert_eq!(dw_mobile_cultivar_review(a, cultivar.as_mut_ptr(), 4), 5);
            assert_eq!(cultivar, [99; 6]);
            assert_eq!(dw_mobile_cultivar_review(a, cultivar.as_mut_ptr(), 6), 5);
            assert_eq!(cultivar[0], 1);
            assert_eq!(cultivar[5], 99);
            assert_eq!(dw_mobile_cultivar_review(0, cultivar.as_mut_ptr(), 6), 0);
        }
        assert_eq!(dw_mobile_plant_cultivar(a, 0, 0, 0), 5);
        assert_eq!(dw_mobile_plant_cultivar(0, 0, 0, 0), u32::MAX);
        let mut market = [99u64; 10];
        // SAFETY: real writable array or explicit size query.
        unsafe {
            assert_eq!(dw_mobile_market_review(a, std::ptr::null_mut(), 0), 9);
            assert_eq!(dw_mobile_market_review(a, market.as_mut_ptr(), 8), 9);
            assert_eq!(market, [99; 10]);
            assert_eq!(dw_mobile_market_review(a, market.as_mut_ptr(), 10), 9);
            assert_eq!(market[0], 1);
            assert_eq!(market[9], 99);
            assert_eq!(dw_mobile_market_review(0, market.as_mut_ptr(), 10), 0);
        }
        assert_eq!(dw_mobile_market_trade(a, 0, 0, 0, 0, 1), 0);
        assert_eq!(dw_mobile_market_trade(0, 0, 0, 0, 0, 1), u32::MAX);
        assert_eq!(dw_mobile_donation_preview(a, 10), 2);
        assert_eq!(dw_mobile_donate(a, 10), 2);
        assert_eq!(dw_mobile_milestone_state(a), 0);
        assert_eq!(dw_mobile_milestone_progress(a, 0), 5 << 16);
        assert_eq!(dw_mobile_claim_milestone(a, 0), 0);
        assert_eq!(dw_mobile_sale_quote(0, 0), u32::MAX);
        assert_eq!(dw_mobile_sell_reviewed(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_donation_preview(0, 10), u32::MAX);
        assert_eq!(dw_mobile_donate(0, 10), u32::MAX);
        assert_eq!(dw_mobile_milestone_state(0), u32::MAX);
        assert_eq!(dw_mobile_milestone_progress(0, 0), u32::MAX);
        assert_eq!(dw_mobile_claim_milestone(0, 0), u32::MAX);
        assert_eq!(
            dw_mobile_resident_review(a),
            MobileResidentV1 {
                valid: 1,
                ..Default::default()
            }
        );
        assert_eq!(dw_mobile_resident_review(0), MobileResidentV1::default());
        assert_eq!(dw_mobile_gift_reviewed(a, 1, 0, 1), 4);
        assert_eq!(dw_mobile_errand_reviewed(a, 0, 1, 1), 2);
        assert_eq!(dw_mobile_gift_reviewed(0, 1, 0, 1), u32::MAX);
        assert_eq!(dw_mobile_errand_reviewed(0, 0, 1, 1), u32::MAX);
        let mut chest = [99u32; 25];
        // SAFETY: null is a size query; short and full buffers are writable.
        unsafe {
            assert_eq!(dw_mobile_storage_review(a, std::ptr::null_mut(), 0), 24);
            assert_eq!(dw_mobile_storage_review(a, chest.as_mut_ptr(), 23), 24);
            assert_eq!(chest, [99; 25]);
            assert_eq!(dw_mobile_storage_review(a, chest.as_mut_ptr(), 25), 24);
            assert_eq!(chest[24], 99);
            assert_eq!(chest[0], 0);
            assert_eq!(dw_mobile_storage_review(0, chest.as_mut_ptr(), 25), 0);
            let mut full = [99u32; 27];
            let mut maxima = [99u32; 52];
            assert_eq!(dw_mobile_storage_review_v4(0, maxima.as_mut_ptr(), 52), 0);
            assert_eq!(dw_mobile_storage_review_v4(a, std::ptr::null_mut(), 0), 51);
            assert_eq!(dw_mobile_storage_review_v4(a, maxima.as_mut_ptr(), 50), 51);
            assert_eq!(maxima, [99; 52]);
            assert_eq!(dw_mobile_storage_review_v4(a, maxima.as_mut_ptr(), 52), 51);
            assert_eq!(maxima[26], 100);
            assert_eq!(maxima[27], 0);
            assert_eq!(maxima[39], 0);
            assert_eq!(maxima[51], 99);
            let mut expanded = [99u32; 28];
            assert_eq!(dw_mobile_storage_review_v3(0, expanded.as_mut_ptr(), 28), 0);
            assert_eq!(dw_mobile_storage_review_v3(a, std::ptr::null_mut(), 0), 27);
            assert_eq!(
                dw_mobile_storage_review_v3(a, expanded.as_mut_ptr(), 26),
                27
            );
            assert_eq!(expanded, [99; 28]);
            assert_eq!(
                dw_mobile_storage_review_v3(a, expanded.as_mut_ptr(), 28),
                27
            );
            assert_eq!(expanded[26], 100);
            assert_eq!(expanded[27], 99);
            assert_eq!(dw_mobile_storage_review_v2(a, std::ptr::null_mut(), 0), 26);
            assert_eq!(dw_mobile_storage_review_v2(a, full.as_mut_ptr(), 25), 26);
            assert_eq!(full, [99; 27]);
            assert_eq!(dw_mobile_storage_review_v2(a, full.as_mut_ptr(), 27), 26);
            assert_eq!(full[0], 0);
            assert_eq!(full[26], 99);
            assert_eq!(dw_mobile_storage_review_v2(0, full.as_mut_ptr(), 27), 0);
        }
        assert_eq!(dw_mobile_storage_preview(a, 1, 1, 0), 2);
        assert_eq!(dw_mobile_storage_preview(a, 1, 1, 2), u32::MAX);
        assert_eq!(dw_mobile_storage_preview(0, 1, 1, 0), u32::MAX);
        assert_eq!(dw_mobile_storage_transfer_reviewed(a, 1, 1, 0, 0), 2);
        assert_eq!(dw_mobile_storage_transfer_reviewed(a, 1, 1, 2, 0), u32::MAX);
        assert_eq!(dw_mobile_storage_transfer_reviewed(0, 1, 1, 0, 0), u32::MAX);
        assert_eq!(
            dw_mobile_style_review(a),
            MobileStyleV1 {
                valid: 1,
                ..Default::default()
            }
        );
        assert_eq!(dw_mobile_style_review(0), MobileStyleV1::default());
        assert_eq!(dw_mobile_change_style(a, 0, 0), 0);
        assert_eq!(dw_mobile_change_style(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_rug_style(a), 0);
        assert_eq!(dw_mobile_rug_style(0), u32::MAX);
        assert_eq!(dw_mobile_change_rug(a, 0, 1), 0);
        assert_eq!(dw_mobile_change_rug(0, 0, 1), u32::MAX);
        let mut pose = [99u32; 8];
        // SAFETY: actual caller provides storage or a null count query.
        unsafe {
            assert_eq!(dw_mobile_rug_pose_review(a, std::ptr::null_mut(), 0), 7);
            assert_eq!(dw_mobile_rug_pose_review(a, pose.as_mut_ptr(), 6), 7);
            assert_eq!(pose, [99; 8]);
            assert_eq!(dw_mobile_rug_pose_review(a, pose.as_mut_ptr(), 8), 7);
            assert_eq!(pose, [1, 0, 0, 6, 5, 0, 0, 99]);
            assert_eq!(dw_mobile_rug_pose_review(0, pose.as_mut_ptr(), 8), 0);
        }
        assert_eq!(dw_mobile_adjust_rug_pose(a, 0, 1, 0, 2), u32::MAX);
        assert_eq!(dw_mobile_adjust_rug_pose(a, 0, 1, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_preview_rug_pose(a, 0, 1), 0);
        assert_eq!(dw_mobile_preview_rug_pose(0, 0, 1), u32::MAX);
        assert_eq!(dw_mobile_change_rug_pose(a, 0, 1), 0);
        assert_eq!(dw_mobile_change_rug_pose(0, 0, 1), u32::MAX);
        let mut seat = [99u32; 10];
        // SAFETY: actual caller supplies the array or count query.
        unsafe {
            assert_eq!(dw_mobile_seat_review(a, std::ptr::null_mut(), 0), 9);
            assert_eq!(dw_mobile_seat_review(a, seat.as_mut_ptr(), 8), 9);
            assert_eq!(seat, [99; 10]);
            assert_eq!(dw_mobile_seat_review(a, seat.as_mut_ptr(), 10), 9);
            assert_eq!(seat, [1, 0, 6, 5, 0, 0, 0, 0, 0, 99]);
            assert_eq!(dw_mobile_seat_review(0, seat.as_mut_ptr(), 10), 0);
        }
        assert_eq!(dw_mobile_preview_seat(a, 0, 1), 0);
        assert_eq!(dw_mobile_preview_seat(0, 0, 1), u32::MAX);
        assert_eq!(dw_mobile_change_seat(a, 0, 1), 0);
        assert_eq!(dw_mobile_change_seat(0, 0, 1), u32::MAX);
        let mut table = [99u32; 8];
        // SAFETY: actual caller supplies the array or count query.
        unsafe {
            assert_eq!(dw_mobile_table_review(a, std::ptr::null_mut(), 0), 7);
            assert_eq!(dw_mobile_table_review(a, table.as_mut_ptr(), 6), 7);
            assert_eq!(table, [99; 8]);
            assert_eq!(dw_mobile_table_review(a, table.as_mut_ptr(), 8), 7);
            assert_eq!(table, [1, 0, 6, 5, 0, 0, 0, 99]);
            assert_eq!(dw_mobile_table_review(0, table.as_mut_ptr(), 8), 0);
        }
        assert_eq!(dw_mobile_preview_table(a, 0, 1), 0);
        assert_eq!(dw_mobile_preview_table(0, 0, 1), u32::MAX);
        assert_eq!(dw_mobile_change_table(a, 0, 1), 0);
        assert_eq!(dw_mobile_change_table(0, 0, 1), u32::MAX);

        let mut nature = [99u32; 29];
        // SAFETY: caller buffers have their declared capacities.
        unsafe {
            assert_eq!(dw_mobile_nature_review(a, std::ptr::null_mut(), 0), 28);
            assert_eq!(dw_mobile_nature_review(a, nature.as_mut_ptr(), 27), 28);
            assert_eq!(nature, [99; 29]);
            assert_eq!(dw_mobile_nature_review(a, nature.as_mut_ptr(), 29), 28);
            assert_eq!(nature[28], 99);
            assert_eq!(nature[1..3], [0, 0]);
            assert_eq!(
                [nature[3], nature[8], nature[13], nature[18], nature[23]],
                [4, 5, 10, 12, 13]
            );
            assert_eq!(dw_mobile_nature_review(0, nature.as_mut_ptr(), 29), 0);
        }

        let mut atlas = [99u32; 1031];
        // SAFETY: bounded real caller output or null count query.
        unsafe {
            assert_eq!(dw_mobile_atlas_review(a, std::ptr::null_mut(), 0), 1030);
            assert_eq!(dw_mobile_atlas_review(a, atlas.as_mut_ptr(), 1029), 1030);
            assert_eq!(atlas, [99; 1031]);
            assert_eq!(dw_mobile_atlas_review(a, atlas.as_mut_ptr(), 1031), 1030);
            assert_eq!(atlas[1030], 99);
            assert_eq!(atlas[0], dw_mobile_frame(a).x as u32);
            assert_eq!(atlas[2], 0);
            for i in 0..1024 {
                assert_eq!(
                    atlas[6 + i] & 127,
                    dw_mobile_tile(a, (i % 32) as i32, (i / 32) as i32)
                );
            }
            assert_eq!(dw_mobile_atlas_review(0, atlas.as_mut_ptr(), 1031), 0);
        }

        assert_eq!(
            dw_mobile_interact(a),
            MobileInteractionV1 {
                valid: 1,
                kind: 0,
                code: 0
            }
        );
        assert_eq!(dw_mobile_interact(0), MobileInteractionV1::default());
        assert_eq!(
            dw_mobile_tool_action(a),
            MobileToolActionV1 {
                valid: 1,
                kind: 0,
                code: 0
            }
        );
        assert_eq!(dw_mobile_tool_action(0), MobileToolActionV1::default());
        assert_eq!(dw_mobile_net_aiming(a), 0);
        assert_eq!(dw_mobile_net_press(a), 0);
        assert_eq!(dw_mobile_net_release(a, 1), u32::MAX);
        assert_eq!(dw_mobile_net_cancel(a), 0);
        assert_eq!(dw_mobile_net_aiming(0), u32::MAX);
        assert_eq!(dw_mobile_net_press(0), 0);
        assert_eq!(dw_mobile_net_release(0, 1), u32::MAX);
        assert_eq!(dw_mobile_net_cancel(0), u32::MAX);
        let mut friendship = [77; 6];
        // SAFETY: stack storage and count-only requests.
        unsafe {
            assert_eq!(dw_mobile_friendship_review(a, std::ptr::null_mut(), 0), 5);
            assert_eq!(
                dw_mobile_friendship_review(a, friendship.as_mut_ptr(), 4),
                5
            );
            assert_eq!(friendship, [77; 6]);
            assert_eq!(
                dw_mobile_friendship_review(a, friendship.as_mut_ptr(), 6),
                5
            );
            assert_eq!(friendship, [1, 0, 12, 0, 0, 77]);
            assert_eq!(
                dw_mobile_friendship_review(0, friendship.as_mut_ptr(), 6),
                0
            );
        }
        let mut ring_words = [99; 5];
        // SAFETY: aligned stack storage, null/short queries write nothing.
        unsafe {
            assert_eq!(dw_mobile_tool_ring_review(a, std::ptr::null_mut(), 0), 4);
            assert_eq!(dw_mobile_tool_ring_review(a, ring_words.as_mut_ptr(), 3), 4);
            assert_eq!(ring_words, [99; 5]);
            assert_eq!(dw_mobile_tool_ring_review(a, ring_words.as_mut_ptr(), 5), 4);
            assert_eq!(ring_words, [1, 0, 1, 0, 99]);
            assert_eq!(dw_mobile_tool_ring_review(0, ring_words.as_mut_ptr(), 5), 0);
        }
        assert_eq!(dw_mobile_choose_tool(a, 0, 0), 2);
        assert_eq!(dw_mobile_choose_tool(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_cycle_tool(a, 1), 0);
        assert_eq!(dw_mobile_hint(0), u32::MAX);
        assert_eq!(dw_mobile_pickup(0), u32::MAX);
        assert_eq!(dw_mobile_cycle_tool(0, 1), u32::MAX);
        assert_eq!(dw_mobile_frame(b), other);
        assert_eq!(dw_mobile_clock(a).date, 20000101);
        let early = dw_mobile_set_clock(a, 2027, 1, 1, 4, 59);
        assert_eq!(
            (early.valid, early.gameplay_day, early.advanced),
            (1, 20261231, 1)
        );
        let morning = dw_mobile_set_clock(a, 2027, 1, 1, 5, 0);
        assert_eq!(
            (morning.gameplay_day, morning.phase, morning.advanced),
            (20270101, 1, 1)
        );
        assert_eq!(dw_mobile_set_clock(a, 2027, 13, 1, 5, 0).valid, 0);
        assert_eq!(dw_mobile_clock(a).gameplay_day, 20270101);
        assert_eq!(dw_mobile_clock(b).date, 20000101);
        assert_eq!(dw_mobile_clock(0).valid, 0);
        assert_eq!(dw_mobile_set_clock(0, 2027, 1, 1, 5, 0).valid, 0);

        assert_ne!(dw_mobile_tile(a, 16, 16), u32::MAX);
        assert_eq!(dw_mobile_tile(a, -1, 0), u32::MAX);
        // SAFETY: exact valid buffer lengths, null only queries size.
        unsafe {
            let size = dw_mobile_snapshot(a, std::ptr::null_mut(), 0);
            assert!(size > 0);
            let mut bytes = vec![0x55; size + 1];
            assert_eq!(dw_mobile_snapshot(a, bytes.as_mut_ptr(), size - 1), size);
            assert_eq!(bytes, vec![0x55; size + 1]);
            assert_eq!(dw_mobile_snapshot(a, bytes.as_mut_ptr(), size), size);
            assert_eq!(bytes[size], 0x55);
            assert_eq!(dw_mobile_restore(b, bytes.as_ptr(), size), 1);
            assert_eq!(dw_mobile_frame(a), dw_mobile_frame(b));
            assert_eq!(dw_mobile_restore(b, std::ptr::null(), size), 0);
            assert_eq!(dw_mobile_restore(b, bytes.as_ptr(), 0), 0);
            assert_eq!(dw_mobile_restore(b, bytes.as_ptr(), 8193), 0);
            assert_eq!(dw_mobile_restore(b, [0xff].as_ptr(), 1), 0);
            assert_eq!(dw_mobile_restore(b, b"bad".as_ptr(), 3), 0);
            assert_eq!(dw_mobile_frame(a), dw_mobile_frame(b));
            assert_eq!(dw_mobile_snapshot(0, std::ptr::null_mut(), 0), 0);
            assert_eq!(dw_mobile_restore(0, bytes.as_ptr(), size), 0);
        }
        assert_eq!(dw_mobile_destroy(a), 1);
        assert_eq!(dw_mobile_destroy(a), 0);
        assert_eq!(dw_mobile_frame(a), MobileFrameV1::default());
        assert_eq!(dw_mobile_step(a, 0, 0, 1), 0);
        dw_mobile_set_clock(b, 9999, 12, 31, 23, 59);
        let mut last = [0u32; 6];
        // SAFETY: last is six writable words.
        unsafe {
            assert_eq!(dw_mobile_weather_outlook(b, last.as_mut_ptr(), 6), 6);
        }
        assert_eq!(last, [u32::MAX; 6]);
        assert_eq!(dw_mobile_destroy(b), 1);
        let handles = std::array::from_fn::<_, { super::super::MAX_SESSIONS }, _>(|i| {
            dw_mobile_create(i as u32)
        });
        assert!(handles.iter().all(|id| *id != 0));
        assert_eq!(dw_mobile_create(99), 0);
        for id in handles {
            assert_eq!(dw_mobile_destroy(id), 1);
        }
        let poisoned = Mutex::new(Sessions::default());
        assert!(
            std::panic::catch_unwind(|| {
                let _guard = poisoned.lock().unwrap();
                panic!("synthetic lock failure");
            })
            .is_err()
        );
        assert!(lock(&poisoned).is_none());
    }
    #[test]
    fn coherent_camera_matches_shared_scene_and_moves_without_geometry_rebuild() {
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        let mut w = driftwillow_world::World::new(42);
        let time = driftwillow_world::calendar::CivilTime::default_epoch();
        for (i, view) in [
            driftwillow_scene::View::Island,
            driftwillow_scene::View::Vista,
            driftwillow_scene::View::Overhead,
        ]
        .into_iter()
        .enumerate()
        {
            let expected = driftwillow_scene::camera::frame(
                &w,
                view,
                720,
                1280,
                driftwillow_scene::clock::Visual::at(&w, time),
            );
            let actual = dw_mobile_camera(id, i as u32, 720, 1280);
            assert_eq!(
                actual,
                MobileCameraV1 {
                    valid: 1,
                    sky: expected.sky,
                    terrain: uniform_floats(expected.terrain),
                    actor: uniform_floats(expected.actor)
                }
            );
        }
        let prior = dw_mobile_camera(id, 0, 720, 1280);
        assert_eq!(dw_mobile_step(id, 100, 0, 0), 1);
        w.step(100, 0, false);
        let moved = dw_mobile_camera(id, 0, 720, 1280);
        assert_ne!(prior.actor, moved.actor);
        let expected = driftwillow_scene::camera::frame(
            &w,
            driftwillow_scene::View::Island,
            720,
            1280,
            driftwillow_scene::clock::Visual::at(&w, time),
        );
        assert_eq!(moved.actor, uniform_floats(expected.actor));
        assert_eq!(dw_mobile_camera(id, 3, 720, 1280).valid, 0);
        assert_eq!(dw_mobile_destroy(id), 1);
        assert_eq!(dw_mobile_camera(id, 0, 720, 1280).valid, 0);
    }
    #[test]
    fn pinned_geometry_ffi_short_and_stale_copy_do_not_write() {
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        let mesh = dw_mobile_prepare_geometry(id);
        let n = mesh.terrain_bytes as usize;
        assert_eq!(mesh.stride, 24);
        assert_ne!(n, 0);
        assert_ne!(mesh.actor_bytes, 0);
        let mut buf = vec![7; n + 1];
        // SAFETY: aligned writable caller storage; null and short query only.
        unsafe {
            assert_eq!(
                dw_mobile_geometry_copy(id, mesh.token, 1, std::ptr::null_mut(), 0),
                n
            );
            assert_eq!(
                dw_mobile_geometry_copy(id, mesh.token, 1, buf.as_mut_ptr(), n - 1),
                n
            );
            assert!(buf.iter().all(|&b| b == 7));
            assert_eq!(
                dw_mobile_geometry_copy(id, mesh.token, 1, buf.as_mut_ptr(), n),
                n
            );
            assert_eq!(buf[n], 7);
            let other = dw_mobile_prepare_geometry(id);
            assert_ne!(other.token, mesh.token);
            assert_eq!(
                dw_mobile_geometry_copy(id, mesh.token, 1, buf.as_mut_ptr(), n),
                0
            );
            assert_eq!(
                dw_mobile_geometry_copy(id, other.token, 2, std::ptr::null_mut(), 0),
                other.actor_bytes as usize
            );
        }
        assert_eq!(dw_mobile_destroy(id), 1);
        assert_eq!(dw_mobile_prepare_geometry(id), MobileGeometryV1::default());
    }
    #[test]
    fn native_driver_reset_discards_fraction_and_rejects_invalid_input() {
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        let before = dw_mobile_frame(id);
        assert_eq!(dw_mobile_drive(id, 8_500_000, 100, 0, 0), 0);
        assert_eq!(dw_mobile_reset_driver(id), 1);
        assert_eq!(dw_mobile_drive(id, 8_500_000, 100, 0, 0), 0);
        assert_eq!(dw_mobile_frame(id), before);
        assert_eq!(dw_mobile_drive(id, 8_500_000, 100, 0, 0), 1);
        assert_eq!(dw_mobile_frame(id).tick, before.tick + 1);
        assert_eq!(dw_mobile_drive(id, 1_000_000_000, 0, 0, 1), 6);
        assert_eq!(dw_mobile_drive(id, 0, 0, 0, 2), u32::MAX);
        assert_eq!(dw_mobile_destroy(id), 1);
        assert_eq!(dw_mobile_drive(id, 1, 0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_reset_driver(id), 0);
    }
    #[test]
    fn ffi_geometry_refresh_returns_both_then_no_upload() {
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        let first = dw_mobile_refresh_geometry(id);
        assert_eq!(first.changed, 3);
        assert_ne!(first.geometry.token, 0);
        assert_eq!(dw_mobile_step(id, 100, 0, 0), 1);
        let next = dw_mobile_refresh_geometry(id);
        assert_eq!(next.geometry, first.geometry);
        assert_eq!(next.changed, 0);
        assert_eq!(dw_mobile_destroy(id), 1);
        assert_eq!(
            dw_mobile_refresh_geometry(id),
            MobileGeometryRefreshV1::default()
        );
    }
    #[test]
    fn ffi_controller_reports_valid_zero_results_and_requires_fresh_edges() {
        use crate::controls::*;
        let _serial = SERIAL.lock().unwrap();
        let id = dw_mobile_create(42);
        assert_eq!(dw_mobile_controls(id, EAST).action_valid, 0);
        dw_mobile_controls(id, 0);
        let edge = dw_mobile_controls(id, EAST | WEST | SOUTH | CAMERA);
        assert_eq!(
            (
                edge.valid,
                edge.action_valid,
                edge.action_tool,
                edge.action_kind,
                edge.action_code
            ),
            (1, 1, 0, 0, 0)
        );
        assert_eq!(
            (edge.pickup_valid, edge.pickup, edge.running, edge.camera),
            (1, 0, 1, 1)
        );
        assert_eq!(
            dw_mobile_controls(id, EAST | WEST | SOUTH | CAMERA).action_valid,
            0
        );
        dw_mobile_controls(id, 0);
        let modal = dw_mobile_controls(id, NORTH | EAST | SOUTH | CAMERA);
        assert_eq!(
            (
                modal.pockets,
                modal.action_valid,
                modal.running,
                modal.camera
            ),
            (1, 0, 0, 0)
        );
        assert_eq!(dw_mobile_controls_profile(id, 9), 0);
        assert_eq!(dw_mobile_controls_profile(id, 1), 1);
        assert_eq!(dw_mobile_axis(0.4), 40);
        assert_eq!(dw_mobile_destroy(id), 1);
        assert_eq!(dw_mobile_controls(id, 0), MobileControlsV1::default());
    }
    #[test]
    fn ffi_bulk_tile_copy_preserves_short_and_invalid_buffers() {
        let _serial = SERIAL.lock().unwrap();
        // This test's own local session is closed before returning.
        let id = dw_mobile_create(42);
        assert_ne!(id, 0);
        let count = super::super::TILE_COUNT;
        let mut values = vec![u32::MAX; count + 1];
        // SAFETY: values is correctly aligned with sufficient storage; null only queries size.
        unsafe {
            assert_eq!(dw_mobile_tiles(id, std::ptr::null_mut(), 0), count);
            assert_eq!(dw_mobile_tiles(id, values.as_mut_ptr(), count - 1), count);
            assert!(values.iter().all(|value| *value == u32::MAX));
            assert_eq!(dw_mobile_tiles(id, values.as_mut_ptr(), count), count);
            assert_eq!(values[count], u32::MAX);
            for (i, value) in values[..count].iter().enumerate() {
                assert_eq!(*value, dw_mobile_tile(id, (i % 32) as i32, (i / 32) as i32));
            }
            assert_eq!(dw_mobile_tiles(0, values.as_mut_ptr(), count), 0);
        }
        let mut slots = [u32::MAX; 31];
        // SAFETY: caller storage is valid; null and short capacity query only.
        unsafe {
            assert_eq!(dw_mobile_pockets(id, std::ptr::null_mut(), 0), 30);
            assert_eq!(dw_mobile_pockets(id, slots.as_mut_ptr(), 29), 30);
            assert_eq!(slots, [u32::MAX; 31]);
            assert_eq!(dw_mobile_pockets(id, slots.as_mut_ptr(), 30), 30);
            assert_eq!(slots[..30], [0; 30]);
            assert_eq!(slots[30], u32::MAX);
            assert_eq!(dw_mobile_pockets(0, slots.as_mut_ptr(), 30), 0);
        }
        let mut review = [99; 35];
        // SAFETY: aligned stack storage; null/short requests write nothing.
        unsafe {
            assert_eq!(dw_mobile_snack_review(id, std::ptr::null_mut(), 0), 34);
            assert_eq!(dw_mobile_snack_review(id, review.as_mut_ptr(), 33), 34);
            assert_eq!(review, [99; 35]);
            assert_eq!(dw_mobile_snack_review(id, review.as_mut_ptr(), 35), 34);
            assert_eq!(review[..4], [1, 0, 0, 0]);
            assert_eq!(review[34], 99);
            assert_eq!(dw_mobile_snack_review(0, review.as_mut_ptr(), 35), 0);
        }
        assert_eq!(dw_mobile_eat_reviewed(0, 0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_eat_reviewed(id, 0, 0, 0), 0);
        assert_eq!(dw_mobile_activate_pocket(id, 0, 0), 0);
        assert_eq!(dw_mobile_activate_pocket(0, 0, 0), u32::MAX);
        assert_eq!(dw_mobile_destroy(id), 1);
    }
}
