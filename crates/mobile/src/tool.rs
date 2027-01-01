//! Stable mobile-facing feedback for the authoritative equipped-tool action.
use driftwillow_world::{World, calendar::CivilTime};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ToolActionKind {
    Hands = 0,
    Fishing = 1,
    Watering = 2,
    Digging = 3,
    NetHold = 4,
    Timber = 5,
    Path = 6,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolFeedback {
    pub kind: ToolActionKind,
    pub code: u32,
}
fn feedback(kind: ToolActionKind, code: u32) -> ToolFeedback {
    ToolFeedback { kind, code }
}
pub fn perform(world: &mut World, time: CivilTime) -> ToolFeedback {
    use ToolActionKind::*;
    if world.path_mode() {
        return feedback(Path, world.path_action());
    }
    match world.active_tool() {
        1 => feedback(Fishing, world.fish_action_at(time) as u32),
        2 => feedback(Watering, world.water_zone()),
        3 => feedback(Digging, world.dig_action()),
        4 => feedback(NetHold, u32::from(world.net_aiming())), // Only a gesture token may release a swing.
        5 => feedback(Timber, world.wood_action()),
        _ => feedback(Hands, 0),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{Pickup, TILE, crafting::Craft};
    fn with_twigs(count: usize) -> World {
        let mut w = World::new(42);
        for (x, z) in [(14, 16), (18, 16), (16, 14), (16, 18), (15, 15)]
            .into_iter()
            .take(count)
        {
            w.x = x * TILE + 500;
            w.z = z * TILE + 500;
            assert_eq!(w.pickup(), Pickup::CollectedTwig);
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        w
    }
    #[test]
    fn fishing_watering_and_net_feedback_use_real_world_rules() {
        let day = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut rod = with_twigs(5);
        assert_eq!(perform(&mut rod, day), feedback(ToolActionKind::Hands, 0));
        assert_eq!(rod.craft_rod(), Craft::Built);
        assert_eq!(rod.toggle_rod(), 1);
        rod.x = 16500;
        rod.z = 29500;
        rod.facing = (0, 1);
        assert_eq!(perform(&mut rod, day), feedback(ToolActionKind::Fishing, 2));
        for _ in 0..160 {
            if rod.fishing().status() == 2 {
                break;
            }
            rod.step(0, 0, false);
        }
        assert_eq!(perform(&mut rod, day), feedback(ToolActionKind::Fishing, 4));
        assert_eq!(rod.fish_caught(), 1);
        let mut can = with_twigs(3);
        assert_eq!(can.craft_can(), Craft::Built);
        can.refresh_day(day);
        can.x = 15500;
        can.z = 16500;
        can.facing = (0, 1);
        assert_eq!(can.tend_garden(), 1);
        assert_eq!(can.toggle_can(), 1);
        assert_eq!(
            perform(&mut can, day),
            feedback(ToolActionKind::Watering, 1)
        );
        let mut net = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw23-beetle-counter.hex").trim(),
        )
        .unwrap();
        assert_eq!(net.toggle_net(), 1);
        let before = net.clone();
        assert_eq!(perform(&mut net, day), feedback(ToolActionKind::NetHold, 0));
        assert_eq!(net, before);
        assert!(net.begin_net_aim());
        assert_eq!(perform(&mut net, day), feedback(ToolActionKind::NetHold, 1));
        net.cancel_net_aim();
    }
    #[test]
    fn path_dig_and_timber_match_the_authoritative_action_exactly() {
        let day = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut dig = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw20-shovel-hole.hex").trim(),
        )
        .unwrap();
        assert_eq!(dig.toggle_shovel(), 1);
        let mut a = dig.clone();
        assert_eq!(
            perform(&mut dig, day),
            feedback(ToolActionKind::Digging, a.dig_action())
        );
        assert_eq!(dig, a);
        let mut timber =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw48-wood.hex").trim())
                .unwrap();
        assert_eq!(timber.toggle_axe(), 1);
        let mut b = timber.clone();
        assert_eq!(
            perform(&mut timber, day),
            feedback(ToolActionKind::Timber, b.wood_action())
        );
        assert_eq!(timber, b);
        let mut path =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw33-earth.hex").trim())
                .unwrap();
        assert_eq!(path.toggle_path_mode(), 1);
        let mut c = path.clone();
        assert_eq!(
            perform(&mut path, day),
            feedback(ToolActionKind::Path, c.path_action())
        );
        assert_eq!(path, c);
    }
}
