//! Platform-neutral held-button edges for native touch and standardized controllers.
//! The UI supplies physical positions (south/east/west/north), not vendor key names.
pub const SOUTH: u32 = 1;
pub const EAST: u32 = 2;
pub const WEST: u32 = 4;
pub const NORTH: u32 = 8;
pub const LEFT: u32 = 16;
pub const RIGHT: u32 = 32;
pub const CAMERA: u32 = 64;
pub const PAUSE: u32 = 128;
const KNOWN: u32 = 255;
/// The same standard analog dead zone and bounded integer input as desktop.
pub fn axis(value: f32) -> i32 {
    if !value.is_finite() || value.abs() <= 0.15 {
        0
    } else {
        (value.clamp(-1., 1.) * 100.).round() as i32
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Edges {
    pub action_pressed: bool,
    pub action_released: bool,
    pub pickup: bool,
    pub pockets: bool,
    pub running: bool,
    pub tool: i32,
    pub camera: bool,
    pub pause: bool,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Switch,
    Xbox,
}
#[derive(Default)]
pub struct Gate {
    held: u32,
    rearm: bool,
    profile: Profile,
}
impl Gate {
    /// Profile switch, focus loss, and disconnect all require release before fresh controls.
    pub fn reset(&mut self) {
        self.held = 0;
        self.rearm = true;
    }
    pub fn profile(&mut self, profile: Profile) {
        if profile != self.profile {
            self.profile = profile;
            self.reset();
        }
    }
    pub fn observe(&mut self, held: u32) -> Edges {
        let held = held & KNOWN;
        if self.rearm {
            if held == 0 {
                self.rearm = false;
            }
            return Edges::default();
        }
        let pressed = held & !self.held;
        let released = self.held & !held;
        self.held = held;
        let (action, run, pickup, pockets) = match self.profile {
            Profile::Switch => (EAST, SOUTH, WEST, NORTH),
            Profile::Xbox => (SOUTH, EAST, NORTH, WEST),
        };
        Edges {
            action_pressed: pressed & action != 0,
            action_released: released & action != 0,
            pickup: pressed & pickup != 0,
            pockets: pressed & pockets != 0,
            running: held & run != 0,
            tool: i32::from(pressed & RIGHT != 0) - i32::from(pressed & LEFT != 0),
            camera: pressed & CAMERA != 0,
            pause: pressed & PAUSE != 0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analog_axis_uses_identical_deadzone_and_bounds() {
        for (value, expected) in [
            (f32::NAN, 0),
            (f32::INFINITY, 0),
            (0.15, 0),
            (-0.15, 0),
            (0.16, 16),
            (-0.286, -29),
            (2., 100),
            (-2., -100),
        ] {
            assert_eq!(axis(value), expected);
        }
    }
    #[test]
    fn physical_switch_edges_and_neutral_wake_match_desktop_and_browser() {
        let mut g = Gate::default();
        assert_eq!(
            g.observe(EAST | SOUTH | WEST | NORTH | RIGHT | CAMERA | PAUSE),
            Edges {
                action_pressed: true,
                action_released: false,
                pickup: true,
                pockets: true,
                running: true,
                tool: 1,
                camera: true,
                pause: true
            }
        );
        assert_eq!(
            g.observe(EAST | SOUTH | WEST | NORTH | RIGHT | CAMERA | PAUSE),
            Edges {
                running: true,
                ..Edges::default()
            }
        );
        assert_eq!(
            g.observe(LEFT),
            Edges {
                action_released: true,
                tool: -1,
                ..Edges::default()
            }
        );
        g.reset();
        assert_eq!(g.observe(EAST), Edges::default());
        assert_eq!(g.observe(0), Edges::default());
        assert!(g.observe(EAST).action_pressed);
        g.profile(Profile::Xbox);
        assert_eq!(g.observe(SOUTH), Edges::default());
        assert_eq!(g.observe(0), Edges::default());
        assert_eq!(
            g.observe(SOUTH | EAST | NORTH | WEST),
            Edges {
                action_pressed: true,
                pickup: true,
                pockets: true,
                running: true,
                ..Edges::default()
            }
        );
        g.profile(Profile::Xbox);
        assert!(g.observe(0).action_released);
        assert_eq!(g.observe(1 << 31), Edges::default());
    }
}
