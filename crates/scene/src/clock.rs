//! Platform-independent clock observations. The OS supplies local civil time; the world owns progression.
use driftwillow_world::{
    World,
    calendar::{CivilTime, Season},
};
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Visual {
    pub sky: [f32; 3],
    pub ambient: f32,
    pub season: Season,
}
impl Visual {
    pub fn at(world: &World, time: CivilTime) -> Self {
        let phase = time.phase() as usize;
        let weather = world.weather(time) as usize;
        let sky = [
            [0.16, 0.24, 0.38],
            [0.96, 0.84, 0.75],
            [0.72, 0.87, 0.86],
            [0.90, 0.70, 0.60],
        ][phase];
        Self {
            sky,
            ambient: [0.60, 0.87, 1., 0.79][phase] * [1., 0.88, 0.74, 0.91][weather],
            season: time.season(),
        }
    }
}
#[derive(Default)]
pub struct Clock {
    prior: Option<Visual>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    pub visual: Visual,
    pub rebuild: bool,
    pub redraw: bool,
    pub save: bool,
}
impl Clock {
    pub fn observe(&mut self, world: &mut World, time: CivilTime) -> Observation {
        let visual = Visual::at(world, time);
        let day = world.refresh_day(time);
        let watered = world.rain_water(time) > 0;
        let save = day || watered;
        let season_changed = self.prior.is_none_or(|p| p.season != visual.season);
        let rebuild = save || season_changed;
        let redraw = rebuild || self.prior != Some(visual);
        self.prior = Some(visual);
        Observation {
            visual,
            rebuild,
            redraw,
            save,
        }
    }
    pub fn visual(&self) -> Option<Visual> {
        self.prior
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(month: u32, day: u32, hour: u32, minute: u32) -> CivilTime {
        CivilTime::new(2027, month, day, hour, minute).unwrap()
    }
    #[test]
    fn real_day_boundary_rollback_and_visual_change_are_independent() {
        let mut w = World::new(42);
        let mut clock = Clock::default();
        assert_eq!(clock.visual(), None);
        let first = clock.observe(&mut w, at(1, 2, 4, 59));
        assert_eq!(
            (first.save, first.rebuild, first.redraw),
            (true, true, true)
        );
        assert_eq!(w.daily_key(), 20270101);
        assert_eq!(clock.visual(), Some(first.visual));
        let repeat = clock.observe(&mut w, at(1, 2, 4, 59));
        assert_eq!(
            (repeat.save, repeat.rebuild, repeat.redraw),
            (false, false, false)
        );
        let dawn = clock.observe(&mut w, at(1, 2, 5, 0));
        assert_eq!((dawn.save, dawn.rebuild, dawn.redraw), (true, true, true));
        assert_eq!(w.daily_key(), 20270102);
        let day = clock.observe(&mut w, at(1, 2, 12, 0));
        assert_eq!((day.save, day.rebuild, day.redraw), (false, false, true));
        assert_ne!(day.visual, dawn.visual);
        let back = clock.observe(&mut w, at(1, 2, 4, 59));
        assert_eq!((back.save, back.rebuild, back.redraw), (false, false, true));
        assert_eq!(w.daily_key(), 20270102);
        let spring = clock.observe(&mut w, at(4, 1, 12, 0));
        assert_eq!(spring.visual.season, Season::Spring);
        assert!(spring.rebuild);
        let old = clock.observe(&mut w, at(1, 1, 12, 0));
        assert_eq!((old.save, old.rebuild, old.redraw), (false, true, true));
    }
    #[test]
    fn observed_rain_applies_to_real_plant_and_is_not_repeatable() {
        let mut w = World::new(42);
        let mut clock = Clock::default();
        let wet = at(6, 2, 6, 0);
        clock.observe(&mut w, wet);
        w.x = 15500;
        w.z = 16500;
        w.facing = (0, 1);
        assert_eq!(w.tend_garden(), 1);
        let change = clock.observe(&mut w, wet);
        assert_eq!(
            (change.save, change.rebuild, change.redraw),
            (true, true, true)
        );
        assert_eq!(w.garden_at(15, 17), 3);
        assert!(!clock.observe(&mut w, wet).save);
    }
}
