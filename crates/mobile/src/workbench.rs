//! Workbench preview and commit share the authoritative recipes and result encoding.
use driftwillow_world::World;
pub fn preview(w: &World, recipe: u32) -> u32 {
    match recipe {
        3 => w.rod_preview(),
        7 => w.can_preview(),
        9 => w.shovel_preview(),
        11 => w.net_preview(),
        17 => w.axe_preview(),
        19 => w.lantern_preview(),
        _ => return 0,
    }
    .code()
}
pub fn craft(w: &mut World, recipe: u32) -> u32 {
    match recipe {
        3 => w.craft_rod(),
        7 => w.craft_can(),
        9 => w.craft_shovel(),
        11 => w.craft_net(),
        17 => w.craft_axe(),
        19 => w.craft_lantern(),
        _ => return 0,
    }
    .code()
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{crafting::Craft, pockets::Item};
    #[test]
    fn previews_and_commits_report_exact_authoritative_results() {
        let mut w = World::new(42);
        assert_eq!(preview(&w, 0), 0);
        assert_eq!(craft(&mut w, 0), 0);
        for recipe in [3, 7, 9, 11, 17, 19] {
            assert_eq!(preview(&w, recipe), Craft::NotAtWorkbench.code());
            assert_eq!(craft(&mut w, recipe), Craft::NotAtWorkbench.code());
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        for recipe in [3, 7, 9, 11, 17, 19] {
            let before = w.clone();
            assert_eq!(preview(&w, recipe), 3);
            assert_eq!(craft(&mut w, recipe), 3);
            assert_eq!(w, before);
        }
        assert!(w.pockets.insert(Item::Twig, 50));
        assert!(w.pockets.insert(Item::Stone, 10));
        assert!(w.pockets.insert(Item::Wood, 10));
        for recipe in [3, 7, 9, 11, 17, 19] {
            let before = w.clone();
            assert_eq!(preview(&w, recipe), 1);
            assert_eq!(w, before);
            assert_eq!(craft(&mut w, recipe), 1);
            let after = w.clone();
            assert_eq!(preview(&w, recipe), 2);
            assert_eq!(craft(&mut w, recipe), 2);
            assert_eq!(w, after);
        }
    }
}
