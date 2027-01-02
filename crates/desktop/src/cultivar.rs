//! Original seed strain selection, using authoritative shared discovery bits.
use driftwillow_world::World;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CultivarPanel {
    pub cursor: usize,
    pub mask: u32,
}
impl CultivarPanel {
    pub fn can_open(w: &World) -> bool {
        w.context_hint() == 8 && w.daily_key() != 0
    }
    pub fn new(w: &World, cursor: usize) -> Self {
        Self {
            cursor: cursor.min(3),
            mask: w.cultivar_mask(),
        }
    }
    pub fn moved(self, delta: i32) -> usize {
        (self.cursor as i32 + delta).rem_euclid(4) as usize
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "DAWNBELL SEEDS - L OR ESC CLOSE".into(),
            "WATER CORAL AND CREAM NEAR EMPTY BED".into(),
            "HYBRIDS UNLOCK WHEN BLOOMING".into(),
        ];
        for (i, name) in ["CORAL", "CREAM", "VIOLET", "SEAGLASS"]
            .into_iter()
            .enumerate()
        {
            lines.push(format!(
                "{} {name:12} {}",
                if i == self.cursor { ">" } else { " " },
                if self.mask & (1 << i) != 0 {
                    "READY"
                } else {
                    "DISCOVER"
                }
            ));
        }
        lines.push("UP/DOWN SELECT  ENTER PLANT".into());
        lines
    }
    pub fn activate(w: &mut World, cursor: usize) -> u32 {
        u32::try_from(cursor).map_or(4, |id| w.plant_cultivar(id))
    }
}
