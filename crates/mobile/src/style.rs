//! Cottage style review and commit use the same World geometry and unlock rules.
use driftwillow_world::World;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleReview {
    pub indoors: bool,
    pub expanded: bool,
    pub layout: u32,
    pub decor: u32,
    pub outfit: u32,
    pub next_layout_status: u32,
}
impl StyleReview {
    pub fn of(w: &World) -> Self {
        let indoors = w.room().is_some();
        let layout = u32::from(w.cottage_layout());
        Self {
            indoors,
            expanded: w.cottage_expanded(),
            layout,
            decor: u32::from(w.room_decor()),
            outfit: u32::from(w.wardrobe()),
            next_layout_status: if indoors {
                w.clone().arrange_cottage(1 - layout)
            } else {
                0
            },
        }
    }
}
/// kind 0 furniture, 1 wallpaper, 2 wardrobe. 1 changed; 0 unavailable;
/// 2 invalid kind; 3 collision/resting; 4 the reviewed value is stale.
pub fn change(w: &mut World, kind: u32, expected: u32) -> u32 {
    if w.room().is_none() {
        return 0;
    }
    let current = match kind {
        0 => u32::from(w.cottage_layout()),
        1 => u32::from(w.room_decor()),
        2 => u32::from(w.wardrobe()),
        _ => return 2,
    };
    if current != expected {
        return 4;
    }
    match kind {
        0 => w.arrange_cottage(1 - current),
        1 => u32::from(w.cycle_room_decor() != 0),
        _ => u32::from(w.cycle_outfit() != 0),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn enter(mut w: World) -> World {
        if w.room().is_none() {
            w.x = 13500;
            w.z = 14250;
            w.facing = (0, -1);
            assert!(w.enter_cottage());
        }
        w
    }
    #[test]
    fn genuine_cottage_layout_preview_and_unlocked_palettes_revalidate() {
        let mut w = World::new(42);
        assert!(!StyleReview::of(&w).indoors);
        assert_eq!(StyleReview::of(&w).next_layout_status, 0);
        assert_eq!(change(&mut w, 0, 0), 0);
        w = enter(w);
        let before = w.clone();
        let r = StyleReview::of(&w);
        assert!(r.indoors);
        assert!(!r.expanded);
        assert_eq!(r.layout, 0);
        assert_eq!(r.next_layout_status, 1);
        assert_eq!(w, before);
        assert_eq!(change(&mut w, 3, 0), 2);
        assert_eq!(change(&mut w, 0, 1), 4);
        assert_eq!(change(&mut w, 1, 0), 0);
        assert_eq!(change(&mut w, 2, 0), 0);
        assert_eq!(w, before);
        assert_eq!(change(&mut w, 0, 0), 1);
        assert_eq!(w.cottage_layout(), 1);
        assert_eq!(change(&mut w, 0, 0), 4);
        assert_eq!(change(&mut w, 0, 1), 1);
        assert_eq!(w, before);
        // Walk into the prospective furniture footprint in the original layout.
        let mut blocked = w.clone();
        for _ in 0..12 {
            blocked.step(-100, 0, true);
        }
        for _ in 0..55 {
            blocked.step(0, -100, true);
        }
        assert_eq!(StyleReview::of(&blocked).next_layout_status, 3);
        let unchanged = blocked.clone();
        assert_eq!(change(&mut blocked, 0, 0), 3);
        assert_eq!(blocked, unchanged);
        let mut decorated = enter(
            World::load_hex(include_str!("../../../web/tests/fixtures/dw41-decor.hex").trim())
                .unwrap(),
        );
        let d = StyleReview::of(&decorated);
        assert_eq!(d.decor, 2);
        assert_eq!(change(&mut decorated, 1, 2), 1);
        assert_eq!(decorated.room_decor(), 3);
        assert_eq!(change(&mut decorated, 1, 2), 4);
        assert_eq!(World::load_hex(&decorated.save_hex()).unwrap(), decorated);
        let mut dressed = enter(
            World::load_hex(include_str!("../../../web/tests/fixtures/dw53-wardrobe.hex").trim())
                .unwrap(),
        );
        let d = StyleReview::of(&dressed);
        assert_eq!(d.outfit, 1);
        assert_eq!(change(&mut dressed, 2, 1), 1);
        assert_eq!(dressed.wardrobe(), 2);
        assert_eq!(change(&mut dressed, 2, 1), 4);
        assert_eq!(World::load_hex(&dressed.save_hex()).unwrap(), dressed);
    }
}
