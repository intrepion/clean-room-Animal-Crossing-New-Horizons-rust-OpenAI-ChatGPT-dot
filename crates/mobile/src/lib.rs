//! Platform-neutral mobile session state. Native UI and FFI adapters remain separate.
//! No global single-world assumption: each bounded handle has its own authoritative island.
pub mod atlas;
pub mod controls;
pub mod driver;
pub mod ffi;
pub mod geometry;
pub mod interaction;
pub mod nature;
pub mod pocket;
pub mod resident;
pub mod storage;
pub mod style;
pub mod tool;
pub mod trade;
pub mod workbench;
use driftwillow_world::{SIZE, World, calendar::CivilTime};
pub const MAX_SESSIONS: usize = 8;
pub const TILE_COUNT: usize = (SIZE * SIZE) as usize;
pub type Handle = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub x: i32,
    pub z: i32,
    pub fx: i32,
    pub fz: i32,
    pub indoor: bool,
    pub width: i32,
    pub depth: i32,
    pub tick: u64,
    pub coins: u64,
    pub pockets: usize,
    pub capacity: usize,
    pub tool: u32,
    pub resting: bool,
}
impl Frame {
    fn of(w: &World) -> Self {
        let (x, z, fx, fz, indoor, width, depth, resting) = if let Some(room) = w.room() {
            let (width, depth) = w.room_size();
            (
                room.x,
                room.z,
                room.facing.0,
                room.facing.1,
                true,
                width,
                depth,
                room.resting,
            )
        } else {
            (
                w.x,
                w.z,
                w.facing.0,
                w.facing.1,
                false,
                SIZE,
                SIZE,
                w.bench_resting(),
            )
        };
        Self {
            x,
            z,
            fx,
            fz,
            indoor,
            width,
            depth,
            tick: w.tick,
            coins: w.balance(),
            pockets: w.pockets.used(),
            capacity: w.pockets.capacity(),
            tool: w.active_tool(),
            resting,
        }
    }
}
/// Bounded inspection of a proposed portable save, independent of all live sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupReview {
    pub frame: Frame,
    pub gameplay_day: u32,
    pub canonical_bytes: usize,
}
pub fn inspect_backup(snapshot: &str) -> Option<BackupReview> {
    if snapshot.is_empty() || snapshot.len() > 8192 {
        return None;
    }
    let w = World::load_hex(snapshot).ok()?;
    Some(BackupReview {
        frame: Frame::of(&w),
        gameplay_day: w.daily_key(),
        canonical_bytes: w.save_hex().len(),
    })
}
/// Explicit local civil observation; daily_key is the authoritative, forward-only game day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockFrame {
    pub date: u32,
    pub minute: u32,
    pub gameplay_day: u32,
    pub phase: u32,
    pub season: u32,
    pub weather: u32,
    pub advanced: bool,
    pub watered: u32,
}
impl ClockFrame {
    fn of(w: &World, time: CivilTime, advanced: bool, watered: u32) -> Self {
        Self {
            date: time.date_key(),
            minute: time.minute_of_day(),
            gameplay_day: w.daily_key(),
            phase: time.phase() as u32,
            season: time.season() as u32,
            weather: w.weather(time) as u32,
            advanced,
            watered,
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ControlFeedback {
    pub running: bool,
    pub pockets: bool,
    pub camera: bool,
    pub pause: bool,
    pub pickup: Option<u32>,
    pub action: Option<(bool, u32, u32)>,
    pub catch: Option<u32>,
    pub tool: Option<u32>,
}
struct Slot {
    id: Handle,
    world: Box<World>,
    time: CivilTime,
    held_net: Option<u64>,
    next_net: u64,
    geometry: Option<geometry::Geometry>,
    next_geometry: u64,
    static_dirty: bool,
    driver: driver::Driver,
    buttons: controls::Gate,
    controller_net: Option<u64>,
}
pub struct Sessions {
    slots: [Option<Slot>; MAX_SESSIONS],
    next: Handle,
}
impl Default for Sessions {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            next: 1,
        }
    }
}
impl Sessions {
    pub fn create(&mut self, seed: u32) -> Option<Handle> {
        let vacant = self.slots.iter_mut().find(|slot| slot.is_none())?;
        let id = self.next;
        self.next = id.checked_add(1)?;
        *vacant = Some(Slot {
            id,
            world: Box::new(World::new(seed)),
            time: CivilTime::default_epoch(),
            held_net: None,
            next_net: 1,
            geometry: None,
            next_geometry: 1,
            static_dirty: true,
            driver: driver::Driver::default(),
            buttons: {
                let mut gate = controls::Gate::default();
                gate.reset();
                gate
            },
            controller_net: None,
        });
        Some(id)
    }
    fn index(&self, id: Handle) -> Option<usize> {
        self.slots
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.id == id))
    }
    pub fn close(&mut self, id: Handle) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        self.slots[i] = None;
        true
    }
    fn world(&self, id: Handle) -> Option<&World> {
        self.slots
            .get(self.index(id)?)?
            .as_ref()
            .map(|slot| slot.world.as_ref())
    }
    fn world_mut(&mut self, id: Handle) -> Option<&mut World> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        slot.static_dirty = true;
        Some(slot.world.as_mut())
    }
    pub fn clock(&self, id: Handle) -> Option<ClockFrame> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(ClockFrame::of(&slot.world, slot.time, false, 0))
    }
    pub fn island_review(&self, id: Handle) -> Option<[u32; 8]> {
        self.world(id).map(|w| w.island_review().words())
    }
    pub fn appearance_review(&self, id: Handle) -> Option<[u32; 2]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some([
            u32::from(slot.world.appearance_code()),
            u32::from(slot.world.appearance_available()),
        ])
    }
    pub fn change_appearance(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.change_appearance(expected, desired))
    }
    pub fn catch_day_review(&self, id: Handle) -> Option<[u32; 6]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        let r = slot.world.catch_day_review(slot.time);
        Some([
            r.day,
            u32::from(r.on_pier),
            r.catches,
            u32::from(r.claimed),
            r.pennants,
            r.completed,
        ])
    }
    pub fn claim_catch_day(&mut self, id: Handle, day: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.claim_catch_day(slot.time, day))
    }
    pub fn trail_review(&self, id: Handle) -> Option<[u32; 5]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        let r = slot.world.trail_review(slot.time);
        Some([r.open_day, r.station, r.visits, r.badges, r.completed])
    }
    pub fn stamp_trail(&mut self, id: Handle, day: u32, station: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.stamp_trail(slot.time, day, station))
    }
    pub fn conversation_code(&self, id: Handle) -> Option<u32> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(slot.world.conversation_code(slot.time))
    }
    /// Two five-word event windows from one session observation; MAX means no later date.
    pub fn island_events(&self, id: Handle) -> Option<[u32; 10]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        let mut words = [u32::MAX; 10];
        for (i, event) in slot
            .world
            .island_event_calendar(slot.time)
            .into_iter()
            .enumerate()
        {
            if let Some(e) = event {
                words[i * 5..i * 5 + 5].copy_from_slice(&[
                    e.date,
                    e.opens,
                    e.closes,
                    u32::from(e.open_now),
                    u32::from(e.unlocked),
                ]);
            }
        }
        Some(words)
    }
    pub fn weather_outlook(
        &self,
        id: Handle,
    ) -> Option<[Option<driftwillow_world::weather::ForecastSlot>; 2]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(slot.world.weather_outlook(slot.time))
    }
    pub fn wildlife_mask(&self, id: Handle) -> Option<u32> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(slot.world.wildlife_window_mask(slot.time))
    }
    pub fn sync_clock(&mut self, id: Handle, time: CivilTime) -> Option<ClockFrame> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let season_changed = slot.time.season() != time.season();
        slot.time = time;
        let advanced = slot.world.refresh_day(time);
        let watered = slot.world.rain_water(time);
        slot.static_dirty |= season_changed | advanced | (watered > 0);
        Some(ClockFrame::of(&slot.world, time, advanced, watered))
    }
    pub fn frame(&self, id: Handle) -> Option<Frame> {
        self.world(id).map(Frame::of)
    }
    pub fn tile(&self, id: Handle, x: i32, z: i32) -> Option<u32> {
        let w = self.world(id)?;
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) {
            return None;
        }
        let cell = w.cell(x, z);
        Some(cell.ground as u32 | ((cell.feature as u32) << 3))
    }
    /// A north-up outdoor island map from one world observation, even indoors.
    pub fn tiles(&self, id: Handle) -> Option<[u32; TILE_COUNT]> {
        let w = self.world(id)?;
        Some(std::array::from_fn(|i| {
            let x = (i % SIZE as usize) as i32;
            let z = (i / SIZE as usize) as i32;
            let cell = w.cell(x, z);
            cell.ground as u32 | ((cell.feature as u32) << 3)
        }))
    }
    pub fn step(&mut self, id: Handle, dx: i32, dz: i32, run: bool) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        let slot = self.slots[i].as_mut().expect("validated index");
        let prior = slot.world.insect_fled_count();
        slot.world.step(dx, dz, run);
        slot.static_dirty |= slot.world.insect_fled_count() != prior;
        true
    }
    pub fn drive(
        &mut self,
        id: Handle,
        elapsed_ns: u64,
        dx: i32,
        dz: i32,
        run: bool,
    ) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let prior = slot.world.insect_fled_count();
        let ticks = slot
            .driver
            .advance(&mut slot.world, elapsed_ns, dx, dz, run);
        slot.static_dirty |= slot.world.insect_fled_count() != prior;
        Some(ticks)
    }
    pub fn reset_driver(&mut self, id: Handle) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        let slot = self.slots[i].as_mut().expect("validated session");
        slot.driver.reset();
        slot.buttons.reset();
        slot.controller_net = None;
        // A pause must also cancel a held net so an old release cannot catch.
        slot.held_net = None;
        slot.world.cancel_net_aim();
        true
    }
    pub fn hint(&self, id: Handle) -> Option<u32> {
        self.world(id).map(World::context_hint)
    }
    pub fn pickup(&mut self, id: Handle) -> Option<u32> {
        self.world_mut(id).map(|w| w.pickup().code())
    }
    /// One reviewed tool palette snapshot. Version, mode, ownership mask, indoors.
    pub fn tool_ring_review(&self, id: Handle) -> Option<[u32; 4]> {
        self.world(id).map(|w| {
            [
                1,
                w.tool_choice_state(),
                w.tool_choice_mask(),
                u32::from(w.room().is_some()),
            ]
        })
    }
    pub fn choose_tool(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let code = slot.world.choose_tool(expected, desired);
        if code == 1 {
            slot.held_net = None;
            slot.controller_net = None;
        }
        Some(code)
    }
    pub fn cycle_tool(&mut self, id: Handle, direction: i32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let tool = slot.world.cycle_tool(direction);
        if !slot.world.net_aiming() {
            slot.held_net = None;
        }
        Some(tool)
    }
    pub fn net_aiming(&self, id: Handle) -> Option<bool> {
        self.world(id).map(World::net_aiming)
    }
    /// Each successful press returns a unique gesture token; stale releases cannot
    /// swing a replacement hold, even after a tool switch or restored save.
    pub fn net_press(&mut self, id: Handle) -> Option<u64> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        if slot.held_net.is_some() {
            return None;
        }
        let token = slot.next_net;
        let next = token.checked_add(1)?;
        if !slot.world.begin_net_aim() {
            return None;
        }
        slot.next_net = next;
        slot.held_net = Some(token);
        Some(token)
    }
    pub fn net_release(&mut self, id: Handle, token: u64) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        if slot.held_net != Some(token) {
            return None;
        }
        slot.held_net = None;
        slot.static_dirty = true;
        Some(slot.world.release_net_aim())
    }
    pub fn net_cancel(&mut self, id: Handle) -> Option<bool> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let held = slot.held_net.take().is_some();
        slot.world.cancel_net_aim();
        Some(held)
    }
    pub fn tool_action(&mut self, id: Handle) -> Option<tool::ToolFeedback> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = tool::perform(&mut slot.world, slot.time);
        slot.static_dirty |= matches!(
            result.kind,
            tool::ToolActionKind::Watering
                | tool::ToolActionKind::Digging
                | tool::ToolActionKind::Timber
                | tool::ToolActionKind::Path
        );
        Some(result)
    }
    pub fn interact(&mut self, id: Handle) -> Option<interaction::Interaction> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = interaction::perform(&mut slot.world);
        // Resting or standing changes the actor pose, not the cottage geometry.
        slot.static_dirty |= result.kind != interaction::InteractionKind::Furniture;
        Some(result)
    }
    pub fn pockets(&self, id: Handle) -> Option<[u32; pocket::POCKET_COUNT]> {
        self.world(id).map(pocket::snapshot)
    }
    pub fn snack_review(&self, id: Handle) -> Option<[u32; 34]> {
        self.world(id).map(pocket::snack_review)
    }
    pub fn eat_reviewed(
        &mut self,
        id: Handle,
        index: usize,
        expected: u32,
        charges: u32,
    ) -> Option<u32> {
        self.world_mut(id)
            .map(|w| pocket::eat_reviewed(w, index, expected, charges))
    }
    pub fn activate_pocket(&mut self, id: Handle, index: usize, expected: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let place = slot.world.pockets.slot(index).is_some_and(|(item, _)| {
            matches!(
                item,
                driftwillow_world::pockets::Item::Bench
                    | driftwillow_world::pockets::Item::Lantern
                    | driftwillow_world::pockets::Item::Sunpear
                    | driftwillow_world::pockets::Item::DawnBell
                    | driftwillow_world::pockets::Item::PottedSapling
            )
        });
        let code = pocket::activate(&mut slot.world, index, expected);
        slot.static_dirty |= place && code == 1;
        if !slot.world.net_aiming() {
            slot.held_net = None;
        }
        Some(code)
    }
    pub fn recipe_preview(&self, id: Handle, recipe: u32) -> Option<u32> {
        self.world(id).map(|w| workbench::preview(w, recipe))
    }
    pub fn craft_recipe(&mut self, id: Handle, recipe: u32) -> Option<u32> {
        self.world_mut(id).map(|w| workbench::craft(w, recipe))
    }
    pub fn nature_review(&self, id: Handle) -> Option<nature::NatureReview> {
        self.world(id).map(nature::NatureReview::of)
    }
    pub fn atlas_review(&self, id: Handle) -> Option<atlas::AtlasReview> {
        self.world(id).map(atlas::AtlasReview::of)
    }
    /// Nine bounded words: version, available, size, pose, two 64-bit legal masks.
    pub fn seat_review(&self, id: Handle) -> Option<[u32; 9]> {
        self.world(id).map(|w| {
            let (width, depth) = w.room_size();
            let current = w.window_seat();
            let mut masks = [0u64; 2];
            for (orientation, mask) in masks.iter_mut().enumerate() {
                for i in 0..64 {
                    if w.window_seat_preview(current, 2 + i + 64 * orientation as u32) == 1 {
                        *mask |= 1u64 << i;
                    }
                }
            }
            [
                1,
                u32::from(w.room().is_some_and(|r| !r.resting)),
                width as u32,
                depth as u32,
                current,
                masks[0] as u32,
                (masks[0] >> 32) as u32,
                masks[1] as u32,
                (masks[1] >> 32) as u32,
            ]
        })
    }
    pub fn preview_seat(&self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        self.world(id)
            .map(|w| w.window_seat_preview(expected, desired))
    }
    pub fn change_seat(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.change_window_seat(expected, desired);
        slot.static_dirty |= result == 1 && expected != desired;
        Some(result)
    }
    pub fn table_review(&self, id: Handle) -> Option<[u32; 7]> {
        self.world(id).map(|w| {
            let (width, depth) = w.room_size();
            let current = w.side_table();
            let mut valid = 0u64;
            for i in 0..64 {
                if w.side_table_preview(current, 2 + i) == 1 {
                    valid |= 1u64 << i;
                }
            }
            [
                1,
                u32::from(w.room().is_some()),
                width as u32,
                depth as u32,
                current,
                valid as u32,
                (valid >> 32) as u32,
            ]
        })
    }
    pub fn preview_table(&self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        self.world(id)
            .map(|w| w.side_table_preview(expected, desired))
    }
    pub fn change_table(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.change_side_table(expected, desired);
        slot.static_dirty |= result == 1 && expected != desired;
        Some(result)
    }
    pub fn rug_pose_review(&self, id: Handle) -> Option<[u32; 7]> {
        self.world(id).map(|w| {
            let (width, depth) = w.room_size();
            [
                1,
                u32::from(w.woven_rug()),
                u32::from(w.room().is_some()),
                width as u32,
                depth as u32,
                w.rug_pose(),
                w.rug_placement().and_then(|p| p.packed()).unwrap_or(0),
            ]
        })
    }
    pub fn adjust_rug_pose(
        &self,
        id: Handle,
        candidate: u32,
        dx: i32,
        dz: i32,
        rotate: bool,
    ) -> Option<u32> {
        self.world(id)?.adjust_rug_pose(candidate, dx, dz, rotate)
    }
    pub fn preview_rug_pose(&self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        self.world(id)
            .map(|w| w.rug_pose_preview(expected, desired))
    }
    pub fn change_rug_pose(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let status = slot.world.change_rug_pose(expected, desired);
        slot.static_dirty |= status == 1 && expected != desired;
        Some(status)
    }
    pub fn rug_style(&self, id: Handle) -> Option<u32> {
        self.world(id).map(|w| u32::from(w.woven_rug()))
    }
    pub fn change_rug(&mut self, id: Handle, expected: u32, design: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.change_woven_rug(expected, design);
        slot.static_dirty |= result == 1 && expected != design;
        Some(result)
    }
    pub fn style_review(&self, id: Handle) -> Option<style::StyleReview> {
        self.world(id).map(style::StyleReview::of)
    }
    pub fn change_style(&mut self, id: Handle, kind: u32, expected: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = style::change(&mut slot.world, kind, expected);
        if result == 1 && kind != 2 {
            slot.static_dirty = true;
        }
        Some(result)
    }
    pub fn storage_review_v4(&self, id: Handle) -> Option<[u32; 51]> {
        self.world(id).map(storage::maximum_review)
    }
    pub fn storage_review(&self, id: Handle) -> Option<storage::StorageReview> {
        self.world(id).map(storage::StorageReview::of)
    }
    pub fn storage_preview(&self, id: Handle, kind: u32, count: u32, deposit: bool) -> Option<u32> {
        self.world(id)
            .map(|w| storage::preview(w, kind, count, deposit))
    }
    pub fn storage_transfer_reviewed(
        &mut self,
        id: Handle,
        kind: u32,
        count: u32,
        deposit: bool,
        expected: u64,
    ) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(storage::transfer_reviewed(
            &mut slot.world,
            kind,
            count,
            deposit,
            expected,
        ))
    }
    pub fn resident_review(&self, id: Handle) -> Option<resident::ResidentReview> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(resident::ResidentReview::of(&slot.world, slot.time))
    }
    pub fn gift_reviewed(&mut self, id: Handle, who: u32, day: u32, item: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(resident::gift_reviewed(&mut slot.world, who, day, item))
    }
    pub fn errand_reviewed(&mut self, id: Handle, day: u32, status: u32, kind: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(resident::errand_reviewed(
            &mut slot.world,
            day,
            status,
            kind,
        ))
    }
    pub fn sale_quote(&self, id: Handle, kind: u32) -> Option<u32> {
        self.world(id).map(|w| trade::sale_quote(w, kind))
    }
    pub fn sell_reviewed(&mut self, id: Handle, kind: u32, expected: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(trade::sell_reviewed(&mut slot.world, kind, expected))
    }
    pub fn donation_preview(&self, id: Handle, item: u32) -> Option<u32> {
        self.world(id).map(|w| trade::donation_preview(w, item))
    }
    pub fn donate(&mut self, id: Handle, item: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = trade::donate(&mut slot.world, item);
        slot.static_dirty |= result == 1;
        Some(result)
    }
    /// Bits 0–9 earned, bits 16–25 claimed. A claim is an explicit one-time action.
    pub fn milestone_state(&self, id: Handle) -> Option<u32> {
        self.world(id)
            .map(|w| w.milestone_mask() | (w.milestone_claims() << 16))
    }
    /// Upper16 goal, lower16 earned progress capped at goal; zero for unknown milestone.
    pub fn milestone_progress(&self, id: Handle, item: u32) -> Option<u32> {
        self.world(id).map(|w| {
            let target = driftwillow_world::achievements::milestone_target(item);
            (target << 16) | w.milestone_progress(item).min(target)
        })
    }
    pub fn claim_milestone(&mut self, id: Handle, item: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.claim_milestone(item))
    }
    pub fn island_stamps(&self, id: Handle) -> Option<u32> {
        self.world(id).map(World::island_stamps)
    }
    /// A menu preview is read-only; purchase rechecks the counter and balance.
    /// Nine words: version, available, slot, side, price, held, limit, coins, spoiled.
    /// Five bounded words: version, available, discovered mask, target x/z.
    /// Three words: version, available, current finish.
    /// Eight bounded words: version, active island day, task kind, shells,
    /// greeted, bonus progress, claimed, lifetime rewards.
    pub fn care_review(&self, id: Handle) -> Option<[u32; 8]> {
        self.world(id).map(|w| {
            w.care_board()
                .map_or([1, w.daily_key(), 0, 0, 0, 0, 0, w.care_rewards()], |b| {
                    [
                        1,
                        b.day,
                        b.kind,
                        b.shells,
                        u32::from(b.greeted),
                        b.activity,
                        u32::from(b.claimed),
                        b.claims,
                    ]
                })
        })
    }
    /// Version, earned portrait mask, target, independent saved friendship values.
    pub fn friendship_review(&self, id: Handle) -> Option<[u32; 5]> {
        self.world(id).map(|w| {
            [
                1,
                w.friendship_mementos(),
                u32::from(driftwillow_world::resident::MEMENTO_THRESHOLD),
                u32::from(w.alder_friendship()),
                u32::from(w.mira_friendship()),
            ]
        })
    }
    /// Twenty words: version, exhibit mask, six lifetime found, six pocket, six chest counts.
    /// Order is silverfin, moonstripe, fossil, cedarwing, amber lantern moth, copperwake.
    /// Read only, with no heap allocation or geometry refresh.
    pub fn collection_review(&self, id: Handle) -> Option<[u32; 20]> {
        self.world(id).map(|w| {
            let found = [
                w.fish_caught(),
                w.moonstripe_caught(),
                w.fossils_gathered(),
                w.insects_caught(),
                w.moths_caught(),
                w.copperwake_caught(),
            ];
            let ids = [4, 5, 10, 12, 13, 20];
            let p = &w.pockets;
            let held = [
                p.fish(),
                p.moonstripe(),
                p.fossils(),
                p.insects(),
                p.moths(),
                p.copperwake(),
            ];
            let mut words = [0; 20];
            words[0] = 1;
            words[1] = w.collection_mask();
            words[2..8].copy_from_slice(&found);
            for (i, kind) in ids.into_iter().enumerate() {
                words[8 + i] = u32::from(held[i]);
                words[14 + i] = u32::from(w.stored_material(kind));
            }
            words
        })
    }
    /// Version, available at mailbox, unread, count, then seven day/packed kind pairs.
    pub fn mail_review(&self, id: Handle) -> Option<[u32; 18]> {
        self.world(id).map(|w| {
            let mut words = [0; 18];
            words[0] = 1;
            words[1] = u32::from(w.at_mailbox());
            words[2] = w.unread_mail();
            for i in 0..driftwillow_world::mail::CAPACITY {
                if let Some(card) = w.postcard(i) {
                    words[3] += 1;
                    words[4 + i * 2] = card.day;
                    words[5 + i * 2] = u32::from(card.kind) | (u32::from(card.read) << 7);
                }
            }
            words
        })
    }
    pub fn read_mail(&mut self, id: Handle, day: u32, kind: u32) -> Option<u32> {
        let index = self.index(id)?;
        let slot = self.slots.get_mut(index)?.as_mut()?;
        Some(slot.world.read_postcard(day, kind))
    }
    pub fn claim_care_reward(&mut self, id: Handle, day: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.claim_care_reward(day))
    }
    /// Seven words: version, reviewed target, current direction, stock,
    /// lift/east-west/north-south preview codes. Compute the solid placement
    /// reachability check once, not on every rendered frame.
    pub fn fence_review(&self, id: Handle) -> Option<[u32; 7]> {
        self.world(id).map(|w| {
            let target = w.fence_target();
            let stock = w.fence_stock();
            if target == 0 {
                return [1, 0, 0, stock, 0, 0, 0];
            }
            let tile = (target - 1) as i32;
            let current = w.fence_style_at(tile % 32, tile / 32);
            let lift = w.fence_preview(target, current, 0);
            let east = w.fence_preview(target, current, 1);
            let north = if current == 0 {
                east
            } else {
                w.fence_preview(target, current, 2)
            };
            [1, target, current, stock, lift, east, north]
        })
    }
    pub fn change_fence(
        &mut self,
        id: Handle,
        target: u32,
        expected: u32,
        desired: u32,
    ) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.change_fence(target, expected, desired);
        slot.static_dirty |= matches!(result, 1 | 2);
        Some(result)
    }
    pub fn roof_review(&self, id: Handle) -> Option<[u32; 3]> {
        self.world(id).map(|w| {
            [
                1,
                u32::from(w.cottage_expanded() && w.context_hint() == 6),
                w.roof_finish(),
            ]
        })
    }
    pub fn change_roof_finish(&mut self, id: Handle, expected: u32, desired: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.change_roof_finish(expected, desired);
        slot.static_dirty |= result == 1;
        Some(result)
    }
    pub fn cultivar_review(&self, id: Handle) -> Option<[u32; 5]> {
        self.world(id).map(|w| {
            let mask = w.cultivar_mask();
            w.cultivar_target()
                .map_or([1, 0, mask, 0, 0], |(x, z)| [1, 1, mask, x, z])
        })
    }
    pub fn plant_cultivar(&mut self, id: Handle, x: u32, z: u32, design: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.plant_cultivar_reviewed(x, z, design);
        slot.static_dirty |= result == 1;
        Some(result)
    }
    pub fn market_review(&self, id: Handle) -> Option<[u64; 9]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        let w = &slot.world;
        let mut fields = [
            1,
            0,
            0,
            0,
            0,
            u64::from(w.market_held()),
            0,
            w.balance(),
            u64::from(w.market_spoiled()),
        ];
        if let Some(r) = w.market_review(slot.time) {
            fields[1] = 1;
            fields[2] = u64::from(r.quote.slot);
            fields[3] = r.quote.side as u64;
            fields[4] = u64::from(r.quote.price);
            fields[6] = u64::from(r.limit);
        }
        Some(fields)
    }
    pub fn market_trade(
        &mut self,
        id: Handle,
        window: u32,
        price: u32,
        held: u32,
        balance: u64,
        count: u32,
    ) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(
            slot.world
                .trade_market(slot.time, window, price, held, balance, count),
        )
    }
    pub fn improvement_preview(&self, id: Handle, item: u32) -> Option<u32> {
        self.world(id)
            .map(|w| driftwillow_world::improvements::preview(w, item))
    }
    pub fn purchase_improvement(&mut self, id: Handle, item: u32) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = driftwillow_world::improvements::purchase(&mut slot.world, item);
        slot.static_dirty |= result == 1 && !matches!(item, 7..=9);
        Some(result)
    }
    /// Packed state: bit 0 permit, bit 1 active, bits 8–15 material, bits 16–23 target outcome.
    pub fn landscape_state(&self, id: Handle) -> Option<u32> {
        self.world(id).map(|w| {
            u32::from(w.path_permit())
                | (u32::from(w.path_mode()) << 1)
                | (u32::from(w.path_material()) << 8)
                | (w.path_preview() << 16)
        })
    }
    pub fn toggle_landscape(&mut self, id: Handle) -> Option<u32> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let result = slot.world.toggle_path_mode();
        if result != 0 {
            slot.held_net = None;
            slot.controller_net = None;
        }
        Some(result)
    }
    pub fn select_landscape_material(&mut self, id: Handle, style: u32) -> Option<bool> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        Some(slot.world.select_path_material(style))
    }
    /// One coherent camera observation, without rebuilding or uploading geometry.
    pub fn camera(
        &self,
        id: Handle,
        view: u32,
        width: u32,
        height: u32,
    ) -> Option<driftwillow_scene::camera::CameraFrame> {
        use driftwillow_scene::{View, clock::Visual};
        let view = match view {
            0 => View::Island,
            1 => View::Vista,
            2 => View::Overhead,
            _ => return None,
        };
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        Some(driftwillow_scene::camera::frame(
            &slot.world,
            view,
            width,
            height,
            Visual::at(&slot.world, slot.time),
        ))
    }
    /// Prepare one pinned CPU mesh snapshot. Future preparations invalidate old tokens;
    /// ordinary motion does not allocate or refresh meshes.
    pub fn prepare_geometry(&mut self, id: Handle) -> Option<geometry::GeometryInfo> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let token = slot.next_geometry;
        let next = token.checked_add(1)?;
        let prepared = geometry::Geometry::prepare(&slot.world, slot.time, token)?;
        let info = prepared.info();
        slot.next_geometry = next;
        slot.geometry = Some(prepared);
        slot.static_dirty = false;
        Some(info)
    }
    /// Refresh only dirty scene buffers; unchanged motion retains the exact token and allocations.
    /// Flags: bit0 terrain/cottage, bit1 actor. A fresh session or restore returns both flags.
    pub fn refresh_geometry(&mut self, id: Handle) -> Option<(geometry::GeometryInfo, u32)> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let Some(current) = slot.geometry.as_ref() else {
            return self.prepare_geometry(id).map(|info| (info, 3));
        };
        if !slot.static_dirty && !current.actor_changed(&slot.world) {
            return Some((current.info(), 0));
        }
        let token = slot.next_geometry;
        let next = token.checked_add(1)?;
        let current = slot.geometry.as_mut()?;
        let flags = current.refresh(&slot.world, slot.time, slot.static_dirty, token)?;
        let info = current.info();
        slot.next_geometry = next;
        slot.static_dirty = false;
        Some((info, flags))
    }
    pub fn geometry_bytes(&self, id: Handle, token: u64, kind: u32) -> Option<&[u8]> {
        let slot = self.slots.get(self.index(id)?)?.as_ref()?;
        let mesh = slot.geometry.as_ref()?;
        if mesh.token != token {
            return None;
        }
        mesh.bytes(kind)
    }
    /// Observe one physical standard control snapshot on the serial render owner.
    /// Modal/pause edges take precedence; no gameplay action can leak through.
    pub fn controls(&mut self, id: Handle, mask: u32) -> Option<ControlFeedback> {
        let i = self.index(id)?;
        let slot = self.slots.get_mut(i)?.as_mut()?;
        let edges = slot.buttons.observe(mask);
        let mut result = ControlFeedback {
            running: edges.running,
            pockets: edges.pockets,
            camera: edges.camera,
            pause: edges.pause,
            ..Default::default()
        };
        if edges.pause || edges.pockets {
            result.running = false;
            result.camera = false;
            self.reset_driver(id);
            return Some(result);
        }
        if edges.tool != 0 {
            result.tool = self.cycle_tool(id, edges.tool);
        }
        if edges.action_pressed {
            let frame = self.frame(id)?;
            if frame.tool == 4 {
                let token = self.net_press(id);
                self.slots[i].as_mut()?.controller_net = token;
            } else if frame.tool != 0 || self.world(id)?.path_mode() {
                result.action = self.tool_action(id).map(|f| (true, f.kind as u32, f.code));
            } else {
                result.action = self.interact(id).map(|f| (false, f.kind as u32, f.code));
            }
        }
        if edges.action_released {
            let token = self.slots[i].as_mut()?.controller_net.take();
            if let Some(token) = token {
                result.catch = self.net_release(id, token);
            }
        }
        if edges.pickup {
            result.pickup = self.pickup(id);
        }
        Some(result)
    }
    pub fn controls_profile(&mut self, id: Handle, profile: u32) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        let profile = match profile {
            0 => controls::Profile::Switch,
            1 => controls::Profile::Xbox,
            _ => return false,
        };
        let slot = self.slots[i].as_mut().expect("validated index");
        slot.buttons.profile(profile);
        self.reset_driver(id)
    }
    pub fn snapshot(&self, id: Handle) -> Option<String> {
        self.world(id).map(World::save_hex)
    }
    /// Restore only the exact proposed save and exact current baseline reviewed by the player.
    /// 1 restored, 2 invalid input, 3 current island changed, 0 unknown handle.
    pub fn restore_reviewed(&mut self, id: Handle, proposed: &str, expected: &str) -> u32 {
        let Some(i) = self.index(id) else {
            return 0;
        };
        if proposed.is_empty()
            || proposed.len() > 8192
            || expected.is_empty()
            || expected.len() > 8192
        {
            return 2;
        }
        let Ok(loaded) = World::load_hex(proposed) else {
            return 2;
        };
        let slot = self.slots[i].as_mut().expect("validated session index");
        if slot.world.save_hex() != expected {
            return 3;
        }
        Self::apply_restore(slot, loaded);
        1
    }
    pub fn restore(&mut self, id: Handle, snapshot: &str) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        let Ok(loaded) = World::load_hex(snapshot) else {
            return false;
        };
        let slot = self.slots[i].as_mut().expect("validated session index");
        Self::apply_restore(slot, loaded);
        true
    }
    fn apply_restore(slot: &mut Slot, loaded: World) {
        *slot.world = loaded;
        slot.held_net = None;
        slot.geometry = None;
        slot.static_dirty = true;
        slot.driver.reset();
        slot.buttons.reset();
        slot.controller_net = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_backup_review_is_read_only_and_rejects_changed_live_baseline() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let other = s.create(7).unwrap();
        let before = s.snapshot(id).unwrap();
        let untouched = s.snapshot(other);
        let proposed = include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim();
        assert_eq!(inspect_backup(""), None);
        assert_eq!(inspect_backup("broken"), None);
        assert_eq!(inspect_backup(&"0".repeat(8193)), None);
        let review = inspect_backup(proposed).unwrap();
        assert_eq!(review.frame.coins, 40);
        assert_eq!(review.canonical_bytes, 5974);
        assert_eq!(s.snapshot(id).as_deref(), Some(before.as_str()));
        assert_eq!(s.restore_reviewed(0, proposed, &before), 0);
        assert_eq!(s.restore_reviewed(id, "", &before), 2);
        assert_eq!(s.restore_reviewed(id, &"0".repeat(8193), &before), 2);
        assert_eq!(s.restore_reviewed(id, proposed, ""), 2);
        assert_eq!(s.restore_reviewed(id, proposed, &"0".repeat(8193)), 2);
        assert_eq!(s.restore_reviewed(id, "broken", &before), 2);
        assert!(s.step(id, 100, 0, false));
        let newer = s.snapshot(id).unwrap();
        assert_ne!(newer, before);
        assert_eq!(s.restore_reviewed(id, proposed, &before), 3);
        assert_eq!(s.snapshot(id).as_deref(), Some(newer.as_str()));
        let mesh = s.prepare_geometry(id).unwrap();
        assert_eq!(s.restore_reviewed(id, proposed, &newer), 1);
        assert_eq!(s.frame(id), Some(review.frame));
        assert_eq!(s.geometry_bytes(id, mesh.token, 1), None);
        assert_eq!(s.snapshot(other), untouched);
        let current = s.snapshot(id).unwrap();
        assert_eq!(current.len(), review.canonical_bytes);
        assert_eq!(s.restore_reviewed(id, &before, &newer), 3);
        assert_eq!(s.restore_reviewed(id, &before, &current), 1);
        assert_eq!(s.snapshot(id).as_deref(), Some(before.as_str()));
    }
    #[test]
    fn native_nature_guide_read_does_not_change_live_session() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.nature_review(0), None);
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw27-moth-donation.hex").trim()
        ));
        let baseline = s.snapshot(id);
        let guide = s.nature_review(id).unwrap();
        assert!(guide.entries[4].donated);
        assert_eq!(s.nature_review(id), Some(guide));
        assert_eq!(s.snapshot(id), baseline);
    }
    #[test]
    fn native_atlas_keeps_legacy_tiles_and_outdoor_anchor_byte_exact() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.atlas_review(0), None);
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw36-cottage.hex").trim()
        ));
        let before = s.snapshot(id);
        let a = s.atlas_review(id).unwrap();
        assert!(a.indoors);
        let legacy = s.tiles(id).unwrap();
        for (word, old) in a.tiles.into_iter().zip(legacy) {
            assert_eq!(word & 127, old);
        }
        assert_eq!(s.snapshot(id), before);
    }
    #[test]
    fn seat_review_two_masks_checked_purchase_and_selective_native_buffers() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.seat_review(0), None);
        assert_eq!(s.preview_seat(0, 0, 1), None);
        assert_eq!(s.change_seat(0, 0, 1), None);
        assert_eq!(s.seat_review(id), Some([1, 0, 6, 5, 0, 0, 0, 0, 0]));
        let mut w = World::new(42);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == driftwillow_world::Feature::Shell {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
                }
            }
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_bundle(1), 1);
        assert!(s.restore(id, &w.save_hex()));
        let outside = s.prepare_geometry(id).unwrap();
        assert_eq!(s.purchase_improvement(id, 9), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((outside, 0)));
        assert!(s.interact(id).is_some());
        let inside = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        let f = s.seat_review(id).unwrap();
        assert_eq!(f[..5], [1, 1, 6, 5, 1]);
        assert_ne!(f[5] & (1 << 18), 0);
        assert_ne!(f[7] & (1 << 18), 0);
        assert_eq!(f[5] & 1, 0);
        assert_eq!(f[7] & 1, 0);
        assert_eq!(f[6], 0);
        assert_eq!(f[8], 0);
        assert_eq!(s.preview_seat(id, 1, 20), Some(1));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.change_seat(id, 1, 1), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((inside, 0)));
        assert_eq!(s.change_seat(id, 1, 20), Some(1));
        let (placed, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 1);
        assert_eq!(s.change_seat(id, 1, 1), Some(3));
        assert_eq!(s.refresh_geometry(id), Some((placed, 0)));
        for _ in 0..65 {
            assert!(s.step(id, 0, -100, true));
        }
        assert_eq!(s.interact(id).unwrap().code, 1);
        assert_eq!(s.refresh_geometry(id).unwrap().1, 2);
        assert_eq!(s.seat_review(id).unwrap()[1..], [0, 6, 5, 20, 0, 0, 0, 0]);
        assert_eq!(s.change_seat(id, 20, 1), Some(0));
        assert_eq!(s.interact(id).unwrap().code, 2);
        assert_eq!(s.refresh_geometry(id).unwrap().1, 2);
        assert_eq!(s.change_seat(id, 20, 76), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.change_seat(id, 76, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
    }
    #[test]
    fn seat_approach_masks_and_legacy_recovery_preserve_native_geometry() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/corner-seat.hex").trim()
        ));
        let review = s.table_review(id).unwrap();
        assert_eq!(review[4], 1);
        assert_eq!(review[5] & (1 << 16), 0);
        let g = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        assert_eq!(s.change_table(id, 1, 18), Some(2));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/legacy-corner-seat.hex").trim()
        ));
        let old = s.snapshot(id);
        assert_eq!(s.preview_seat(id, 66, 1), Some(2));
        assert_eq!(s.change_seat(id, 66, 1), Some(2));
        assert_eq!(s.snapshot(id), old);
        assert_eq!(s.preview_table(id, 18, 1), Some(1));
        assert_eq!(s.change_table(id, 18, 1), Some(1));
        assert_eq!(s.preview_seat(id, 66, 1), Some(1));
        assert_eq!(s.change_seat(id, 66, 1), Some(1));
    }
    #[test]
    fn table_review_mask_and_checked_native_placement_use_actual_solid_collision() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.table_review(0), None);
        assert_eq!(s.preview_table(0, 0, 1), None);
        assert_eq!(s.change_table(0, 0, 1), None);
        assert_eq!(s.table_review(id), Some([1, 0, 6, 5, 0, 0, 0]));
        let mut w = World::new(42);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == driftwillow_world::Feature::Shell {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
                }
            }
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_bundle(1), 1);
        assert!(s.restore(id, &w.save_hex()));
        let outdoors = s.prepare_geometry(id).unwrap();
        assert_eq!(s.purchase_improvement(id, 8), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((outdoors, 0)));
        assert!(s.interact(id).is_some());
        let inside = s.prepare_geometry(id).unwrap();
        let snapshot = s.snapshot(id);
        let fields = s.table_review(id).unwrap();
        assert_eq!(fields[..5], [1, 1, 6, 5, 1]);
        let target = 2 + 3 + 8 * 2;
        assert_ne!(fields[5] & (1 << (target - 2)), 0);
        assert_eq!(fields[5] & 1, 0);
        assert_eq!(fields[6], 0);
        assert_eq!(s.preview_table(id, 1, target), Some(1));
        assert_eq!(s.snapshot(id), snapshot);
        assert_eq!(s.refresh_geometry(id), Some((inside, 0)));
        assert_eq!(s.change_table(id, 1, 1), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((inside, 0)));
        assert_eq!(s.change_table(id, 1, target), Some(1));
        let (after, changed) = s.refresh_geometry(id).unwrap();
        assert_eq!(changed, 1);
        assert_eq!(s.change_table(id, 1, 1), Some(3));
        assert_eq!(s.refresh_geometry(id), Some((after, 0)));
        for _ in 0..65 {
            assert!(s.step(id, 0, -100, true));
        }
        let saved = World::load_hex(&s.snapshot(id).unwrap()).unwrap();
        assert!(saved.room().unwrap().z >= 3180);
        assert_eq!(s.change_table(id, target, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1 & 1, 1);
    }
    #[test]
    fn native_reviewed_rug_placement_rebuilds_only_terrain_and_keeps_preview_read_only() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.rug_pose_review(0), None);
        assert_eq!(s.adjust_rug_pose(0, 0, 1, 0, false), None);
        assert_eq!(s.preview_rug_pose(0, 0, 1), None);
        assert_eq!(s.change_rug_pose(0, 0, 1), None);
        assert_eq!(s.rug_pose_review(id), Some([1, 0, 0, 6, 5, 0, 0]));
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
        assert!(s.restore(id, &w.save_hex()));
        let g = s.prepare_geometry(id).unwrap();
        let snapshot = s.snapshot(id);
        assert_eq!(s.rug_pose_review(id), Some([1, 1, 1, 8, 7, 0, 12]));
        let candidate = s.adjust_rug_pose(id, 0, 1, 1, true).unwrap();
        assert_eq!(candidate, 85);
        assert_eq!(s.preview_rug_pose(id, 0, candidate), Some(1));
        assert_eq!(s.snapshot(id), snapshot);
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.change_rug_pose(id, 0, 0), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.change_rug_pose(id, 0, candidate), Some(1));
        let (g2, changed) = s.refresh_geometry(id).unwrap();
        assert_eq!(changed, 1);
        assert_eq!(s.change_rug_pose(id, 0, 1), Some(3));
        assert_eq!(s.refresh_geometry(id), Some((g2, 0)));
        assert_eq!(s.change_rug_pose(id, candidate, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.rug_pose_review(id), Some([1, 1, 1, 8, 7, 1, 0]));
    }
    #[test]
    fn woven_rug_keeps_outdoor_mesh_and_only_refreshes_cottage_terrain() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.rug_style(0), None);
        assert_eq!(s.change_rug(0, 1, 2), None);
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
        assert!(s.restore(id, &w.save_hex()));
        let geometry = s.prepare_geometry(id).unwrap();
        assert_eq!(s.rug_style(id), Some(0));
        assert_eq!(s.purchase_improvement(id, 7), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((geometry, 0)));
        assert_eq!(s.change_rug(id, 1, 2), Some(0));
        assert!(s.interact(id).is_some());
        let initial = s.prepare_geometry(id).unwrap();
        assert_eq!(s.rug_style(id), Some(1));
        assert_eq!(s.change_rug(id, 2, 3), Some(3));
        assert_eq!(s.refresh_geometry(id), Some((initial, 0)));
        assert_eq!(s.change_rug(id, 1, 1), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((initial, 0)));
        assert_eq!(s.change_rug(id, 1, 2), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.rug_style(id), Some(2));
        assert_eq!(
            World::load_hex(&s.snapshot(id).unwrap())
                .unwrap()
                .woven_rug(),
            2
        );
    }
    #[test]
    fn cottage_style_rebuilds_only_changed_native_geometry() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.style_review(0), None);
        assert_eq!(s.change_style(0, 0, 0), None);
        let outside = s.prepare_geometry(id).unwrap();
        assert_eq!(s.change_style(id, 0, 0), Some(0));
        assert_eq!(s.refresh_geometry(id), Some((outside, 0)));
        let decor =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw41-decor.hex").trim())
                .unwrap();
        assert!(decor.room().is_some());
        assert!(s.restore(id, &decor.save_hex()));
        let before = s.prepare_geometry(id).unwrap();
        assert_eq!(s.change_style(id, 1, 0), Some(4));
        assert_eq!(s.refresh_geometry(id), Some((before, 0)));
        assert_eq!(s.change_style(id, 1, 2), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.style_review(id).unwrap().decor, 3);
        let mut outfit =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw53-wardrobe.hex").trim())
                .unwrap();
        assert!(outfit.room().is_none());
        outfit.x = 13500;
        outfit.z = 14250;
        outfit.facing = (0, -1);
        assert!(outfit.enter_cottage());
        assert!(s.restore(id, &outfit.save_hex()));
        s.prepare_geometry(id).unwrap();
        assert_eq!(s.change_style(id, 2, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 2);
        assert_eq!(s.style_review(id).unwrap().outfit, 2);
    }
    #[test]
    fn native_chest_sessions_use_current_review_without_copying_game_rules() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.storage_review(0), None);
        assert_eq!(s.storage_preview(0, 1, 1, false), None);
        assert_eq!(s.storage_transfer_reviewed(0, 1, 1, false, 0), None);
        assert!(!s.storage_review(id).unwrap().at_chest);
        assert_eq!(s.storage_transfer_reviewed(id, 1, 1, false, 0), Some(2));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex").trim()
        ));
        let before = s.snapshot(id);
        let quote = s.storage_review(id).unwrap().expectation(1).unwrap();
        assert_eq!(s.storage_preview(id, 1, 1, false), Some(1));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.storage_transfer_reviewed(id, 1, 1, false, quote), Some(1));
        assert_eq!(s.storage_transfer_reviewed(id, 1, 1, false, quote), Some(7));
        let changed = s.storage_review(id).unwrap().expectation(1).unwrap();
        assert_eq!(
            s.storage_transfer_reviewed(id, 1, 1, true, changed),
            Some(1)
        );
        assert_eq!(s.snapshot(id), before);
    }
    #[test]
    fn material_errands_are_atomic_across_native_save_and_geometry() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        for (fixture, day, kind, reward) in [
            (
                include_str!("../../../web/tests/fixtures/mira-stone-request.hex"),
                20270107,
                3,
                90,
            ),
            (
                include_str!("../../../web/tests/fixtures/mira-wood-request.hex"),
                20270114,
                4,
                110,
            ),
        ] {
            assert!(s.restore(id, fixture.trim()));
            let before = s.snapshot(id).unwrap();
            let review = s.resident_review(id).unwrap();
            assert_eq!(
                (
                    review.resident,
                    review.day,
                    review.errand,
                    review.errand_kind,
                    review.reward
                ),
                (2, day, 1, kind, reward)
            );
            let mesh = s.prepare_geometry(id).unwrap();
            let coins = s.frame(id).unwrap().coins;
            assert_eq!(s.errand_reviewed(id, day - 1, 1, kind), Some(2));
            assert_eq!(s.errand_reviewed(id, day, 1, 1), Some(2));
            assert_eq!(s.snapshot(id).unwrap(), before);
            assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
            assert_eq!(s.errand_reviewed(id, day, 1, kind), Some(1));
            let accepted = s.snapshot(id).unwrap();
            assert!(s.restore(id, &accepted));
            let mesh = s.prepare_geometry(id).unwrap();
            assert_eq!(s.errand_reviewed(id, day, 1, kind), Some(2));
            assert_eq!(s.snapshot(id).unwrap(), accepted);
            assert_eq!(s.errand_reviewed(id, day, 2, kind), Some(1));
            assert_eq!(s.frame(id).unwrap().coins, coins + u64::from(reward));
            assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
            assert_eq!(s.errand_reviewed(id, day, 2, kind), Some(2));
            let after = s.snapshot(id).unwrap();
            assert!(s.restore(id, &after));
            assert_eq!(s.resident_review(id).unwrap().errand, 3);
        }
    }
    #[test]
    fn native_neighbor_review_uses_the_serial_island_and_explicit_day() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.resident_review(0), None);
        assert_eq!(s.gift_reviewed(0, 1, 0, 1), None);
        assert_eq!(s.errand_reviewed(0, 0, 1, 1), None);
        assert_eq!(
            s.resident_review(id),
            Some(resident::ResidentReview::default())
        );
        assert_eq!(s.gift_reviewed(id, 1, 0, 1), Some(4));
        assert_eq!(s.errand_reviewed(id, 0, 1, 1), Some(2));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex").trim()
        ));
        let review = s.resident_review(id).unwrap();
        assert_eq!(review.resident, 2);
        assert_eq!(review.errand, 2);
        assert_eq!(
            s.errand_reviewed(id, review.day, 1, review.errand_kind),
            Some(2)
        );
    }
    #[test]
    fn native_island_review_is_read_only_and_tracks_exhibits() {
        let mut s = Sessions::default();
        assert_eq!(s.island_review(0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.island_review(id), Some([1, 1, 0, 0, 0, 0, 0, 0]));
        let fixture = include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let before = s.snapshot(id);
        let review = s.island_review(id).unwrap();
        let mesh = s.prepare_geometry(id).unwrap();
        assert_eq!(s.island_review(id), Some(review));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
        assert_eq!(s.donate(id, 10), Some(1));
        let updated = s.island_review(id).unwrap();
        assert_eq!(updated[2], review[2] + 3);
        assert_eq!(updated[6], review[6] + 3);
    }
    #[test]
    fn native_appearance_changes_only_actor_geometry() {
        let mut s = Sessions::default();
        assert_eq!(s.appearance_review(0), None);
        assert_eq!(s.change_appearance(0, 0, 1), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.appearance_review(id), Some([0, 0]));
        assert_eq!(s.change_appearance(id, 0, 1), Some(2));
        let fixture = include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let before = s.snapshot(id);
        assert_eq!(s.appearance_review(id), Some([0, 1]));
        let mesh = s.prepare_geometry(id).unwrap();
        assert_eq!(s.change_appearance(id, 1, 2), Some(4));
        assert_eq!(s.change_appearance(id, 0, 1024), Some(3));
        assert_eq!(s.change_appearance(id, 0, 0), Some(5));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
        assert_eq!(s.change_appearance(id, 0, 804), Some(1));
        assert_eq!(s.appearance_review(id), Some([804, 1]));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 2);
        let saved = s.snapshot(id).unwrap();
        assert!(s.restore(id, &saved));
        assert_eq!(s.appearance_review(id), Some([804, 1]));
    }
    #[test]
    fn mobile_large_chest_review_uses_shared_capacity_and_conserves_materials() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw72-chest-upgrade-counter.hex").trim()
        ));
        assert_eq!(s.island_stamps(id), Some(3));
        assert_eq!(s.improvement_preview(id, 12), Some(1));
        assert_eq!(s.purchase_improvement(id, 12), Some(1));
        assert_eq!(s.purchase_improvement(id, 12), Some(3));
        assert_eq!(s.island_stamps(id), Some(0));
        assert_eq!(s.storage_review(id).unwrap().capacity, 200);
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw72-expanded-chest.hex").trim()
        ));
        assert_eq!(s.storage_review_v4(0), None);
        let words = s.storage_review_v4(id).unwrap();
        assert_eq!(words[26], 200);
        assert_eq!(words[27], 0);
        assert_eq!(words[39], 120);
        let r = s.storage_review(id).unwrap();
        assert_eq!(r.total, 120);
        assert_eq!(r.capacity, 200);
        assert!(r.at_chest);
        let old = r.expectation(1).unwrap();
        assert_eq!(s.storage_preview(id, 1, 120, false), Some(1));
        assert_eq!(s.storage_transfer_reviewed(id, 1, 120, false, old), Some(1));
        assert_eq!(s.storage_transfer_reviewed(id, 1, 120, true, old), Some(7));
        let r = s.storage_review(id).unwrap();
        assert_eq!(r.total, 0);
        assert_eq!(r.held[0], 120);
        let words = s.storage_review_v4(id).unwrap();
        assert_eq!(words[27], 120);
        assert_eq!(words[39], 0);
        assert_eq!(
            s.storage_transfer_reviewed(id, 1, 120, true, r.expectation(1).unwrap()),
            Some(1)
        );
        let saved = s.snapshot(id).unwrap();
        assert!(s.restore(id, &saved));
        assert_eq!(s.storage_review(id).unwrap().capacity, 200);
        assert_eq!(s.storage_review(id).unwrap().stored[0], 120);
    }
    #[test]
    fn native_catch_day_review_and_claim_preserve_geometry() {
        let mut s = Sessions::default();
        assert_eq!(s.catch_day_review(0), None);
        assert_eq!(s.claim_catch_day(0, 0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.catch_day_review(id), Some([0, 0, 0, 0, 0, 0]));
        let fixture = include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim();
        assert!(s.restore(id, fixture));
        s.sync_clock(id, CivilTime::new(2027, 1, 17, 12, 0).unwrap());
        assert_eq!(s.catch_day_review(id), Some([20270117, 1, 3, 0, 0, 0]));
        let before = s.snapshot(id);
        let mesh = s.prepare_geometry(id).unwrap();
        assert_eq!(s.claim_catch_day(id, 20270116), Some(4));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.claim_catch_day(id, 20270117), Some(1));
        assert_eq!(s.frame(id).unwrap().coins, 460);
        assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
        assert_eq!(s.catch_day_review(id), Some([20270117, 1, 3, 1, 1, 1]));
        assert_eq!(s.claim_catch_day(id, 20270117), Some(3));
        let saved = s.snapshot(id).unwrap();
        assert!(s.restore(id, &saved));
        assert_eq!(s.catch_day_review(id), Some([20270117, 1, 3, 1, 1, 1]));
    }
    #[test]
    fn native_trail_review_and_stamp_preserve_geometry() {
        let mut s = Sessions::default();
        assert_eq!(s.trail_review(0), None);
        assert_eq!(s.stamp_trail(0, 0, 0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.trail_review(id), Some([0, 0, 0, 0, 0]));
        let fixture = include_str!("../../../web/tests/fixtures/trail-final-station.hex").trim();
        assert!(s.restore(id, fixture));
        s.sync_clock(id, CivilTime::new(2027, 1, 2, 12, 0).unwrap());
        assert_eq!(s.trail_review(id), Some([20270102, 4, 7, 0, 0]));
        let before = s.snapshot(id);
        let mesh = s.prepare_geometry(id).unwrap();
        assert_eq!(s.stamp_trail(id, 20270102, 3), Some(4));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.stamp_trail(id, 20270102, 4), Some(2));
        assert_eq!(s.refresh_geometry(id), Some((mesh, 0)));
        assert_eq!(s.trail_review(id), Some([20270102, 4, 15, 1, 1]));
        assert_eq!(s.stamp_trail(id, 20270102, 4), Some(3));
    }
    #[test]
    fn native_conversation_code_uses_current_world_and_adopted_day() {
        let mut s = Sessions::default();
        assert_eq!(s.conversation_code(0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.conversation_code(id), Some(0));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw44-accepted-shell.hex").trim()
        ));
        s.sync_clock(id, CivilTime::new(2027, 7, 1, 12, 0).unwrap());
        let before = s.snapshot(id);
        let code = s.conversation_code(id).unwrap();
        assert!((1..=18).contains(&code));
        assert_eq!(s.snapshot(id), before);
    }
    #[test]
    fn native_event_calendar_is_bounded_read_only_and_coherent() {
        let mut s = Sessions::default();
        assert_eq!(s.island_events(0), None);
        let id = s.create(42).unwrap();
        s.sync_clock(id, CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        let before = s.snapshot(id);
        assert_eq!(
            s.island_events(id),
            Some([20270102, 300, 1320, 1, 1, 20270117, 480, 1020, 0, 0])
        );
        assert_eq!(s.snapshot(id), before);
        s.sync_clock(id, CivilTime::new(2027, 1, 2, 22, 0).unwrap());
        assert_eq!(s.island_events(id).unwrap()[0], 20270109);
        s.sync_clock(id, CivilTime::new(9999, 12, 31, 23, 59).unwrap());
        assert_eq!(s.island_events(id), Some([u32::MAX; 10]));
    }
    #[test]
    fn native_weather_outlook_matches_session_time_without_mutation() {
        let mut s = Sessions::default();
        assert_eq!(s.weather_outlook(0), None);
        let id = s.create(42).unwrap();
        s.sync_clock(id, CivilTime::new(2027, 11, 30, 23, 59).unwrap());
        let before = s.snapshot(id);
        let slots = s.weather_outlook(id).unwrap();
        assert_eq!(slots[0].unwrap().day, 20271201);
        assert_eq!(slots[0].unwrap().minute, 0);
        assert_eq!(s.snapshot(id), before);
        let clock = s
            .sync_clock(id, CivilTime::new(2027, 12, 1, 0, 0).unwrap())
            .unwrap();
        assert_eq!(clock.weather, slots[0].unwrap().weather as u32);
    }
    #[test]
    fn native_field_schedule_uses_session_time_and_does_not_mutate() {
        let mut s = Sessions::default();
        assert_eq!(s.wildlife_mask(0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.wildlife_mask(id), Some(1));
        let t = CivilTime::new(2027, 7, 1, 7, 59).unwrap();
        s.sync_clock(id, t);
        let before = s.snapshot(id);
        assert_eq!(s.wildlife_mask(id), Some(60));
        assert_eq!(s.snapshot(id), before);
        s.sync_clock(id, CivilTime::new(2027, 7, 1, 8, 0).unwrap());
        assert_eq!(s.wildlife_mask(id), Some(29));
    }
    #[test]
    fn native_mail_review_reads_real_postcard_without_geometry_rebuild() {
        let mut s = Sessions::default();
        assert_eq!(s.mail_review(0), None);
        assert_eq!(s.read_mail(0, 0, 0), None);
        let id = s.create(42).unwrap();
        assert_eq!(s.mail_review(id).unwrap()[..4], [1, 0, 0, 0]);
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/mail-counter.hex").trim()
        ));
        let review = s.mail_review(id).unwrap();
        assert_eq!(review[..5], [1, 1, 1, 1, 20270103]);
        let kind = review[5];
        let g = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        assert_eq!(s.read_mail(id, 20270104, kind), Some(3));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.read_mail(id, 20270103, kind), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        let r = s.mail_review(id).unwrap();
        assert_eq!(r[..6], [1, 1, 0, 1, 20270103, kind | 128]);
        assert_eq!(s.read_mail(id, 20270103, kind), Some(4));
    }
    #[test]
    fn native_collection_review_tracks_real_fish_and_never_mutates() {
        let mut s = Sessions::default();
        assert_eq!(s.collection_review(0), None);
        let id = s.create(42).unwrap();
        let empty = s.collection_review(id).unwrap();
        assert_eq!(empty[0], 1);
        assert_eq!(empty[1..], [0; 19]);
        let fixture = include_str!("../../../web/tests/fixtures/copperwake-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let before = s.snapshot(id);
        let r = s.collection_review(id).unwrap();
        assert_eq!(r[7], 2);
        assert_eq!(r[13], 2);
        assert_eq!(r[19], 0);
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.donate(id, 20), Some(1));
        let r = s.collection_review(id).unwrap();
        assert_eq!(r[1], 32);
        assert_eq!(r[7], 2);
        assert_eq!(r[13], 1);
    }
    #[test]
    fn native_care_review_real_actions_rewards_once_without_geometry_rebuild() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.care_review(0), None);
        assert_eq!(s.claim_care_reward(0, 0), None);
        assert_eq!(s.care_review(id), Some([1, 0, 0, 0, 0, 0, 0, 0]));
        assert_eq!(s.claim_care_reward(id, 0), Some(0));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/care-last-shell.hex").trim()
        ));
        assert_eq!(s.care_review(id), Some([1, 20270101, 1, 1, 1, 1, 0, 0]));
        assert_eq!(s.claim_care_reward(id, 20270101), Some(2));
        assert_eq!(s.pickup(id), Some(1));
        let g = s.prepare_geometry(id).unwrap();
        assert_eq!(s.claim_care_reward(id, 20270101), Some(1));
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.care_review(id), Some([1, 20270101, 1, 2, 1, 1, 1, 1]));
        assert_eq!(s.claim_care_reward(id, 20270101), Some(3));
        let next = CivilTime::new(2027, 1, 2, 5, 0).unwrap();
        s.sync_clock(id, next);
        assert_eq!(s.claim_care_reward(id, 20270101), Some(4));
        assert_eq!(s.care_review(id), Some([1, 20270102, 1, 0, 0, 0, 0, 1]));
    }
    #[test]
    fn reviewed_native_fence_geometry_and_stock_conservation() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.fence_review(0), None);
        assert_eq!(s.change_fence(0, 0, 0, 1), None);
        assert_eq!(s.fence_review(id), Some([1, 0, 0, 0, 0, 0, 0]));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/fence-site.hex").trim()
        ));
        let review = s.fence_review(id).unwrap();
        let target = review[1];
        assert_eq!(review, [1, target, 0, 8, 0, 1, 1]);
        let g = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        assert_eq!(s.change_fence(id, target + 1, 0, 1), Some(5));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.change_fence(id, target, 0, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.fence_review(id), Some([1, target, 1, 7, 2, 0, 1]));
        assert_eq!(s.change_fence(id, target, 1, 2), Some(1));
        assert_eq!(s.fence_review(id), Some([1, target, 2, 7, 2, 1, 0]));
        assert_eq!(s.change_fence(id, target, 2, 0), Some(2));
        assert_eq!(s.fence_review(id), Some(review));
    }
    #[test]
    fn native_roof_review_requires_expansion_and_refreshes_terrain_only() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.roof_review(0), None);
        assert_eq!(s.change_roof_finish(0, 0, 1), None);
        assert_eq!(s.roof_review(id), Some([1, 0, 0]));
        assert_eq!(s.change_roof_finish(id, 0, 1), Some(0));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim()
        ));
        assert_eq!(s.roof_review(id), Some([1, 0, 0]));
        assert_eq!(s.purchase_improvement(id, 1), Some(1));
        assert_eq!(s.roof_review(id), Some([1, 1, 0]));
        let g = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        assert_eq!(s.change_roof_finish(id, 1, 2), Some(3));
        assert_eq!(s.change_roof_finish(id, 0, 4), Some(2));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.change_roof_finish(id, 0, 2), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.roof_review(id), Some([1, 1, 2]));
        let saved = s.snapshot(id).unwrap();
        assert!(s.restore(id, &saved));
        assert_eq!(s.roof_review(id), Some([1, 1, 2]));
    }
    #[test]
    fn native_cultivar_target_review_and_plant_only_update_terrain() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.cultivar_review(0), None);
        assert_eq!(s.plant_cultivar(0, 0, 0, 0), None);
        assert_eq!(s.cultivar_review(id), Some([1, 0, 3, 0, 0]));
        assert_eq!(s.plant_cultivar(id, 0, 0, 0), Some(5));
        let fixture = include_str!("../../../web/tests/fixtures/cultivar-parent.hex");
        assert!(s.restore(id, fixture.trim()));
        let day = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        assert!(s.sync_clock(id, day).is_some());
        assert_eq!(s.cultivar_review(id), Some([1, 1, 3, 17, 17]));
        let g = s.prepare_geometry(id).unwrap();
        let before = s.snapshot(id);
        assert_eq!(s.plant_cultivar(id, 16, 17, 1), Some(5));
        assert_eq!(s.plant_cultivar(id, 17, 17, 2), Some(4));
        assert_eq!(s.snapshot(id), before);
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        assert_eq!(s.plant_cultivar(id, 17, 17, 1), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        assert_eq!(s.cultivar_review(id), Some([1, 0, 3, 0, 0]));
    }
    #[test]
    fn native_market_review_is_bounded_and_trade_keeps_geometry() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.market_review(0), None);
        assert_eq!(s.market_trade(0, 0, 0, 0, 0, 1), None);
        assert_eq!(s.market_review(id), Some([1, 0, 0, 0, 0, 0, 0, 0, 0]));
        let fixture = include_str!("../../../web/tests/fixtures/side-table-counter.hex");
        assert!(s.restore(id, fixture.trim()));
        let sunday = CivilTime::new(2027, 1, 3, 5, 0).unwrap();
        assert!(s.sync_clock(id, sunday).is_some());
        let r = s.market_review(id).unwrap();
        assert_eq!(r[..2], [1, 1]);
        assert_eq!(r[3], 1);
        assert!(r[6] >= 3);
        let g = s.prepare_geometry(id).unwrap();
        let saved = s.snapshot(id);
        assert_eq!(
            s.market_trade(id, r[2] as u32, r[4] as u32 + 1, 0, r[7], 2),
            Some(3)
        );
        assert_eq!(s.snapshot(id), saved);
        assert_eq!(
            s.market_trade(id, r[2] as u32, r[4] as u32, 0, r[7], 2),
            Some(1)
        );
        assert_eq!(s.refresh_geometry(id), Some((g, 0)));
        let after = s.market_review(id).unwrap();
        assert_eq!(after[5], 2);
        assert_eq!(after[7], r[7] - 2 * r[4]);
    }
    #[test]
    fn mobile_counter_and_milestones_preserve_real_inventory_and_ledger() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.sale_quote(0, 0), None);
        assert_eq!(s.sell_reviewed(0, 0, 40), None);
        assert_eq!(s.donation_preview(0, 10), None);
        assert_eq!(s.donate(0, 10), None);
        assert_eq!(s.milestone_progress(0, 0), None);
        assert_eq!(s.milestone_state(0), None);
        assert_eq!(s.claim_milestone(0, 0), None);
        assert_eq!(s.sale_quote(id, 0), Some(0));
        assert_eq!(s.sell_reviewed(id, 0, 0), Some(2));
        assert_eq!(s.donation_preview(id, 10), Some(2));
        assert_eq!(s.donate(id, 10), Some(2));
        assert_eq!(s.milestone_progress(id, 0), Some(5 << 16));
        assert_eq!(s.milestone_progress(id, 15), Some(0));
        assert_eq!(s.milestone_state(id), Some(0));
        assert_eq!(s.claim_milestone(id, 0), Some(0));
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim(),
        )
        .unwrap();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(s.restore(id, &w.save_hex()));
        assert_eq!(s.sale_quote(id, 0), Some(40));
        assert_eq!(s.sell_reviewed(id, 0, 40), Some(1));
        assert_eq!(s.sell_reviewed(id, 0, 40), Some(6));
        assert_eq!(w.sell_bundle(1), 1);
        assert_eq!(s.snapshot(id), Some(w.save_hex()));
        let w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        assert!(s.restore(id, &w.save_hex()));
        let earned = s.milestone_state(id).unwrap();
        assert_ne!(earned & (1 << 5), 0);
        assert_eq!(s.milestone_progress(id, 5), Some((1 << 16) | 1));
        assert_eq!(s.claim_milestone(id, 5), Some(1));
        assert_eq!(s.claim_milestone(id, 5), Some(2));
        assert_eq!(s.island_stamps(id), Some(1));
        assert_eq!(s.milestone_state(id).unwrap() >> 16, 1 << 5);
    }
    #[test]
    fn mobile_pier_purchase_rebuilds_static_geometry_once_and_preserves_canonical_save() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let fixture = include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let initial = s.snapshot(id);
        let mesh = s.prepare_geometry(id).unwrap();
        let coins = s.frame(id).unwrap().coins;
        assert_eq!(s.improvement_preview(id, 11), Some(1));
        assert_eq!(s.snapshot(id), initial);
        assert_eq!(s.purchase_improvement(id, 11), Some(1));
        assert_eq!(s.frame(id).unwrap().coins, coins - 240);
        assert_eq!(s.tile(id, 15, 0), Some(3));
        let (new, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 1);
        assert_ne!(new, mesh);
        assert_eq!(s.purchase_improvement(id, 11), Some(3));
        assert_eq!(s.refresh_geometry(id), Some((new, 0)));
        let saved = s.snapshot(id).unwrap();
        assert!(s.restore(id, &saved));
        assert_eq!(s.tile(id, 16, 0), Some(3));
        assert_eq!(s.snapshot(id).unwrap(), saved);
    }
    #[test]
    fn mobile_improvements_and_landscaping_revalidate_the_live_session() {
        use driftwillow_world::{Feature, Pickup};
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let other = s.create(7).unwrap();
        let other_before = s.snapshot(other);
        assert_eq!(s.island_stamps(0), None);
        assert_eq!(s.island_stamps(id), Some(0));
        assert_eq!(s.improvement_preview(0, 0), None);
        assert_eq!(s.purchase_improvement(0, 0), None);
        assert_eq!(s.landscape_state(0), None);
        assert_eq!(s.toggle_landscape(0), None);
        assert_eq!(s.select_landscape_material(0, 1), None);
        assert_eq!(s.improvement_preview(id, 0), Some(2));
        assert_eq!(s.purchase_improvement(id, 0), Some(2));
        assert_eq!(s.toggle_landscape(id), Some(0));
        assert_eq!(s.select_landscape_material(id, 1), Some(false));
        let mut w = World::new(42);
        for day in 1..=3 {
            w.refresh_day(CivilTime::new(2027, 1, day, 5, 0).unwrap());
            for z in 0..32 {
                for x in 0..32 {
                    if w.cell(x, z).feature == Feature::Shell {
                        w.x = x * 1000 + 500;
                        w.z = z * 1000 + 500;
                        assert_eq!(w.pickup(), Pickup::Collected);
                    }
                }
            }
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert_eq!(w.sell_bundle(1), 1);
        }
        assert!(s.restore(id, &w.save_hex()));
        let initial = s.snapshot(id);
        for item in 0..4 {
            assert_eq!(s.improvement_preview(id, item), Some(1));
        }
        assert_eq!(s.snapshot(id), initial);
        let old = s.prepare_geometry(id).unwrap();
        assert_eq!(s.purchase_improvement(id, 13), Some(0));
        assert_eq!(s.refresh_geometry(id), Some((old, 0)));
        // Moving away invalidates a previously actionable quote.
        assert!(s.step(id, 100, 0, true));
        for _ in 0..20 {
            assert!(s.step(id, 100, 0, true));
        }
        assert_eq!(s.purchase_improvement(id, 0), Some(2));
        assert!(s.restore(id, &w.save_hex()));
        for item in 0..4 {
            assert_eq!(s.purchase_improvement(id, item), Some(1));
            assert_eq!(driftwillow_world::improvements::purchase(&mut w, item), 1);
            assert_eq!(s.purchase_improvement(id, item), Some(3));
        }
        assert_eq!(s.snapshot(id), Some(w.save_hex()));
        assert_eq!(s.landscape_state(id), Some(257));
        assert_eq!(s.toggle_landscape(id), Some(1));
        assert_eq!(s.select_landscape_material(id, 3), Some(true));
        assert_eq!(s.landscape_state(id).unwrap() & 0xffff, 771);
        assert_eq!(s.select_landscape_material(id, 4), Some(false));
        assert_eq!(s.toggle_landscape(id), Some(2));
        assert_eq!(s.landscape_state(id).unwrap() & 0xffff, 769);
        assert_eq!(s.snapshot(other), other_before);
    }
    #[test]
    fn independent_sessions_follow_the_same_authoritative_fixed_ticks() {
        let mut s = Sessions::default();
        let a = s.create(42).unwrap();
        let b = s.create(7).unwrap();
        let other = s.snapshot(b).unwrap();
        let mut w = World::new(42);
        for i in 0..120 {
            let (dx, dz, run) = if i < 60 {
                (100, 0, false)
            } else {
                (0, -100, true)
            };
            assert!(s.step(a, dx, dz, run));
            w.step(dx, dz, run);
        }
        assert_eq!(s.snapshot(a), Some(w.save_hex()));
        assert_eq!(s.snapshot(b), Some(other));
        let frame = s.frame(a).unwrap();
        assert_eq!(
            (frame.x, frame.z, frame.fx, frame.fz, frame.tick),
            (w.x, w.z, w.facing.0, w.facing.1, 120)
        );
        assert_eq!(
            (frame.indoor, frame.width, frame.depth, frame.capacity),
            (false, SIZE, SIZE, 20)
        );
        for z in 0..SIZE {
            for x in 0..SIZE {
                let c = w.cell(x, z);
                assert_eq!(
                    s.tile(a, x, z),
                    Some(c.ground as u32 | ((c.feature as u32) << 3))
                );
            }
        }
        for (x, z) in [(-1, 0), (SIZE, 0), (0, -1), (0, SIZE)] {
            assert_eq!(s.tile(a, x, z), None);
        }
        let old = include_str!("../../../web/tests/fixtures/dw37-expanded-cottage.hex").trim();
        let cottage = World::load_hex(old).unwrap();
        assert!(cottage.room().is_some());
        assert!(s.restore(a, old));
        let frame = s.frame(a).unwrap();
        let room = cottage.room().unwrap();
        assert_eq!((frame.indoor, frame.width, frame.depth), (true, 8, 7));
        assert_eq!(
            (frame.x, frame.z, frame.fx, frame.fz),
            (room.x, room.z, room.facing.0, room.facing.1)
        );
        let canonical = s.snapshot(a).unwrap();
        assert!(!s.restore(a, "not a save"));
        assert_eq!(s.snapshot(a), Some(canonical));
    }
    #[test]
    fn bounded_handles_never_alias_after_close_or_exhaustion() {
        let mut s = Sessions::default();
        let handles = std::array::from_fn::<_, MAX_SESSIONS, _>(|i| s.create(i as u32).unwrap());
        assert_eq!(s.create(9), None);
        assert!(s.close(handles[0]));
        assert!(!s.close(handles[0]));
        let fresh = s.create(42).unwrap();
        assert_ne!(fresh, handles[0]);
        for missing in [0, handles[0], u64::MAX] {
            assert_eq!(s.frame(missing), None);
            assert_eq!(s.tile(missing, 0, 0), None);
            assert_eq!(s.snapshot(missing), None);
            assert!(!s.step(missing, 0, 0, true));
            assert!(!s.restore(missing, &World::new(42).save_hex()));
        }
        assert!(s.close(fresh));
        s.next = u64::MAX;
        assert_eq!(s.create(11), None);
    }
    #[test]
    fn bulk_tiles_are_exact_read_only_and_bounded() {
        let mut sessions = Sessions::default();
        let id = sessions.create(42).unwrap();
        let save = sessions.snapshot(id).unwrap();
        let tiles = sessions.tiles(id).unwrap();
        assert_eq!(tiles.len(), TILE_COUNT);
        for (i, value) in tiles.iter().enumerate() {
            assert_eq!(
                Some(*value),
                sessions.tile(id, (i % SIZE as usize) as i32, (i / SIZE as usize) as i32)
            );
        }
        assert_eq!(sessions.snapshot(id), Some(save));
        assert!(sessions.close(id));
        assert_eq!(sessions.tiles(id), None);
    }
    #[test]
    fn mobile_actions_use_real_shell_and_owned_tool_state() {
        use driftwillow_world::{Feature, TILE};
        let mut sessions = Sessions::default();
        let id = sessions.create(42).unwrap();
        let mut world = World::new(42);
        let (x, z) = (0..SIZE)
            .flat_map(|z| (0..SIZE).map(move |x| (x, z)))
            .find(|&(x, z)| world.cell(x, z).feature == Feature::Shell)
            .unwrap();
        world.x = x * TILE + 500;
        world.z = z * TILE + 500;
        assert!(sessions.restore(id, &world.save_hex()));
        assert_eq!(sessions.hint(id), Some(world.context_hint()));
        let collected = world.pickup().code();
        assert_eq!(collected, 1);
        assert_eq!(sessions.pickup(id), Some(collected));
        assert_eq!(sessions.snapshot(id), Some(world.save_hex()));
        let old = include_str!("../../../web/tests/fixtures/dw20-shovel-hole.hex").trim();
        let mut owned = World::load_hex(old).unwrap();
        assert!(owned.has_shovel());
        assert!(owned.room().is_none());
        assert!(sessions.restore(id, old));
        for direction in [1, 1, -1, 0] {
            assert_eq!(
                sessions.cycle_tool(id, direction),
                Some(owned.cycle_tool(direction))
            );
            assert_eq!(sessions.frame(id).unwrap().tool, owned.active_tool());
            assert_eq!(sessions.hint(id), Some(owned.context_hint()));
        }
        assert_eq!(sessions.hint(0), None);
        assert_eq!(sessions.pickup(0), None);
        assert_eq!(sessions.cycle_tool(0, 1), None);
    }
    #[test]
    fn independent_civil_clocks_observe_the_actual_forward_only_day_and_rain() {
        use driftwillow_world::{calendar::CivilTime, weather::Weather};
        let mut s = Sessions::default();
        let a = s.create(42).unwrap();
        let b = s.create(7).unwrap();
        assert_eq!(s.clock(a).unwrap().date, 20000101);
        let dawn = CivilTime::new(2027, 1, 1, 4, 59).unwrap();
        let early = s.sync_clock(a, dawn).unwrap();
        assert_eq!(
            (
                early.date,
                early.gameplay_day,
                early.minute,
                early.phase,
                early.advanced
            ),
            (20270101, 20261231, 299, 0, true)
        );
        let next = CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        let day = s.sync_clock(a, next).unwrap();
        assert_eq!(
            (day.gameplay_day, day.phase, day.advanced),
            (20270101, 1, true)
        );
        let exact = s.snapshot(a).unwrap();
        assert!(!s.sync_clock(a, next).unwrap().advanced);
        assert!(!s.sync_clock(a, dawn).unwrap().advanced);
        assert_eq!(s.clock(a).unwrap().gameplay_day, 20270101);
        assert_eq!(s.snapshot(a), Some(exact));
        assert_eq!(s.clock(b).unwrap().date, 20000101);
        assert_eq!(s.clock(0), None);
        assert_eq!(s.sync_clock(0, next), None);
        // Create a genuine rainwaterable dawnbell on a deterministic wet island day.
        let wet = CivilTime::new(2027, 6, 2, 6, 0).unwrap();
        let mut w = World::new(42);
        w.refresh_day(wet);
        w.x = 15500;
        w.z = 16500;
        w.facing = (0, 1);
        assert_eq!(w.weather(wet), Weather::Rain);
        assert_eq!(w.tend_garden(), 1);
        assert!(s.restore(a, &w.save_hex()));
        let rain = s.sync_clock(a, wet).unwrap();
        assert_eq!(
            (rain.advanced, rain.watered, rain.weather, rain.season),
            (false, 1, 2, 2)
        );
        assert_eq!(w.rain_water(wet), 1);
        assert_eq!(s.snapshot(a), Some(w.save_hex()));
        assert_eq!(s.sync_clock(a, wet).unwrap().watered, 0);
        let future = CivilTime::new(2027, 6, 3, 5, 0).unwrap();
        assert!(s.sync_clock(a, future).unwrap().advanced);
        assert!(w.refresh_day(future));
        let _ = w.rain_water(future);
        assert_eq!(s.snapshot(a), Some(w.save_hex()));
        assert_eq!(w.garden_at(15, 17), 4);
    }
    #[test]
    fn pocket_equipping_invalidates_only_real_tool_switches() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let fixture = include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let slots = s.pockets(id).unwrap();
        let index = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Net as u32)
            .unwrap();
        let exp = slots[index];
        assert_eq!(s.activate_pocket(id, index, exp), Some(1));
        let token = s.net_press(id).unwrap();
        assert_eq!(s.activate_pocket(id, index, exp ^ 65536), Some(0));
        assert_eq!(s.net_aiming(id), Some(true));
        assert_eq!(s.activate_pocket(id, index, exp), Some(2));
        assert_eq!(s.net_release(id, token), None);
    }
    #[test]
    fn mobile_selective_geometry_refresh_does_not_rebuild_on_motion() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let (first, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 3);
        let before = s.geometry_bytes(id, first.token, 1).unwrap().as_ptr();
        for _ in 0..60 {
            assert!(s.step(id, 100, 0, false));
            assert_eq!(s.refresh_geometry(id), Some((first, 0)));
            assert_eq!(
                s.geometry_bytes(id, first.token, 1).unwrap().as_ptr(),
                before
            );
        }
        assert_eq!(s.drive(id, 100_000_000, 0, 100, false), Some(6));
        assert_eq!(s.refresh_geometry(id), Some((first, 0)));
        let day = driftwillow_world::calendar::CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        s.sync_clock(id, day).unwrap();
        let (next, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 1);
        assert_ne!(next.token, first.token);
        assert_eq!(s.geometry_bytes(id, first.token, 1), None);
        let fixture = include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let (restored, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 3);
        let buf = s.geometry_bytes(id, restored.token, 1).unwrap().as_ptr();
        let slots = s.pockets(id).unwrap();
        let index = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Net as u32)
            .unwrap();
        assert_eq!(s.activate_pocket(id, index, slots[index]), Some(1));
        let (equip, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 2);
        assert_eq!(s.geometry_bytes(id, equip.token, 1).unwrap().as_ptr(), buf);
        let token = s.net_press(id).unwrap();
        let (aim, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 2);
        assert_eq!(s.geometry_bytes(id, aim.token, 1).unwrap().as_ptr(), buf);
        s.net_release(id, token);
        let (_, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 3);
        let bench = include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex").trim();
        assert!(s.restore(id, bench));
        assert_ne!(s.pickup(id), Some(0));
        let (holding, flags) = s.refresh_geometry(id).unwrap();
        assert_eq!(flags, 3);
        let slots = s.pockets(id).unwrap();
        let index = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Bench as u32)
            .unwrap();
        assert_eq!(s.activate_pocket(id, index, slots[index] ^ 65536), Some(0));
        assert_eq!(s.refresh_geometry(id), Some((holding, 0)));
        assert_eq!(s.activate_pocket(id, index, slots[index]), Some(1));
        assert_eq!(s.refresh_geometry(id).unwrap().1, 1);
        let i = s.index(id).unwrap();
        let slot = s.slots[i].as_mut().unwrap();
        slot.static_dirty = true;
        slot.next_geometry = u64::MAX;
        assert_eq!(s.refresh_geometry(id), None);
        assert_eq!(s.refresh_geometry(0), None);
    }
    #[test]
    fn geometry_tokens_pin_old_observations_and_restore_invalidates() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.geometry_bytes(id, 1, 1), None);
        let first = s.prepare_geometry(id).unwrap();
        let bytes = s.geometry_bytes(id, first.token, 1).unwrap().to_vec();
        assert!(s.step(id, 100, 0, false));
        assert_eq!(s.geometry_bytes(id, first.token, 1), Some(bytes.as_slice()));
        let second = s.prepare_geometry(id).unwrap();
        assert_ne!(first.token, second.token);
        assert_eq!(s.geometry_bytes(id, first.token, 1), None);
        assert_eq!(
            s.geometry_bytes(id, second.token, 1),
            Some(bytes.as_slice())
        );
        let save = s.snapshot(id).unwrap();
        assert!(s.restore(id, &save));
        assert_eq!(s.geometry_bytes(id, second.token, 1), None);
        let index = s.index(id).unwrap();
        s.slots[index].as_mut().unwrap().next_geometry = u64::MAX;
        assert_eq!(s.prepare_geometry(id), None);
    }
    #[test]
    fn driver_pause_cancels_real_net_and_restore_resets_fraction() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        let fixture = include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let slots = s.pockets(id).unwrap();
        let index = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Net as u32)
            .unwrap();
        assert_eq!(s.activate_pocket(id, index, slots[index]), Some(1));
        let token = s.net_press(id).unwrap();
        assert!(s.reset_driver(id));
        assert_eq!(s.net_release(id, token), None);
        assert_eq!(s.drive(id, 9_000_000, 100, 0, false), Some(0));
        let save = s.snapshot(id).unwrap();
        assert!(s.restore(id, &save));
        assert_eq!(s.drive(id, 9_000_000, 100, 0, false), Some(0));
    }
    #[test]
    fn controller_modal_priority_tool_actions_and_net_owner_are_verified() {
        use controls::*;
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.controls(id, EAST).unwrap(), ControlFeedback::default());
        s.controls(id, 0).unwrap();
        let edges = s.controls(id, EAST | WEST | SOUTH | CAMERA).unwrap();
        assert_eq!(edges.action, Some((false, 0, 0)));
        assert_eq!(edges.pickup, Some(0));
        assert!(edges.running);
        assert!(edges.camera);
        assert_eq!(
            s.controls(id, EAST | WEST | SOUTH | CAMERA).unwrap().action,
            None
        );
        s.controls(id, 0).unwrap();
        assert_eq!(s.controls(id, RIGHT).unwrap().tool, Some(0));
        s.controls(id, 0).unwrap();
        let modal = s.controls(id, NORTH | WEST | EAST).unwrap();
        assert!(modal.pockets);
        assert_eq!((modal.pickup, modal.action), (None, None));
        assert_eq!(s.controls(id, EAST).unwrap(), ControlFeedback::default());
        s.controls(id, 0).unwrap();
        let fixture = include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim();
        assert!(s.restore(id, fixture));
        let slots = s.pockets(id).unwrap();
        let index = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Net as u32)
            .unwrap();
        assert_eq!(s.activate_pocket(id, index, slots[index]), Some(1));
        s.controls(id, 0).unwrap();
        s.controls(id, EAST).unwrap();
        assert_eq!(s.net_aiming(id), Some(true));
        let pause = s.controls(id, EAST | PAUSE).unwrap();
        assert!(pause.pause);
        assert_eq!(s.net_aiming(id), Some(false));
        assert_eq!(s.controls(id, 0).unwrap().catch, None);
        s.controls(id, EAST).unwrap();
        assert_eq!(s.net_aiming(id), Some(true));
        assert!(s.controls(id, 0).unwrap().catch.is_some());
        let external = s.net_press(id).unwrap();
        s.controls(id, EAST).unwrap();
        assert_eq!(s.controls(id, 0).unwrap().catch, None);
        assert_eq!(s.net_aiming(id), Some(true));
        assert!(s.net_release(id, external).is_some());
        let mut world = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw20-shovel-hole.hex").trim(),
        )
        .unwrap();
        assert_eq!(world.toggle_shovel(), 1);
        assert!(s.restore(id, &world.save_hex()));
        // Saved tools are stowed on load; select the shovel from the real pocket list.
        let slots = s.pockets(id).unwrap();
        let i = slots
            .iter()
            .position(|word| word & 65535 == driftwillow_world::pockets::Item::Shovel as u32)
            .unwrap();
        assert_eq!(s.activate_pocket(id, i, slots[i]), Some(1));
        s.controls(id, 0).unwrap();
        assert!(s.controls(id, EAST).unwrap().action.unwrap().0);
        let path = include_str!("../../../web/tests/fixtures/dw33-earth.hex").trim();
        assert!(s.restore(id, path));
        assert_eq!(s.world_mut(id).unwrap().toggle_path_mode(), 1);
        s.controls(id, 0).unwrap();
        assert_eq!(s.controls(id, EAST).unwrap().action.unwrap().1, 6);
        assert!(!s.controls_profile(id, 99));
        assert!(!s.controls_profile(0, 0));
        assert!(s.controls_profile(id, 0));
        assert!(s.controls_profile(id, 1));
        assert_eq!(s.controls(id, SOUTH).unwrap(), ControlFeedback::default());
        assert_eq!(s.controls(0, 0), None);
    }
    #[test]
    fn friendship_review_uses_independent_saved_portrait_rewards() {
        let mut s = Sessions::default();
        let id = s.create(42).unwrap();
        assert_eq!(s.friendship_review(0), None);
        assert_eq!(s.friendship_review(id), Some([1, 0, 12, 0, 0]));
        assert!(s.restore(
            id,
            include_str!("../../../web/tests/fixtures/mira-portrait-ready.hex").trim()
        ));
        assert_eq!(s.friendship_review(id), Some([1, 0, 12, 0, 11]));
        let w = s.world_mut(id).unwrap();
        w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 2, 12, 12, 0).unwrap());
        assert_eq!(w.greet_mira(), 1);
        assert_eq!(s.friendship_review(id), Some([1, 2, 12, 0, 12]));
    }
    #[test]
    fn tool_ring_review_guard_preserves_the_same_hold_and_cancels_a_real_switch() {
        let mut sessions = Sessions::default();
        let id = sessions.create(42).unwrap();
        assert_eq!(sessions.tool_ring_review(0), None);
        assert_eq!(sessions.choose_tool(0, 0, 0), None);
        assert_eq!(sessions.tool_ring_review(id), Some([1, 0, 1, 0]));
        assert_eq!(sessions.choose_tool(id, 0, 4), Some(3));
        assert!(sessions.restore(
            id,
            include_str!("../../../web/tests/fixtures/dw25-cedarwing.hex").trim()
        ));
        let words = sessions.tool_ring_review(id).unwrap();
        assert_ne!(words[2] & 16, 0);
        assert_eq!(sessions.choose_tool(id, words[1], 4), Some(1));
        let token = sessions.net_press(id).unwrap();
        assert_eq!(sessions.choose_tool(id, 0, 0), Some(4));
        assert_eq!(sessions.choose_tool(id, 4, 4), Some(2));
        assert_eq!(sessions.net_aiming(id), Some(true));
        assert_eq!(sessions.choose_tool(id, 4, 0), Some(1));
        assert_eq!(sessions.net_aiming(id), Some(false));
        assert_eq!(sessions.net_release(id, token), None);
    }
    #[test]
    fn mobile_net_tokens_reject_stale_and_cancelled_releases_and_catch_real_cedarwing() {
        use driftwillow_world::{Feature, Ground, TILE, calendar::CivilTime};
        let mut sessions = Sessions::default();
        let id = sessions.create(42).unwrap();
        assert_eq!(sessions.net_press(id), None);
        let old = include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim();
        let mut w = World::load_hex(old).unwrap();
        assert!(w.has_net());
        w.refresh_day(CivilTime::new(2027, 2, 1, 12, 0).unwrap());
        let (x, z) = (1..SIZE)
            .flat_map(|z| (0..SIZE).map(move |x| (x, z)))
            .find(|&(x, z)| {
                let c = w.cell(x, z - 1);
                (w.insect_kind(x, z) == 1)
                    & (c.ground != Ground::Sea)
                    & matches!(
                        c.feature,
                        Feature::Empty
                            | Feature::Shell
                            | Feature::Twig
                            | Feature::Garden
                            | Feature::Resident
                    )
            })
            .unwrap();
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
        let original = w.save_hex();
        let count = w.insects_caught();
        assert!(sessions.restore(id, &original));
        for _ in 0..6 {
            if sessions.frame(id).unwrap().tool == 4 {
                break;
            }
            sessions.cycle_tool(id, 1);
        }
        assert_eq!(sessions.frame(id).unwrap().tool, 4);
        let first = sessions.net_press(id).unwrap();
        assert_eq!(sessions.net_aiming(id), Some(true));
        assert_eq!(sessions.net_press(id), None);
        assert_eq!(sessions.net_release(id, first + 1), None);
        assert_eq!(sessions.net_cancel(id), Some(true));
        assert_eq!(sessions.net_aiming(id), Some(false));
        assert_eq!(sessions.net_release(id, first), None);
        let second = sessions.net_press(id).unwrap();
        assert!(second > first);
        assert_eq!(sessions.cycle_tool(id, 0), Some(4)); // neutral is not a switch
        assert_eq!(sessions.net_release(id, second), Some(1));
        assert_eq!(
            World::load_hex(&sessions.snapshot(id).unwrap())
                .unwrap()
                .insects_caught(),
            count + 1
        );
        assert_eq!(sessions.net_release(id, second), None);
        assert_eq!(sessions.net_cancel(id), Some(false));
        let third = sessions.net_press(id).unwrap();
        assert_ne!(sessions.cycle_tool(id, 1), Some(4));
        assert_eq!(sessions.net_aiming(id), Some(false));
        assert_eq!(sessions.net_release(id, third), None);
        for _ in 0..6 {
            if sessions.frame(id).unwrap().tool == 4 {
                break;
            }
            sessions.cycle_tool(id, 1);
        }
        let fourth = sessions.net_press(id).unwrap();
        assert!(!sessions.restore(id, "invalid"));
        assert_eq!(sessions.net_aiming(id), Some(true));
        assert!(sessions.restore(id, &original));
        assert_eq!(sessions.net_aiming(id), Some(false));
        assert_eq!(sessions.net_release(id, fourth), None);
        for _ in 0..6 {
            if sessions.frame(id).unwrap().tool == 4 {
                break;
            }
            sessions.cycle_tool(id, 1);
        }
        let index = sessions.index(id).unwrap();
        sessions.slots[index].as_mut().unwrap().next_net = u64::MAX;
        assert_eq!(sessions.net_press(id), None);
        assert_eq!(sessions.net_aiming(id), Some(false));
        assert_eq!(sessions.net_aiming(0), None);
        assert_eq!(sessions.net_release(0, 1), None);
        assert_eq!(sessions.net_cancel(0), None);
        assert_eq!(sessions.net_press(0), None);
    }
}
