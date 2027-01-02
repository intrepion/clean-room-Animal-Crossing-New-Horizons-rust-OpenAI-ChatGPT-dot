//! A bounded local mailbox. One original postcard on each adopted island day;
//! absent days never fabricate deliveries, and no letter changes coins or items.
use super::{Action, World, calendar::CivilTime, mix};
pub const CAPACITY: usize = 7;
pub(super) const RECORD_BYTES: usize = CAPACITY * 5;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Postcard {
    pub day: u32,
    pub kind: u8,
    pub read: bool,
}
fn note_index(seed: u32, day: u32) -> u8 {
    (mix(seed ^ day ^ 0x519b_72ad) % 6) as u8
}
/// Original postcards, stored once as stable IDs, never copied from a reference game.
/// Text is resolved from this catalog on every platform.
const TEXTS: [&str; 12] = [
    "I found a shell shaped like a little ear. The tide does all the sculpting for free!",
    "The cedars make an awful racket on windy mornings. I like to listen from the kitchen.",
    "If you plant something today, leave it a little room. Gardens are better when they can grow.",
    "I sat by the water before breakfast. It was nice to have absolutely nothing to do.",
    "My garden notebook has more dirt than writing in it. At least the plants seem happy.",
    "There is no rush to make the island perfect. Find one thing you enjoy doing today.",
    "I took my sketchbook to the beach. The light changed before I finished the first line.",
    "I tried drawing a cedarwing. The wings looked like tiny polished buttons.",
    "I made a bookmark from a twig. It is a terrible bookmark, but I am rather fond of it.",
    "The dawnbells look like little lanterns when the sun comes through them.",
    "I have been finding new places to sit. The good spots are usually the ones you nearly walk past.",
    "I am glad we live on the same island. Stop by when you feel like a chat.",
];
pub fn postcard_text(kind: u32) -> Option<&'static str> {
    TEXTS.get(kind.checked_sub(1)? as usize).copied()
}
pub fn postcard_sender(kind: u32) -> Option<&'static str> {
    postcard_text(kind).map(|_| {
        if kind < 7 {
            "Alder Finch"
        } else {
            "Mira Sedge"
        }
    })
}
impl World {
    pub(super) fn begin_mail_day(&mut self) {
        let day = self.daily_key;
        self.mail.copy_within(..CAPACITY - 1, 1);
        let variant = note_index(self.seed, day);
        let sender = if self.mira_site != 0 && mix(self.seed ^ day) & 1 != 0 {
            7
        } else {
            1
        };
        self.mail[0] = Postcard {
            day,
            kind: sender + variant,
            read: false,
        };
    }
    pub fn postcard(&self, index: usize) -> Option<Postcard> {
        self.mail.get(index).copied().filter(|card| card.day != 0)
    }
    pub fn unread_mail(&self) -> u32 {
        self.mail
            .iter()
            .filter(|card| card.day != 0 && !card.read)
            .count() as u32
    }
    pub fn at_mailbox(&self) -> bool {
        self.interact() == Action::House
    }
    /// 1 marked read, 2 not at the cottage counter, 3 stale/missing, 4 already read.
    pub fn read_postcard(&mut self, day: u32, kind: u32) -> u32 {
        if !self.at_mailbox() {
            return 2;
        }
        let Some(card) = self
            .mail
            .iter_mut()
            .find(|card| card.day != 0 && card.day == day && u32::from(card.kind) == kind)
        else {
            return 3;
        };
        if card.read {
            return 4;
        }
        card.read = true;
        1
    }
    pub(super) fn encode_mail(&self) -> [u8; RECORD_BYTES] {
        let mut bytes = [0; RECORD_BYTES];
        for (i, card) in self.mail.iter().enumerate() {
            let start = i * 5;
            bytes[start..start + 4].copy_from_slice(&card.day.to_le_bytes());
            bytes[start + 4] = card.kind | (u8::from(card.read) << 7);
        }
        bytes
    }
    pub(super) fn decode_mail(&mut self, bytes: [u8; RECORD_BYTES]) -> bool {
        let mut mail = [Postcard::default(); CAPACITY];
        let mut previous = u32::MAX;
        for (i, card) in mail.iter_mut().enumerate() {
            let start = i * 5;
            let day = u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
            let packed = bytes[start + 4];
            if day == 0 {
                if packed != 0 {
                    return false;
                }
                previous = 0;
                continue;
            }
            let kind = packed & 127;
            if day >= previous
                || day > self.daily_key
                || !CivilTime::valid_day_key(day)
                || !(1..=12).contains(&kind)
                || (kind >= 7 && self.mira_site == 0)
                || (kind - 1) % 6 != note_index(self.seed, day)
            {
                return false;
            }
            *card = Postcard {
                day,
                kind,
                read: packed & 128 != 0,
            };
            previous = day;
        }
        self.mail = mail;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn t(d: u32, h: u32, m: u32) -> CivilTime {
        CivilTime::new(2027, 1, d, h, m).unwrap()
    }
    fn at_counter(w: &mut World) {
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
    }
    #[test]
    fn postcard_catalog_is_complete_unique_and_portable_ascii() {
        assert_eq!(postcard_text(0), None);
        assert_eq!(postcard_text(13), None);
        assert_eq!(postcard_sender(0), None);
        let mut unique = std::collections::HashSet::new();
        for kind in 1..=12 {
            let text = postcard_text(kind).unwrap();
            assert!(text.is_ascii());
            assert!(text.len() <= 128);
            assert!(unique.insert(text));
            assert_eq!(
                postcard_sender(kind),
                Some(if kind < 7 {
                    "Alder Finch"
                } else {
                    "Mira Sedge"
                })
            );
        }
    }
    #[test]
    fn seven_postcards_deliver_only_on_forward_adopted_days_and_read_once() {
        let mut w = World::new(42);
        assert_eq!(w.unread_mail(), 0);
        assert_eq!(w.postcard(0), None);
        assert_eq!(w.postcard(7), None);
        assert!(w.refresh_day(t(1, 5, 0)));
        let first = w.postcard(0).unwrap();
        assert_eq!(first.day, 20270101);
        assert!(!first.read);
        assert!((1..=6).contains(&first.kind));
        assert_eq!(w.read_postcard(first.day, first.kind.into()), 2);
        at_counter(&mut w);
        let before = w.balance();
        assert_eq!(w.read_postcard(first.day, 999), 3);
        assert_eq!(w.read_postcard(first.day, first.kind.into()), 1);
        assert_eq!(w.read_postcard(first.day, first.kind.into()), 4);
        assert_eq!(w.unread_mail(), 0);
        assert_eq!(w.balance(), before);
        assert!(!w.refresh_day(t(2, 4, 59)));
        assert_eq!(w.postcard(0).unwrap().day, 20270101);
        assert!(w.refresh_day(t(4, 5, 0)));
        assert_eq!(w.postcard(0).unwrap().day, 20270104);
        assert_eq!(w.postcard(1).unwrap().day, 20270101);
        assert_eq!(w.postcard(2), None);
        for d in 5..=11 {
            assert!(w.refresh_day(t(d, 5, 0)));
        }
        assert_eq!(w.unread_mail(), 7);
        assert_eq!(w.postcard(6).unwrap().day, 20270105);
        assert!(!w.refresh_day(t(10, 23, 0)));
        assert_eq!(w.read_postcard(first.day, first.kind.into()), 3);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
    }
    #[test]
    fn invited_mira_can_send_original_letter_and_archive_validation_is_strict() {
        let mut w = World::new(42);
        // Select a legal invited resident site using the original invitation rule.
        at_counter(&mut w);
        w.sold_shells = 13;
        w.shells_gathered = 13;
        w.cottage_expanded = true;
        assert_eq!(w.invite_mira(), 1);
        for d in 1..=7 {
            w.refresh_day(t(d, 5, 0));
        }
        assert!(w.mail.iter().any(|c| c.kind >= 7));
        assert!(w.mail.iter().any(|c| c.kind <= 6));
        let bytes = w.encode_mail();
        assert!(w.decode_mail(bytes));
        assert_eq!(w.encode_mail(), bytes);
        let mut bad = bytes;
        bad[5..9].copy_from_slice(&bytes[..4]);
        assert!(!w.decode_mail(bad));
        bad = bytes;
        bad[..4].copy_from_slice(&20270108u32.to_le_bytes());
        assert!(!w.decode_mail(bad));
        bad = bytes;
        bad[4] = 0;
        assert!(!w.decode_mail(bad));
        bad = bytes;
        bad[4] = 13;
        assert!(!w.decode_mail(bad));
        bad = bytes;
        bad[4] = bytes[4] % 6 + 1;
        assert!(!w.decode_mail(bad));
        bad = bytes;
        bad[..4].copy_from_slice(&20270100u32.to_le_bytes());
        assert!(!w.decode_mail(bad));
        let mira = w.mail.iter().position(|c| c.kind >= 7).unwrap();
        w.mira_site = 0;
        assert!(!w.decode_mail(bytes));
        assert!(mira < CAPACITY);
        let mut empty = [0; RECORD_BYTES];
        empty[4] = 128;
        assert!(!w.decode_mail(empty));
        empty = [0; RECORD_BYTES];
        empty[5..10].copy_from_slice(&bytes[..5]);
        assert!(!w.decode_mail(empty));
        assert!(w.decode_mail([0; RECORD_BYTES]));
    }
}
