//! Source-owned net brace: only the press that armed a swing may release it.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Keyboard,
    Controller,
}
#[derive(Debug, Default)]
pub struct NetGesture {
    owner: Option<Source>,
}
impl NetGesture {
    pub fn press(&mut self, w: &mut World, source: Source) -> bool {
        if self.owner.is_some() || !w.begin_net_aim() {
            return false;
        }
        self.owner = Some(source);
        true
    }
    pub fn release(&mut self, w: &mut World, source: Source) -> Option<u32> {
        if self.owner != Some(source) {
            return None;
        }
        self.owner = None;
        Some(w.release_net_aim())
    }
    pub fn cancel(&mut self, w: &mut World) -> bool {
        let active = self.owner.take().is_some();
        w.cancel_net_aim();
        active
    }
    pub fn cancel_source(&mut self, w: &mut World, source: Source) -> bool {
        if self.owner == Some(source) {
            self.cancel(w)
        } else {
            false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::{calendar::CivilTime, crafting::Craft, pockets::Item};
    #[test]
    fn wrong_source_focus_cancel_and_duplicate_release_do_not_catch() {
        let mut w = World::new(42);
        let mut gesture = NetGesture::default();
        assert!(!gesture.press(&mut w, Source::Keyboard));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.pockets.insert(Item::Twig, 5));
        assert_eq!(w.craft_net(), Craft::Built);
        w.refresh_day(CivilTime::new(2027, 1, 1, 12, 0).unwrap());
        let (x, z) = (0..32)
            .flat_map(|x| (0..32).map(move |z| (x, z)))
            .find(|&(x, z)| w.insect_kind(x, z) == 1)
            .unwrap();
        w.x = x * 1000 + 500;
        w.z = z * 1000 - 250;
        w.facing = (0, 1);
        assert_eq!(w.toggle_net(), 1);
        assert!(gesture.press(&mut w, Source::Keyboard));
        assert!(w.net_aiming());
        assert!(!gesture.press(&mut w, Source::Controller));
        assert_eq!(gesture.release(&mut w, Source::Controller), None);
        assert!(!gesture.cancel_source(&mut w, Source::Controller));
        assert!(w.net_aiming());
        assert!(gesture.cancel(&mut w));
        assert!(!w.net_aiming());
        assert_eq!(gesture.release(&mut w, Source::Keyboard), None);
        assert_eq!(w.insects_caught(), 0);
        assert!(gesture.press(&mut w, Source::Controller));
        assert!(gesture.cancel_source(&mut w, Source::Controller));
        assert!(gesture.press(&mut w, Source::Controller));
        assert_eq!(gesture.release(&mut w, Source::Controller), Some(1));
        assert_eq!(w.insects_caught(), 1);
        assert_eq!(w.pockets.insects(), 1);
        assert_eq!(gesture.release(&mut w, Source::Controller), None);
        assert!(!gesture.cancel(&mut w));
    }
}
