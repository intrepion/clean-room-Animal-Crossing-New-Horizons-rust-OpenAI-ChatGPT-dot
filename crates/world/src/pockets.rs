//! Compact, bounded pockets using stable item ordering and per-kind stacks.
pub const SLOTS: usize = 20;
pub const STACK_LIMIT: u16 = 10;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Item {
    Shell = 1,
    Twig = 2,
    Rod = 3,
    Fish = 4,
    Moonstripe = 5,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pockets {
    shells: u16,
    twigs: u16,
    rod: bool,
    fish: u16,
    moonstripe: u16,
}
impl Pockets {
    /// The loader validates all collected tiles. The 180-cell sand annulus
    /// plus five starter twigs occupy at most 19 compact stacks.
    pub(super) fn from_validated_harvest(
        shells: u16,
        twigs: u16,
        rod: bool,
        fish: u16,
        moonstripe: u16,
    ) -> Option<Self> {
        let p = Self {
            shells,
            twigs,
            rod,
            fish,
            moonstripe,
        };
        (p.used() <= SLOTS).then_some(p)
    }
    pub fn count(&self) -> u16 {
        self.shells
    }
    pub fn twigs(&self) -> u16 {
        self.twigs
    }
    pub fn total(&self) -> u16 {
        self.shells + self.twigs + u16::from(self.rod) + self.fish + self.moonstripe
    }
    pub fn fish(&self) -> u16 {
        self.fish
    }
    pub fn moonstripe(&self) -> u16 {
        self.moonstripe
    }
    fn used(&self) -> usize {
        usize::from(self.shells.div_ceil(STACK_LIMIT))
            + usize::from(self.twigs.div_ceil(STACK_LIMIT))
            + usize::from(self.rod)
            + usize::from(self.fish)
            + usize::from(self.moonstripe)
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
        } else {
            let after_twigs = twig_index - usize::from(self.twigs.div_ceil(STACK_LIMIT));
            if self.rod && after_twigs == 0 {
                Some((Item::Rod, 1))
            } else if after_twigs - usize::from(self.rod) < usize::from(self.fish) {
                Some((Item::Fish, 1))
            } else if after_twigs - usize::from(self.rod) - usize::from(self.fish)
                < usize::from(self.moonstripe)
            {
                Some((Item::Moonstripe, 1))
            } else {
                None
            }
        }
    }
    pub(super) fn remove_shell(&mut self) -> bool {
        if self.shells == 0 {
            return false;
        }
        self.shells -= 1;
        true
    }
    pub(super) fn remove_fish(&mut self) {
        self.fish -= 1;
    }
    pub(super) fn remove_moonstripe(&mut self) {
        self.moonstripe -= 1;
    }
    pub fn insert_shells(&mut self, count: u16) -> bool {
        self.insert(Item::Shell, count)
    }
    pub fn insert(&mut self, item: Item, count: u16) -> bool {
        let (base, other) = match item {
            Item::Shell => (self.shells, self.twigs),
            Item::Twig => (self.twigs, self.shells),
            Item::Rod => return false,
            Item::Fish | Item::Moonstripe => {
                if usize::from(count) + self.used() > SLOTS {
                    return false;
                }
                if item == Item::Fish {
                    self.fish += count;
                } else {
                    self.moonstripe += count;
                }
                return true;
            }
        };
        let Some(next) = base.checked_add(count) else {
            return false;
        };
        if usize::from(next.div_ceil(STACK_LIMIT))
            + usize::from(other.div_ceil(STACK_LIMIT))
            + usize::from(self.rod)
            + usize::from(self.fish)
            + usize::from(self.moonstripe)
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
    #[test]
    fn fish_take_single_slots_and_do_not_overfill() {
        let mut p = Pockets::default();
        assert!(p.insert(Item::Fish, 2));
        assert_eq!(p.fish(), 2);
        assert_eq!(p.slot(0), Some((Item::Fish, 1)));
        assert_eq!(p.slot(1), Some((Item::Fish, 1)));
        assert_eq!(p.slot(2), None);
        assert!(p.insert(Item::Shell, 180));
        assert!(!p.insert(Item::Fish, 1));
        assert!(!p.insert(Item::Twig, 1));
        assert_eq!(p.total(), 182);
    }
}
