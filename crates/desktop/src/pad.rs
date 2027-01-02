//! Native-independent standard controller snapshots and neutral/fresh-input policy.
pub const SOUTH: u32 = 1 << 0;
pub const EAST: u32 = 1 << 1;
pub const WEST: u32 = 1 << 2;
pub const NORTH: u32 = 1 << 3;
pub const START: u32 = 1 << 4;
pub const SELECT: u32 = 1 << 5;
pub const RIGHT_THUMB: u32 = 1 << 6;
pub const UP: u32 = 1 << 7;
pub const DOWN: u32 = 1 << 8;
pub const LEFT: u32 = 1 << 9;
pub const RIGHT: u32 = 1 << 10;
pub const LB: u32 = 1 << 11;
pub const RB: u32 = 1 << 12;
pub const OTHER: u32 = 1 << 13;
pub const LEFT_THUMB: u32 = 1 << 14;
/// Standard APIs report positions, not a controller's printed face letters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Standard,
    Switch,
}
impl Profile {
    pub fn next(self) -> Self {
        match self {
            Self::Standard => Self::Switch,
            Self::Switch => Self::Standard,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "XBOX",
            Self::Switch => "SWITCH",
        }
    }
    pub fn interact(self) -> u32 {
        match self {
            Self::Standard => SOUTH,
            Self::Switch => EAST,
        }
    }
    pub fn run(self) -> u32 {
        match self {
            Self::Standard => EAST,
            Self::Switch => SOUTH,
        }
    }
    pub fn pockets(self) -> u32 {
        match self {
            Self::Standard => WEST,
            Self::Switch => NORTH,
        }
    }
    pub fn pickup(self) -> u32 {
        match self {
            Self::Standard => NORTH,
            Self::Switch => WEST,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub id: usize,
    axes: [i32; 4],
    buttons: u32,
}
impl Snapshot {
    pub fn new(id: usize, axes: [f32; 4], buttons: u32) -> Self {
        Self {
            id,
            axes: axes.map(axis),
            buttons,
        }
    }
    pub fn neutral(self) -> bool {
        self.axes == [0; 4] && self.buttons == 0
    }
}
fn axis(value: f32) -> i32 {
    if !value.is_finite() || value.abs() <= 0.15 {
        0
    } else {
        (value.clamp(-1., 1.) * 100.).round() as i32
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Interact,
    Pickup,
    Pockets,
    Pause,
    Journal,
    Atlas,
    Tools,
    Camera,
    Craft,
    Trade,
    Shop,
    PrevTool,
    NextTool,
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Close,
    Mark,
    Tab,
    PageUp,
    PageDown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub vector: (i32, i32, bool),
    fresh: u32,
    held: u32,
    released: u32,
    profile: Profile,
}
impl Frame {
    pub fn released(self, button: u32) -> bool {
        self.released & button != 0
    }
    pub fn interact_released(self) -> bool {
        self.released(self.profile.interact())
    }
    pub fn action(self, menu: bool) -> Option<Action> {
        use Action::*;
        let map: &[(u32, Action)] = if menu {
            &[
                (START, Close),
                (self.profile.run(), Close),
                (self.profile.pockets(), Close),
                (self.profile.interact(), Confirm),
                (self.profile.pickup(), Mark),
                (SELECT, Tab),
                (UP, Up),
                (DOWN, Down),
                (LEFT, Left),
                (RIGHT, Right),
                (LB, PageDown),
                (RB, PageUp),
            ]
        } else {
            &[
                (START, Pause),
                (self.profile.interact(), Interact),
                (self.profile.pockets(), Pockets),
                (self.profile.pickup(), Pickup),
                (SELECT, Journal),
                (UP, Atlas),
                (DOWN, Tools),
                (RIGHT_THUMB, Camera),
                (LEFT_THUMB, Shop),
                (LB, Craft),
                (RB, Trade),
                (LEFT, PrevTool),
                (RIGHT, NextTool),
            ]
        };
        let fresh = if !menu && self.held & (LEFT | RIGHT) == LEFT | RIGHT {
            self.fresh & !(LEFT | RIGHT)
        } else {
            self.fresh
        };
        map.iter()
            .find_map(|(button, action)| (fresh & button != 0).then_some(*action))
    }
}
#[derive(Debug, Default)]
pub struct Gate {
    id: Option<usize>,
    armed: bool,
    prior: u32,
    profile: Profile,
}
impl Gate {
    pub fn with_profile(profile: Profile) -> Self {
        Self {
            profile,
            ..Self::default()
        }
    }
    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn set_profile(&mut self, profile: Profile) {
        if self.profile != profile {
            self.profile = profile;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.armed = false;
        self.prior = 0;
    }
    pub fn read(&mut self, snapshot: Option<Snapshot>) -> Option<Frame> {
        let Some(p) = snapshot else {
            self.id = None;
            self.reset();
            return None;
        };
        if self.id != Some(p.id) {
            self.id = Some(p.id);
            self.reset();
        }
        if !self.armed {
            if p.neutral() {
                self.armed = true;
            }
            return None;
        }
        let fresh = p.buttons & !self.prior;
        let released = self.prior & !p.buttons;
        self.prior = p.buttons;
        Some(Frame {
            vector: (p.axes[0], p.axes[1], p.buttons & self.profile.run() != 0),
            fresh,
            held: p.buttons,
            released,
            profile: self.profile,
        })
    }
}
/// Explicit keyboard precedence even if opposite keyboard directions cancel.
pub fn combined(
    keyboard: (i32, i32, bool),
    keyboard_present: bool,
    pad: (i32, i32, bool),
) -> (i32, i32, bool) {
    let (x, z) = if keyboard_present {
        (keyboard.0, keyboard.1)
    } else {
        (pad.0, pad.1)
    };
    (x, z, keyboard.2 || pad.2)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_focus_disconnect_and_id_gate_prevent_stale_actions() {
        let mut gate = Gate::default();
        let n = Snapshot::new(1, [0.; 4], 0);
        let held = Snapshot::new(1, [0.9, -0.5, 0., 0.], SOUTH | EAST);
        assert!(!Snapshot::new(1, [0.; 4], SOUTH).neutral());
        assert_eq!(gate.read(Some(held)), None);
        assert_eq!(gate.read(Some(n)), None);
        let f = gate.read(Some(held)).unwrap();
        assert_eq!(f.vector, (90, -50, true));
        assert_eq!(f.action(false), Some(Action::Interact));
        assert_eq!(gate.read(Some(held)).unwrap().action(false), None);
        let release = gate.read(Some(n)).unwrap();
        assert!(release.released(SOUTH));
        assert!(!release.released(NORTH));
        gate.reset();
        assert_eq!(gate.read(Some(held)), None);
        assert_eq!(gate.read(Some(n)), None);
        assert_eq!(
            gate.read(Some(held)).unwrap().action(false),
            Some(Action::Interact)
        );
        assert_eq!(gate.read(None), None);
        let other = Snapshot { id: 2, ..held };
        assert_eq!(gate.read(Some(other)), None);
        assert_eq!(gate.read(Some(Snapshot { id: 2, ..n })), None);
        assert_eq!(
            gate.read(Some(other)).unwrap().action(false),
            Some(Action::Interact)
        );
        assert_eq!(axis(f32::NAN), 0);
        assert_eq!(axis(0.1), 0);
        assert_eq!(axis(-9.), -100);
        assert_eq!(axis(9.), 100);
    }
    #[test]
    fn every_menu_action_and_movement_precedence() {
        use Action::*;
        for (b, a) in [
            (START, Pause),
            (SOUTH, Interact),
            (WEST, Pockets),
            (NORTH, Pickup),
            (SELECT, Journal),
            (UP, Atlas),
            (DOWN, Tools),
            (RIGHT_THUMB, Camera),
            (LEFT_THUMB, Shop),
            (LB, Craft),
            (RB, Trade),
            (LEFT, PrevTool),
            (RIGHT, NextTool),
        ] {
            assert_eq!(
                Frame {
                    vector: (0, 0, false),
                    fresh: b,
                    held: b,
                    released: 0,
                    profile: Profile::Standard,
                }
                .action(false),
                Some(a)
            );
        }
        for (b, a) in [
            (START, Close),
            (EAST, Close),
            (WEST, Close),
            (SOUTH, Confirm),
            (NORTH, Mark),
            (SELECT, Tab),
            (UP, Up),
            (DOWN, Down),
            (LEFT, Left),
            (RIGHT, Right),
            (LB, PageDown),
            (RB, PageUp),
        ] {
            assert_eq!(
                Frame {
                    vector: (0, 0, false),
                    fresh: b,
                    held: b,
                    released: 0,
                    profile: Profile::Standard,
                }
                .action(true),
                Some(a)
            );
        }
        assert_eq!(
            Frame {
                vector: (0, 0, false),
                fresh: LEFT,
                held: LEFT | RIGHT,
                released: 0,
                profile: Profile::Standard,
            }
            .action(false),
            None
        );
        assert_eq!(
            Frame {
                vector: (0, 0, false),
                fresh: OTHER,
                held: OTHER,
                released: 0,
                profile: Profile::Standard,
            }
            .action(true),
            None
        );
        assert_eq!(combined((0, 0, false), true, (70, 20, true)), (0, 0, true));
        assert_eq!(
            combined((0, 0, false), false, (70, 20, false)),
            (70, 20, false)
        );
        assert_eq!(
            combined((100, 0, true), true, (70, 20, false)),
            (100, 0, true)
        );
    }
    #[test]
    fn switch_positions_and_remapping_require_fresh_neutral() {
        let mut gate = Gate::with_profile(Profile::Switch);
        let neutral = Snapshot::new(1, [0.; 4], 0);
        assert_eq!(gate.profile().label(), "SWITCH");
        assert_eq!(gate.read(Some(neutral)), None);
        for (button, action, menu) in [
            (EAST, Action::Interact, false),
            (NORTH, Action::Pockets, false),
            (WEST, Action::Pickup, false),
            (EAST, Action::Confirm, true),
            (SOUTH, Action::Close, true),
            (NORTH, Action::Close, true),
            (WEST, Action::Mark, true),
        ] {
            let snap = Snapshot::new(1, [0.; 4], button);
            assert_eq!(gate.read(Some(snap)).unwrap().action(menu), Some(action));
            let released = gate.read(Some(neutral)).unwrap();
            assert_eq!(released.interact_released(), button == EAST);
        }
        let run = Snapshot::new(1, [0.8, 0., 0., 0.], SOUTH);
        assert_eq!(gate.read(Some(run)).unwrap().vector, (80, 0, true));
        gate.set_profile(gate.profile().next());
        assert_eq!(gate.profile().label(), "XBOX");
        assert_eq!(gate.read(Some(run)), None);
        assert_eq!(gate.read(Some(neutral)), None);
        let f = gate.read(Some(run)).unwrap();
        assert_eq!(f.action(false), Some(Action::Interact));
        assert_eq!(f.vector, (80, 0, false));
        gate.set_profile(Profile::Standard);
        assert!(gate.read(Some(neutral)).unwrap().interact_released());
        assert_eq!(Profile::Standard.next(), Profile::Switch);
    }
}
