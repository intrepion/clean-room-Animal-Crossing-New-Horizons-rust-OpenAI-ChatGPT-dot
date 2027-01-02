//! Original weekly market panel. The quote is a frozen review, not a live order.
use driftwillow_world::{
    World,
    calendar::CivilTime,
    market::{Review, Side},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketPanel {
    pub review: Option<Review>,
    pub count: u32,
    pub feedback: u32,
    held: u32,
    spoiled: u32,
    stale: bool,
}
impl MarketPanel {
    pub fn new(
        w: &World,
        time: CivilTime,
        review: Option<Review>,
        count: u32,
        feedback: u32,
    ) -> Self {
        Self {
            review,
            count,
            feedback,
            held: w.market_held(),
            spoiled: w.market_spoiled(),
            stale: review != w.market_review(time),
        }
    }
    pub fn amount(review: Option<Review>, count: u32, delta: i32) -> u32 {
        (count as i64 + i64::from(delta)).clamp(1, i64::from(review.map_or(1, |r| r.limit.max(1))))
            as u32
    }
    pub fn lines(self) -> Vec<String> {
        let mut lines = vec![
            "SALTROOT MARKET - N OR ESC CLOSE".into(),
            format!("BASKETS {}  SPOILED {}", self.held, self.spoiled),
            "SUN 05-12 BUY  MON-SAT 08-22 SELL".into(),
            "NEW PRICE AT NOON  SPOILS SUN 05".into(),
        ];
        if let Some(r) = self.review {
            let mode = match r.quote.side {
                Side::Buy => "BUY",
                Side::Sell => "SELL",
            };
            lines.push(format!(
                "{mode} {} COINS EACH   LIMIT {}",
                r.quote.price, r.limit
            ));
            lines.push(format!(
                "{} BASKETS  TOTAL {}",
                self.count,
                u64::from(self.count) * u64::from(r.quote.price)
            ));
            lines.push(format!("BALANCE {}", r.balance));
        } else {
            lines.push("NO ACTIVE REVIEW - TAB REVIEW".into());
        }
        lines.push(
            match self.feedback {
                1 => "TRADE COMPLETE - TAB REVIEW AGAIN",
                2 => "INVALID QUANTITY",
                3 => "QUOTE CHANGED - TAB REVIEW",
                4 => "MARKET UNAVAILABLE",
                _ => {
                    if self.stale {
                        "QUOTE CHANGED - TAB REVIEW"
                    } else {
                        "ENTER CONFIRM  TAB REVIEW"
                    }
                }
            }
            .into(),
        );
        lines.push("ARROWS QUANTITY  PAGE UP/DOWN FIVE".into());
        lines
    }
}
