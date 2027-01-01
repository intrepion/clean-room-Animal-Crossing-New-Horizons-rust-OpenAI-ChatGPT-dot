//! Platform-neutral mobile session state. Native UI and FFI adapters remain separate.
//! No global single-world assumption: each bounded handle has its own authoritative island.
pub mod ffi;
use driftwillow_world::{SIZE, World};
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
struct Slot {
    id: Handle,
    world: Box<World>,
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
        self.slots
            .get_mut(i)?
            .as_mut()
            .map(|slot| slot.world.as_mut())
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
        let Some(w) = self.world_mut(id) else {
            return false;
        };
        w.step(dx, dz, run);
        true
    }
    pub fn hint(&self, id: Handle) -> Option<u32> {
        self.world(id).map(World::context_hint)
    }
    pub fn pickup(&mut self, id: Handle) -> Option<u32> {
        self.world_mut(id).map(|w| w.pickup().code())
    }
    pub fn cycle_tool(&mut self, id: Handle, direction: i32) -> Option<u32> {
        self.world_mut(id).map(|w| w.cycle_tool(direction))
    }
    pub fn snapshot(&self, id: Handle) -> Option<String> {
        self.world(id).map(World::save_hex)
    }
    pub fn restore(&mut self, id: Handle, snapshot: &str) -> bool {
        let Some(w) = self.world_mut(id) else {
            return false;
        };
        let Ok(loaded) = World::load_hex(snapshot) else {
            return false;
        };
        *w = loaded;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
