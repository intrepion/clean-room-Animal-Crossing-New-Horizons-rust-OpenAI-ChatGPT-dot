//! Compact, bounded pockets using stable item ordering and per-kind stacks.
pub const SLOTS: usize = 20;
pub const STACK_LIMIT: u16 = 10;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Item {
    Shell = 1,
    Twig = 2,
    Rod = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pockets {
    shells: u16,
    twigs: u16,
    rod: bool,
}
impl Pockets {
    /// The loader validates all collected tiles. The 180-cell sand annulus
    /// plus five starter twigs occupy at most 19 compact stacks.
    pub(super) fn from_validated_harvest(shells: u16, twigs: u16, rod: bool) -> Self {
        Self { shells, twigs, rod }
    }
    pub fn count(&self) -> u16 {
        self.shells
    }
    pub fn twigs(&self) -> u16 {
        self.twigs
    }
    pub fn total(&self) -> u16 {
        self.shells + self.twigs + u16::from(self.rod)
    }
    pub fn has_rod(&self) -> bool {
        self.rod
    }
    pub(super) fn consume_twigs_for_rod(&mut self, cost: u16) {
        self.twigs -= cost;
        self.rod = true;
    }
    pub fn stack(&self, index: usize) -> u16 {
        self.slot(index).map_or(0, |(_, count)| count)
    }
    pub fn slot(&self, index: usize) -> Option<(Item, u16)> {
        if index >= SLOTS {
            return None;
        }
        let shells = self.shells.div_ceil(STACK_LIMIT) as usize;
        if index < shells {
            return Some((
                Item::Shell,
                self.shells
                    .saturating_sub(index as u16 * STACK_LIMIT)
                    .min(STACK_LIMIT),
            ));
        }
        let twig_index = index - shells;
        if twig_index < self.twigs.div_ceil(STACK_LIMIT) as usize {
            Some((
                Item::Twig,
                self.twigs
                    .saturating_sub(twig_index as u16 * STACK_LIMIT)
                    .min(STACK_LIMIT),
            ))
        } else if self.rod && twig_index == self.twigs.div_ceil(STACK_LIMIT) as usize {
            Some((Item::Rod, 1))
        } else {
            None
        }
    }
    pub fn insert_shells(&mut self, count: u16) -> bool {
        self.insert(Item::Shell, count)
    }
    pub fn insert(&mut self, item: Item, count: u16) -> bool {
        let (base, other) = match item {
            Item::Shell => (self.shells, self.twigs),
            Item::Twig => (self.twigs, self.shells),
            Item::Rod => return false,
        };
        let Some(next) = base.checked_add(count) else {
            return false;
        };
        if usize::from(next.div_ceil(STACK_LIMIT))
            + usize::from(other.div_ceil(STACK_LIMIT))
            + usize::from(self.rod)
            > SLOTS
        {
            return false;
        }
        if item == Item::Shell {
            self.shells = next;
        } else {
            self.twigs = next;
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacks_and_atomic_capacity() {
        let mut p = Pockets::default();
        assert_eq!(p.stack(SLOTS), 0);
        assert_eq!(p.stack(0), 0);
        assert!(p.insert_shells(14));
        assert_eq!((p.stack(0), p.stack(1), p.stack(2)), (10, 4, 0));
        assert!(!p.insert_shells(u16::MAX));
        assert_eq!(p.count(), 14);
        assert!(p.insert_shells(186));
        assert_eq!(p.stack(19), 10);
        assert!(!p.insert_shells(1));
        assert_eq!(p.count(), 200);
        assert!(!p.insert(Item::Twig, 1));
    }
    #[test]
    fn mixed_stacks() {
        let mut p = Pockets::default();
        assert!(p.insert(Item::Twig, 11));
        assert!(p.insert(Item::Shell, 7));
        assert_eq!(p.slot(0), Some((Item::Shell, 7)));
        assert_eq!(p.slot(1), Some((Item::Twig, 10)));
        assert_eq!(p.slot(2), Some((Item::Twig, 1)));
        assert_eq!(p.slot(3), None);
        assert_eq!(p.twigs(), 11);
        assert_eq!(p.total(), 18);
        assert!(p.insert(Item::Shell, 173));
        assert!(!p.insert(Item::Shell, 1));
        assert_eq!(p.total(), 191);
    }
    #[test]
    fn tool_slot_and_capacity() {
        let mut p = Pockets::default();
        assert!(!p.insert(Item::Rod, 1));
        assert!(p.insert(Item::Twig, 5));
        p.consume_twigs_for_rod(5);
        assert_eq!(p.slot(0), Some((Item::Rod, 1)));
        assert_eq!(p.slot(1), None);
        assert_eq!(p.total(), 1);
        assert!(p.has_rod());
        assert!(p.insert(Item::Shell, 190));
        assert!(!p.insert(Item::Shell, 1));
    }
}
