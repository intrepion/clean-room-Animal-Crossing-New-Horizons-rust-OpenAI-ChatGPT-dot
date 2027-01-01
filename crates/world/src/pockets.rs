//! Bounded compact pockets. The only collectible at this checkpoint is a shell.
pub const SLOTS: usize = 20;
pub const STACK_LIMIT: u16 = 10;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pockets {
    shells: u16,
}
impl Pockets {
    /// Save loader validates each bit against the sand annulus (180 cells).
    pub(super) fn from_validated_harvest(shells: u16) -> Self {
        Self { shells }
    }
    pub fn count(&self) -> u16 {
        self.shells
    }
    pub fn stack(&self, index: usize) -> u16 {
        if index >= SLOTS {
            return 0;
        }
        self.shells
            .saturating_sub(index as u16 * STACK_LIMIT)
            .min(STACK_LIMIT)
    }
    pub fn insert_shells(&mut self, count: u16) -> bool {
        if count > SLOTS as u16 * STACK_LIMIT - self.shells {
            return false;
        }
        self.shells += count;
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
    }
}
