//! Compact, bounded pockets using stable item ordering and per-kind stacks.
pub const SLOTS: usize = 20;
pub const EXPANDED_SLOTS: usize = 30;
pub const STACK_LIMIT: u16 = 10;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Item {
    Shell = 1,
    Twig = 2,
    Rod = 3,
    Fish = 4,
    Moonstripe = 5,
    DawnBell = 6,
    WateringCan = 7,
    Sunpear = 8,
    Shovel = 9,
    Fossil = 10,
    Net = 11,
    Cedarwing = 12,
    Ambermoth = 13,
    PottedSapling = 14,
    Bench = 15,
    Stone = 16,
    Axe = 17,
    Wood = 18,
    Lantern = 19,
    Copperwake = 20,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pockets {
    shells: u16,
    twigs: u16,
    expanded: bool,
    rod: bool,
    can: bool,
    shovel: bool,
    net: bool,
    fish: u16,
    moonstripe: u16,
    copperwake: u16,
    flowers: u16,
    fruit: u16,
    fossils: u16,
    insects: u16,
    moths: u16,
    potted_stage: u8,
    bench: bool,
    lantern: bool,
    stones: u16,
    axe: bool,
    wood: u16,
}
impl Pockets {
    /// The loader validates all collected tiles. The 180-cell sand annulus
    /// plus five starter twigs occupy at most 19 compact stacks.
    pub(super) fn from_validated_harvest(
        shells: u16,
        twigs: u16,
        tools: (bool, bool, bool, bool, bool, bool),
        fish: u16,
        moonstripe: u16,
        flowers: u16,
        fruit_fossils_insects: (u16, u16, u16, u16, u8, u16, u16),
    ) -> Option<Self> {
        let p = Self {
            shells,
            twigs,
            expanded: tools.5,
            rod: tools.0,
            can: tools.1,
            shovel: tools.2,
            net: tools.3,
            fish,
            moonstripe,
            copperwake: 0,
            flowers,
            fruit: fruit_fossils_insects.0,
            fossils: fruit_fossils_insects.1,
            insects: fruit_fossils_insects.2,
            moths: fruit_fossils_insects.3,
            potted_stage: fruit_fossils_insects.4,
            bench: false,
            lantern: false,
            stones: fruit_fossils_insects.5,
            axe: tools.4,
            wood: fruit_fossils_insects.6,
        };
        (p.used() <= p.capacity()).then_some(p)
    }
    pub fn capacity(&self) -> usize {
        if self.expanded { EXPANDED_SLOTS } else { SLOTS }
    }
    pub fn expanded(&self) -> bool {
        self.expanded
    }
    pub(super) fn expand(&mut self) {
        self.expanded = true;
    }
    pub fn count(&self) -> u16 {
        self.shells
    }
    pub fn twigs(&self) -> u16 {
        self.twigs
    }
    pub fn total(&self) -> u16 {
        self.shells
            + self.twigs
            + u16::from(self.rod)
            + u16::from(self.can)
            + u16::from(self.shovel)
            + u16::from(self.net)
            + self.fish
            + self.moonstripe
            + self.copperwake
            + self.flowers
            + self.fruit
            + self.fossils
            + self.insects
            + self.moths
            + u16::from(self.potted_stage != 0)
            + u16::from(self.bench)
            + u16::from(self.lantern)
            + self.stones
            + self.wood
            + u16::from(self.axe)
    }
    pub fn wood(&self) -> u16 {
        self.wood
    }
    pub fn has_axe(&self) -> bool {
        self.axe
    }
    pub(super) fn axe_proposal(&self, twigs: u16, stones: u16) -> Option<Self> {
        if self.axe {
            return None;
        }
        let mut p = *self;
        p.twigs = p.twigs.checked_sub(twigs)?;
        p.stones = p.stones.checked_sub(stones)?;
        p.axe = true;
        (p.used() <= p.capacity()).then_some(p)
    }
    pub fn stones(&self) -> u16 {
        self.stones
    }
    pub fn fish(&self) -> u16 {
        self.fish
    }
    pub fn copperwake(&self) -> u16 {
        self.copperwake
    }
    pub fn moonstripe(&self) -> u16 {
        self.moonstripe
    }
    pub fn flowers(&self) -> u16 {
        self.flowers
    }
    pub fn fossils(&self) -> u16 {
        self.fossils
    }
    pub(super) fn remove_fossil(&mut self) {
        self.fossils -= 1;
    }
    pub fn fruit(&self) -> u16 {
        self.fruit
    }
    pub fn used(&self) -> usize {
        usize::from(self.shells.div_ceil(STACK_LIMIT))
            + usize::from(self.twigs.div_ceil(STACK_LIMIT))
            + usize::from(self.rod)
            + usize::from(self.can)
            + usize::from(self.shovel)
            + usize::from(self.net)
            + usize::from(self.fish)
            + usize::from(self.moonstripe)
            + usize::from(self.copperwake)
            + usize::from(self.flowers.div_ceil(STACK_LIMIT))
            + usize::from(self.fruit.div_ceil(STACK_LIMIT))
            + usize::from(self.fossils)
            + usize::from(self.insects)
            + usize::from(self.moths)
            + usize::from(self.potted_stage != 0)
            + usize::from(self.bench)
            + usize::from(self.lantern)
            + usize::from(self.stones.div_ceil(STACK_LIMIT))
            + usize::from(self.wood.div_ceil(STACK_LIMIT))
            + usize::from(self.axe)
    }
    pub(super) fn lantern_proposal(&self, wood: u16, stone: u16) -> Option<Self> {
        let mut proposed = *self;
        proposed.wood = proposed.wood.checked_sub(wood)?;
        proposed.stones = proposed.stones.checked_sub(stone)?;
        proposed.store_lantern().then_some(proposed)
    }
    pub(super) fn store_lantern(&mut self) -> bool {
        if self.lantern || self.used() >= self.capacity() {
            return false;
        }
        self.lantern = true;
        true
    }
    pub(super) fn take_lantern(&mut self) {
        self.lantern = false;
    }
    pub(super) fn store_bench(&mut self) -> bool {
        if self.bench || self.used() >= self.capacity() {
            return false;
        }
        self.bench = true;
        true
    }
    pub(super) fn take_bench(&mut self) {
        self.bench = false;
    }
    pub fn has_rod(&self) -> bool {
        self.rod
    }
    pub fn has_can(&self) -> bool {
        self.can
    }
    pub fn has_net(&self) -> bool {
        self.net
    }
    pub fn potted_stage(&self) -> u8 {
        self.potted_stage
    }
    pub(super) fn store_sapling(&mut self, stage: u8) -> bool {
        if self.potted_stage != 0 || self.used() >= self.capacity() {
            return false;
        }
        self.potted_stage = stage;
        true
    }
    pub(super) fn take_sapling(&mut self) -> u8 {
        std::mem::take(&mut self.potted_stage)
    }
    pub fn moths(&self) -> u16 {
        self.moths
    }
    pub(super) fn remove_moth(&mut self) {
        self.moths -= 1;
    }
    pub fn insects(&self) -> u16 {
        self.insects
    }
    pub(super) fn remove_insect(&mut self) {
        self.insects -= 1;
    }
    pub fn has_shovel(&self) -> bool {
        self.shovel
    }
    pub(super) fn tool_proposal(&self, item: Item, cost: u16) -> Option<Self> {
        let mut proposed = *self;
        let flag = match item {
            Item::Rod => &mut proposed.rod,
            Item::WateringCan => &mut proposed.can,
            Item::Shovel => &mut proposed.shovel,
            Item::Net => &mut proposed.net,
            _ => return None,
        };
        if *flag {
            return None;
        }
        proposed.twigs = proposed.twigs.checked_sub(cost)?;
        *flag = true;
        (proposed.used() <= proposed.capacity()).then_some(proposed)
    }
    pub(super) fn rod_proposal(&self, cost: u16) -> Option<Self> {
        self.tool_proposal(Item::Rod, cost)
    }
    pub(super) fn consume_twigs_for_rod(&mut self, cost: u16) -> bool {
        let Some(proposed) = self.rod_proposal(cost) else {
            return false;
        };
        *self = proposed;
        true
    }
    pub fn stack(&self, index: usize) -> u16 {
        self.slot(index).map_or(0, |(_, count)| count)
    }
    pub fn slot(&self, index: usize) -> Option<(Item, u16)> {
        if index >= self.capacity() {
            return None;
        }
        let old_used = self.used() - usize::from(self.copperwake);
        if self.copperwake != 0 && index >= old_used && index < self.used() {
            return Some((Item::Copperwake, 1));
        }
        if self.lantern && index == old_used - 1 {
            return Some((Item::Lantern, 1));
        }
        if self.bench && index == old_used - usize::from(self.lantern) - 1 {
            return Some((Item::Bench, 1));
        }
        let stone_slots = usize::from(self.stones.div_ceil(STACK_LIMIT));
        let wood_end = old_used - usize::from(self.bench) - usize::from(self.lantern);
        let wood_start = wood_end - usize::from(self.wood.div_ceil(STACK_LIMIT));
        if (wood_start..wood_end).contains(&index) {
            return Some((
                Item::Wood,
                (self.wood - (index - wood_start) as u16 * STACK_LIMIT).min(STACK_LIMIT),
            ));
        }
        let stone_end = wood_start;
        let stone_start = stone_end - stone_slots;
        if (stone_start..stone_end).contains(&index) {
            return Some((
                Item::Stone,
                (self.stones - (index - stone_start) as u16 * STACK_LIMIT).min(STACK_LIMIT),
            ));
        }
        if self.axe && index == stone_start - 1 {
            return Some((Item::Axe, 1));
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
            } else if self.can && after_twigs == usize::from(self.rod) {
                Some((Item::WateringCan, 1))
            } else if self.shovel && after_twigs == usize::from(self.rod) + usize::from(self.can) {
                Some((Item::Shovel, 1))
            } else if self.net
                && after_twigs
                    == usize::from(self.rod) + usize::from(self.can) + usize::from(self.shovel)
            {
                Some((Item::Net, 1))
            } else if after_twigs
                - usize::from(self.rod)
                - usize::from(self.can)
                - usize::from(self.shovel)
                - usize::from(self.net)
                < usize::from(self.fish)
            {
                Some((Item::Fish, 1))
            } else if after_twigs
                - usize::from(self.rod)
                - usize::from(self.can)
                - usize::from(self.shovel)
                - usize::from(self.net)
                - usize::from(self.fish)
                < usize::from(self.moonstripe)
            {
                Some((Item::Moonstripe, 1))
            } else {
                let index = after_twigs
                    - usize::from(self.rod)
                    - usize::from(self.can)
                    - usize::from(self.shovel)
                    - usize::from(self.net)
                    - usize::from(self.fish)
                    - usize::from(self.moonstripe);
                if index < usize::from(self.flowers.div_ceil(STACK_LIMIT)) {
                    Some((
                        Item::DawnBell,
                        self.flowers
                            .saturating_sub(index as u16 * STACK_LIMIT)
                            .min(STACK_LIMIT),
                    ))
                } else {
                    let index = index - usize::from(self.flowers.div_ceil(STACK_LIMIT));
                    if index < usize::from(self.fruit.div_ceil(STACK_LIMIT)) {
                        Some((
                            Item::Sunpear,
                            self.fruit
                                .saturating_sub(index as u16 * STACK_LIMIT)
                                .min(STACK_LIMIT),
                        ))
                    } else if index - usize::from(self.fruit.div_ceil(STACK_LIMIT))
                        < usize::from(self.fossils)
                    {
                        Some((Item::Fossil, 1))
                    } else if index
                        - usize::from(self.fruit.div_ceil(STACK_LIMIT))
                        - usize::from(self.fossils)
                        < usize::from(self.insects)
                    {
                        Some((Item::Cedarwing, 1))
                    } else if index
                        - usize::from(self.fruit.div_ceil(STACK_LIMIT))
                        - usize::from(self.fossils)
                        - usize::from(self.insects)
                        < usize::from(self.moths)
                    {
                        Some((Item::Ambermoth, 1))
                    } else if self.potted_stage != 0
                        && index
                            - usize::from(self.fruit.div_ceil(STACK_LIMIT))
                            - usize::from(self.fossils)
                            - usize::from(self.insects)
                            - usize::from(self.moths)
                            == 0
                    {
                        Some((Item::PottedSapling, 1))
                    } else {
                        None
                    }
                }
            }
        }
    }
    pub(super) fn remove_material(&mut self, item: Item, amount: u16) -> bool {
        let held = match item {
            Item::Shell => &mut self.shells,
            Item::Twig => &mut self.twigs,
            Item::DawnBell => &mut self.flowers,
            Item::Sunpear => &mut self.fruit,
            Item::Fish => &mut self.fish,
            Item::Moonstripe => &mut self.moonstripe,
            Item::Copperwake => &mut self.copperwake,
            Item::Fossil => &mut self.fossils,
            Item::Cedarwing => &mut self.insects,
            Item::Ambermoth => &mut self.moths,
            Item::Stone => &mut self.stones,
            Item::Wood => &mut self.wood,
            _ => return false,
        };
        let Some(next) = held.checked_sub(amount) else {
            return false;
        };
        *held = next;
        true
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
    pub(super) fn remove_copperwake(&mut self) {
        self.copperwake -= 1;
    }
    pub(super) fn remove_moonstripe(&mut self) {
        self.moonstripe -= 1;
    }
    pub(super) fn remove_fruit(&mut self) -> bool {
        if self.fruit == 0 {
            return false;
        }
        self.fruit -= 1;
        true
    }
    pub(super) fn remove_flower(&mut self) {
        self.flowers -= 1;
    }
    pub fn insert_shells(&mut self, count: u16) -> bool {
        self.insert(Item::Shell, count)
    }
    pub fn insert(&mut self, item: Item, count: u16) -> bool {
        let mut proposed = *self;
        let field = match item {
            Item::Shell => &mut proposed.shells,
            Item::Twig => &mut proposed.twigs,
            Item::Stone => &mut proposed.stones,
            Item::Wood => &mut proposed.wood,
            Item::Fish => &mut proposed.fish,
            Item::Moonstripe => &mut proposed.moonstripe,
            Item::Copperwake => &mut proposed.copperwake,
            Item::DawnBell => &mut proposed.flowers,
            Item::Sunpear => &mut proposed.fruit,
            Item::Fossil => &mut proposed.fossils,
            Item::Cedarwing => &mut proposed.insects,
            Item::Ambermoth => &mut proposed.moths,
            Item::Rod
            | Item::WateringCan
            | Item::Shovel
            | Item::Net
            | Item::PottedSapling
            | Item::Bench
            | Item::Axe
            | Item::Lantern => {
                return false;
            }
        };
        let Some(next) = field.checked_add(count) else {
            return false;
        };
        *field = next;
        if proposed.used() > proposed.capacity() {
            return false;
        }
        *self = proposed;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removing_absent_fruit_is_atomic() {
        let mut p = Pockets::default();
        assert!(!p.remove_fruit());
        assert_eq!(p.fruit(), 0);
        assert!(p.insert(Item::Sunpear, 1));
        assert!(p.remove_fruit());
        assert_eq!(p.fruit(), 0);
    }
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

    #[test]
    fn flowers_stack_after_fish_and_capacity_is_atomic() {
        let mut p = Pockets::default();
        assert!(p.insert(Item::Fish, 1));
        assert!(p.insert(Item::Moonstripe, 1));
        assert!(p.insert(Item::DawnBell, 11));
        assert_eq!(p.slot(2), Some((Item::DawnBell, 10)));
        assert_eq!(p.slot(3), Some((Item::DawnBell, 1)));
        assert_eq!(p.flowers(), 11);
        assert_eq!(p.total(), 13);
        assert!(p.insert(Item::Shell, 160));
        assert!(!p.insert(Item::DawnBell, 10));
        assert_eq!(p.flowers(), 11);
        p.remove_flower();
        assert_eq!(p.flowers(), 10);
    }

    #[test]
    fn crafting_needs_final_slot_and_does_not_spend_on_failure() {
        let mut p = Pockets::default();
        assert!(!p.consume_twigs_for_rod(5));
        assert!(p.insert_shells(190));
        assert!(p.insert(Item::Twig, 6));
        let before = p;
        assert!(!p.consume_twigs_for_rod(5));
        assert_eq!(p, before);
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        p.remove_shell();
        assert!(p.consume_twigs_for_rod(5));
        assert_eq!(p.twigs(), 1);
        assert!(!p.consume_twigs_for_rod(1));
        assert_eq!(p.twigs(), 1);
    }

    #[test]
    fn watering_can_uses_one_slot_and_generic_proposal_rejects_non_tools() {
        let mut p = Pockets::default();
        assert!(!p.insert(Item::WateringCan, 1));
        assert!(p.tool_proposal(Item::Twig, 1).is_none());
        p.insert(Item::Twig, 8);
        p = p.tool_proposal(Item::WateringCan, 3).unwrap();
        assert!(p.has_can());
        assert_eq!(p.slot(1), Some((Item::WateringCan, 1)));
        assert!(p.consume_twigs_for_rod(5));
        assert_eq!(p.slot(0), Some((Item::Rod, 1)));
        assert_eq!(p.slot(1), Some((Item::WateringCan, 1)));
        assert_eq!(p.total(), 2);
        assert!(p.tool_proposal(Item::WateringCan, 3).is_none());
        assert!(p.insert(Item::Fish, 1));
        assert_eq!(p.slot(2), Some((Item::Fish, 1)));
    }

    #[test]
    fn potted_sapling_occupies_exactly_one_slot() {
        let mut p = Pockets::default();
        assert!(!p.insert(Item::PottedSapling, 1));
        assert!(p.store_sapling(2));
        assert!(!p.store_sapling(1));
        assert_eq!(p.potted_stage(), 2);
        assert_eq!(p.slot(0), Some((Item::PottedSapling, 1)));
        assert_eq!(p.slot(1), None);
        assert_eq!(p.total(), 1);
        assert_eq!(p.take_sapling(), 2);
        p.insert_shells(200);
        assert!(!p.store_sapling(3));
    }
    #[test]
    fn ambermoths_take_separate_slots_after_cedarwings() {
        let mut p = Pockets::default();
        p.insert(Item::Cedarwing, 1);
        p.insert(Item::Ambermoth, 2);
        assert_eq!(p.slot(0), Some((Item::Cedarwing, 1)));
        assert_eq!(p.slot(1), Some((Item::Ambermoth, 1)));
        assert_eq!(p.total(), 3);
        assert_eq!(p.slot(3), None);
        p.remove_moth();
        assert_eq!(p.moths(), 1);
    }
    #[test]
    fn net_and_insects_share_bounded_pockets() {
        let mut p = Pockets::default();
        assert!(!p.insert(Item::Net, 1));
        p.insert(Item::Twig, 5);
        p = p.tool_proposal(Item::Net, 5).unwrap();
        assert!(p.has_net());
        assert_eq!(p.slot(0), Some((Item::Net, 1)));
        p.insert(Item::Fossil, 1);
        p.insert(Item::Cedarwing, 2);
        assert_eq!(p.slot(2), Some((Item::Cedarwing, 1)));
        assert_eq!(p.slot(3), Some((Item::Cedarwing, 1)));
        assert_eq!(p.total(), 4);
        assert_eq!(p.slot(4), None);
        p.insert_shells(160);
        assert!(!p.insert(Item::Cedarwing, 1));
        p.remove_insect();
        assert_eq!(p.insects(), 1);
    }
    #[test]
    fn fossils_take_individual_slots_after_fruit() {
        let mut p = Pockets::default();
        assert!(p.insert(Item::Sunpear, 11));
        assert!(p.insert(Item::Fossil, 2));
        assert_eq!(p.slot(2), Some((Item::Fossil, 1)));
        assert_eq!(p.slot(3), Some((Item::Fossil, 1)));
        assert_eq!(p.slot(4), None);
        assert_eq!(p.total(), 13);
        assert!(p.insert(Item::Shell, 160));
        assert!(!p.insert(Item::Fossil, 1));
        p.remove_fossil();
        assert_eq!(p.fossils(), 1);
    }
    #[test]
    fn shovel_uses_one_slot_between_tools_and_fish() {
        let mut p = Pockets::default();
        assert!(!p.insert(Item::Shovel, 1));
        assert!(p.insert(Item::Twig, 4));
        p = p.tool_proposal(Item::Shovel, 4).unwrap();
        assert!(p.has_shovel());
        assert_eq!(p.slot(0), Some((Item::Shovel, 1)));
        assert!(p.insert(Item::Fish, 1));
        assert_eq!(p.slot(1), Some((Item::Fish, 1)));
        assert!(p.tool_proposal(Item::Shovel, 4).is_none());
        assert_eq!(p.total(), 2);
    }
    #[test]
    fn sunpear_stacks_share_the_same_capacity() {
        let mut p = Pockets::default();
        assert!(p.insert(Item::DawnBell, 1));
        assert!(p.insert(Item::Sunpear, 11));
        assert_eq!(p.slot(1), Some((Item::Sunpear, 10)));
        assert_eq!(p.slot(2), Some((Item::Sunpear, 1)));
        assert_eq!(p.fruit(), 11);
        assert_eq!(p.total(), 12);
        assert!(p.insert_shells(170));
        assert!(!p.insert(Item::Sunpear, 10));
    }
}
