//! Native interaction feedback, deliberately separate from equipped tools and net gestures.
use driftwillow_world::{Action, World};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InteractionKind {
    Inspect = 0,
    EquippedTool = 1,
    Enter = 2,
    Exit = 3,
    Furniture = 4,
    Tree = 5,
    Garden = 6,
    Alder = 7,
    Mira = 8,
    RotateBench = 9,
    StandBench = 10,
    Lantern = 11,
    FillHole = 12,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interaction {
    pub kind: InteractionKind,
    pub code: u32,
}
fn result(kind: InteractionKind, code: u32) -> Interaction {
    Interaction { kind, code }
}
pub fn perform(w: &mut World) -> Interaction {
    use InteractionKind::*;
    if w.active_tool() != 0 || w.path_mode() {
        return result(EquippedTool, w.context_hint());
    }
    let hint = w.context_hint();
    if w.room().is_some() {
        if hint == 12 {
            return result(Exit, u32::from(w.leave_cottage()));
        }
        return result(Furniture, w.use_furniture());
    }
    match hint {
        43 => result(StandBench, u32::from(w.stand_bench())),
        42 => result(RotateBench, u32::from(w.rotate_bench())),
        53 => result(Lantern, w.toggle_lantern()),
        29 => result(FillHole, u32::from(w.kick_hole())),
        6 => result(Enter, u32::from(w.enter_cottage())),
        7 => result(Alder, w.greet_alder()),
        45 => result(Mira, w.greet_mira()),
        _ => match w.interact() {
            Action::Tree => result(Tree, w.shake_tree()),
            Action::Garden => result(Garden, w.tend_garden()),
            _ => result(Inspect, hint),
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{Feature, SIZE, TILE, calendar::CivilTime};
    fn face(w: &mut World, x: i32, z: i32) {
        w.x = x * TILE + 500;
        w.z = z * TILE - 250;
        w.facing = (0, 1);
    }
    #[test]
    fn outdoor_interactions_match_world_and_never_consume_equipped_actions() {
        let mut w = World::new(42);
        let day = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        w.refresh_day(day);
        assert_eq!(perform(&mut w), result(InteractionKind::Inspect, 0));
        for (feature, kind) in [
            (Feature::Tree, InteractionKind::Tree),
            (Feature::Garden, InteractionKind::Garden),
            (Feature::Resident, InteractionKind::Alder),
        ] {
            let (x, z) = (0..SIZE)
                .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
                .find(|&(x, z)| w.cell(x, z).feature == feature)
                .unwrap();
            face(&mut w, x, z);
            assert_eq!(perform(&mut w).kind, kind);
        }
        let mut mira = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw42-mira-greeting.hex").trim(),
        )
        .unwrap();
        let loc = i32::from(mira.mira_site()) - 1;
        face(&mut mira, loc % SIZE, loc / SIZE);
        let mut copy = mira.clone();
        assert_eq!(
            perform(&mut mira),
            result(InteractionKind::Mira, copy.greet_mira())
        );
        assert_eq!(mira, copy);
        let mut hole = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw20-shovel-hole.hex").trim(),
        )
        .unwrap();
        assert_eq!(hole.toggle_shovel(), 1);
        let before = hole.clone();
        assert_eq!(
            perform(&mut hole),
            result(InteractionKind::EquippedTool, before.context_hint())
        );
        assert_eq!(hole, before);
        assert_eq!(hole.toggle_shovel(), 2);
        // The fixture contains an actual hole; face it independently of the saved avatar.
        let (x, z) = (0..SIZE)
            .flat_map(|x| (0..SIZE).map(move |z| (x, z)))
            .find(|&(x, z)| {
                let mut h = hole.clone();
                face(&mut h, x, z);
                h.context_hint() == 29
            })
            .unwrap();
        face(&mut hole, x, z);
        assert_eq!(perform(&mut hole), result(InteractionKind::FillHole, 1));
        let mut path =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw33-earth.hex").trim())
                .unwrap();
        assert_eq!(path.toggle_path_mode(), 1);
        let before = path.clone();
        assert_eq!(
            perform(&mut path),
            result(InteractionKind::EquippedTool, before.context_hint())
        );
        assert_eq!(path, before);
    }
    #[test]
    fn furniture_home_and_rest_are_authoritative() {
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(perform(&mut w), result(InteractionKind::Enter, 1));
        assert_eq!(perform(&mut w), result(InteractionKind::Exit, 1));
        assert_eq!(perform(&mut w), result(InteractionKind::Enter, 1));
        for _ in 0..30 {
            w.step(0, -100, false);
        }
        let mut copy = w.clone();
        let expected = copy.use_furniture();
        assert_eq!(
            perform(&mut w),
            result(InteractionKind::Furniture, expected)
        );
        assert_eq!(w, copy);
        let mut lantern =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw50-lantern.hex").trim())
                .unwrap();
        assert_eq!(perform(&mut lantern), result(InteractionKind::Lantern, 1));
        assert_eq!(perform(&mut lantern), result(InteractionKind::Lantern, 2));
        let mut bench = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex").trim(),
        )
        .unwrap();
        let mut copy = bench.clone();
        assert_eq!(perform(&mut copy), result(InteractionKind::RotateBench, 1));
        for _ in 0..30 {
            if bench.bench_resting() {
                break;
            }
            bench.step(0, -100, false);
        }
        assert!(bench.bench_resting());
        assert_eq!(perform(&mut bench), result(InteractionKind::StandBench, 1));
        assert!(!bench.bench_resting());
    }
}
