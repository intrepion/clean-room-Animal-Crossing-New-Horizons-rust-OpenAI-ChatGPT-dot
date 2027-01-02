//! Original explorer appearance. No gameplay outcome depends on these choices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Appearance {
    pub skin: u8,
    pub hair: u8,
    pub eyes: u8,
    pub style: u8,
}
pub const SKIN_TONES: [u32; 5] = [0xE6B997, 0xF1D5BE, 0xC88E63, 0x9C674C, 0x634135];
pub const HAIR_COLORS: [u32; 5] = [0x664A41, 0x2F3037, 0xC2874D, 0xA84139, 0xD3C9B4];
pub const EYE_COLORS: [u32; 3] = [0x423E36, 0x456F70, 0x775338];
pub const SKIN_NAMES: [&str; 5] = [
    "Warm peach",
    "Light cream",
    "Golden tan",
    "Deep amber",
    "Rich umber",
];
pub const HAIR_NAMES: [&str; 5] = ["Chestnut", "Midnight", "Honey", "Copper", "Silver"];
pub const EYE_NAMES: [&str; 3] = ["Dark brown", "Sea green", "Hazel"];
pub const STYLE_NAMES: [&str; 4] = ["Soft crop", "Side part", "Round waves", "Short bun"];
impl Appearance {
    pub fn encode(self) -> Option<u16> {
        if usize::from(self.skin) >= SKIN_TONES.len()
            || usize::from(self.hair) >= HAIR_COLORS.len()
            || usize::from(self.eyes) >= EYE_COLORS.len()
            || usize::from(self.style) >= STYLE_NAMES.len()
        {
            return None;
        }
        Some(
            u16::from(self.skin)
                | (u16::from(self.hair) << 3)
                | (u16::from(self.eyes) << 6)
                | (u16::from(self.style) << 8),
        )
    }
    pub fn decode(word: u16) -> Option<Self> {
        if word & !1023 != 0 {
            return None;
        }
        let value = Self {
            skin: (word & 7) as u8,
            hair: ((word >> 3) & 7) as u8,
            eyes: ((word >> 6) & 3) as u8,
            style: ((word >> 8) & 3) as u8,
        };
        value.encode().map(|_| value)
    }
    pub fn palette(self) -> [u32; 3] {
        [
            SKIN_TONES[usize::from(self.skin.min(4))],
            HAIR_COLORS[usize::from(self.hair.min(4))],
            EYE_COLORS[usize::from(self.eyes.min(2))],
        ]
    }
}
pub fn option_name(group: u32, index: u32) -> Option<&'static str> {
    let names: &[&str] = match group {
        0 => &SKIN_NAMES,
        1 => &HAIR_NAMES,
        2 => &EYE_NAMES,
        3 => &STYLE_NAMES,
        _ => return None,
    };
    names.get(index as usize).copied()
}
impl super::World {
    pub fn appearance_code(&self) -> u16 {
        self.appearance
    }
    pub fn appearance(&self) -> Appearance {
        Appearance::decode(self.appearance).unwrap_or_default()
    }
    pub fn appearance_available(&self) -> bool {
        self.room().is_some() || self.interact() == super::Action::House
    }
    /// 1 changed, 2 not at home, 3 invalid, 4 stale, 5 already selected.
    pub fn change_appearance(&mut self, expected: u32, desired: u32) -> u32 {
        if !self.appearance_available() {
            return 2;
        }
        let Ok(code) = u16::try_from(desired) else {
            return 3;
        };
        if Appearance::decode(code).is_none() {
            return 3;
        }
        if expected != u32::from(self.appearance) {
            return 4;
        }
        if code == self.appearance {
            return 5;
        }
        self.appearance = code;
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_appearance_changes_only_cosmetics_and_survives_save() {
        let mut w = super::super::World::new(42);
        let initial = w.save_hex();
        assert_eq!(w.appearance_code(), 0);
        assert_eq!(w.appearance(), Appearance::default());
        assert!(!w.appearance_available());
        assert_eq!(w.change_appearance(0, 1), 2);
        assert_eq!(w.save_hex(), initial);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.appearance_available());
        let before = w.save_hex();
        assert_eq!(w.change_appearance(0, u32::MAX), 3);
        assert_eq!(w.change_appearance(0, 1024), 3);
        assert_eq!(w.change_appearance(1, 2), 4);
        assert_eq!(w.change_appearance(0, 0), 5);
        assert_eq!(w.save_hex(), before);
        let choice = Appearance {
            skin: 4,
            hair: 2,
            eyes: 1,
            style: 3,
        };
        let code = choice.encode().unwrap();
        let coins = w.balance();
        let pockets = w.pockets;
        assert_eq!(w.change_appearance(0, u32::from(code)), 1);
        assert_eq!(w.appearance(), choice);
        assert_eq!(w.balance(), coins);
        assert_eq!(w.pockets, pockets);
        assert_eq!(w.wardrobe(), 0);
        assert_eq!(super::super::World::load(&w.save()).unwrap(), w);
        assert!(w.enter_cottage());
        assert!(w.appearance_available());
        assert_eq!(w.change_appearance(u32::from(code), 0), 1);
        assert_eq!(w.appearance(), Appearance::default());
    }
    #[test]
    fn every_original_appearance_has_unique_canonical_code_and_palette() {
        let mut count = 0;
        for code in 0..=1023 {
            if let Some(a) = Appearance::decode(code) {
                assert_eq!(a.encode(), Some(code));
                let [skin, hair, eyes] = a.palette();
                assert_eq!(skin, SKIN_TONES[a.skin as usize]);
                assert_eq!(hair, HAIR_COLORS[a.hair as usize]);
                assert_eq!(eyes, EYE_COLORS[a.eyes as usize]);
                count += 1;
            }
        }
        assert_eq!(count, 300);
        assert_eq!(Appearance::decode(1024), None);
        assert_eq!(Appearance::decode(u16::MAX), None);
        assert_eq!(
            Appearance {
                style: 4,
                ..Appearance::default()
            }
            .encode(),
            None
        );
        assert_eq!(
            Appearance {
                skin: 255,
                hair: 255,
                eyes: 255,
                style: 255
            }
            .palette(),
            [SKIN_TONES[4], HAIR_COLORS[4], EYE_COLORS[2]]
        );
        for (group, count) in [5, 5, 3, 4].into_iter().enumerate() {
            for index in 0..count {
                assert!(!option_name(group as u32, index).unwrap().is_empty());
            }
            assert_eq!(option_name(group as u32, count), None);
        }
        assert_eq!(option_name(4, 0), None);
    }
}
