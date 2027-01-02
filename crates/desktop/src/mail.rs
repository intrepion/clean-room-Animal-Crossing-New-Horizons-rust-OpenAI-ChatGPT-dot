//! Read the original island post at the cottage counter; selection is a frozen identity.
use driftwillow_world::{
    World,
    mail::{CAPACITY, Postcard, postcard_sender, postcard_text},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MailPanel {
    cards: [Option<Postcard>; CAPACITY],
    selected: Option<usize>,
    at_counter: bool,
    unread: u32,
}
impl MailPanel {
    pub fn new(w: &World, day: u32, kind: u32) -> Self {
        let cards = std::array::from_fn(|i| w.postcard(i));
        let selected = cards
            .iter()
            .position(|c| c.is_some_and(|c| c.day == day && u32::from(c.kind) == kind));
        Self {
            cards,
            selected,
            at_counter: w.at_mailbox(),
            unread: w.unread_mail(),
        }
    }
    pub fn newest(w: &World) -> (u32, u32) {
        w.postcard(0).map_or((0, 0), |c| (c.day, u32::from(c.kind)))
    }
    pub fn moved(self, delta: i32) -> (u32, u32) {
        let count = self.cards.iter().flatten().count();
        if count == 0 {
            return (0, 0);
        }
        let i = self
            .selected
            .map_or(0, |i| (i as i32 + delta).rem_euclid(count as i32) as usize);
        self.cards[i].map_or((0, 0), |c| (c.day, u32::from(c.kind)))
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "ISLAND MAIL - F4 OR ESC CLOSE".into(),
            format!("{} UNREAD", self.unread),
        ];
        if !self.at_counter {
            lines.push("FACE THE COTTAGE COUNTER".into());
            return lines;
        }
        let Some(i) = self.selected else {
            lines.push(if self.cards[0].is_none() {
                "NO POSTCARDS YET".into()
            } else {
                "MAIL CHANGED - TAB REVIEW".into()
            });
            return lines;
        };
        let card = self.cards[i].unwrap();
        let sender = postcard_sender(card.kind.into()).unwrap_or("Unknown");
        lines.push(format!(
            "{}  {}  {}",
            sender.to_ascii_uppercase(),
            card.day,
            if card.read { "READ" } else { "NEW" }
        ));
        let text = postcard_text(card.kind.into())
            .unwrap_or("")
            .to_ascii_uppercase();
        let mut line = String::new();
        for word in text.split_whitespace() {
            if !line.is_empty() && line.len() + word.len() + 1 > 36 {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
        lines.push(format!(
            "{} / {}   ARROWS SELECT",
            i + 1,
            self.cards.iter().flatten().count()
        ));
        lines.push(
            if card.read {
                "ALREADY READ"
            } else {
                "ENTER MARK READ"
            }
            .into(),
        );
        lines
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::calendar::CivilTime;
    #[test]
    fn mail_panel_preview_wraps_text_and_moves_by_exact_letter_identity() {
        let mut w = World::new(42);
        let p = MailPanel::new(&w, 0, 0);
        assert_eq!(p.moved(1), (0, 0));
        assert!(p.lines().iter().any(|l| l.contains("FACE THE COTTAGE")));
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(
            MailPanel::new(&w, 0, 0)
                .lines()
                .iter()
                .any(|l| l == "NO POSTCARDS YET")
        );
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        let a = MailPanel::newest(&w);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        let b = MailPanel::newest(&w);
        let p = MailPanel::new(&w, a.0, a.1);
        assert_eq!(p.moved(-1), b);
        let lines = p.lines();
        assert!(lines.iter().any(|l| l.contains("ALDER FINCH")));
        assert!(lines.iter().all(|l| l.len() <= 40));
        assert!(lines.iter().any(|l| l == "ENTER MARK READ"));
        assert_eq!(w.read_postcard(a.0, a.1), 1);
        assert!(
            MailPanel::new(&w, a.0, a.1)
                .lines()
                .iter()
                .any(|l| l == "ALREADY READ")
        );
        let missing = MailPanel::new(&w, 0, 0);
        assert_eq!(missing.moved(1), b);
        assert!(missing.lines().iter().any(|l| l.contains("TAB REVIEW")));
    }
}
