//! Original weekly saltroot basket market, using only deterministic local civil time.
//! A quote is fictional island coins, never real money or an external market.
use super::{
    World,
    calendar::{CivilTime, day_ordinal},
};
pub const BUY_MIN: u32 = 85;
pub const BUY_MAX: u32 = 115;
pub const SELL_MIN: u32 = 35;
pub const SELL_MAX: u32 = 220;
pub const MAX_WEEKLY_BASKETS: u32 = 20;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Side {
    Buy = 1,
    Sell = 2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub week: u32,
    pub slot: u32,
    pub side: Side,
    pub price: u32,
}
/// Gregorian ordinal zero is Monday. Sunday starts each market week.
pub(super) fn week_for_day(day: u32) -> u32 {
    (day_ordinal(day) + 1) / 7
}
fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
fn buy_price(seed: u32, week: u32) -> u32 {
    BUY_MIN + mix(seed ^ week.wrapping_mul(0x9e3779b9)) % (BUY_MAX - BUY_MIN + 1)
}
fn resale_price(seed: u32, week: u32, half: u32) -> u32 {
    let h = mix(seed.rotate_left(13) ^ week.wrapping_mul(0x85ebca6b));
    let jitter = mix(h ^ half.wrapping_mul(0x27d4eb2d)) % 21;
    let peak = 3 + h % 6;
    // Four original weekly patterns, never a promise of profit.
    let base = match h % 4 {
        0 => 112 - 6 * half,
        1 => 50 + half * 12,
        2 => 200 - 25 * half.abs_diff(peak),
        _ => 70 + ((half * 37 + h % 90) % 90),
    };
    (base + jitter).clamp(SELL_MIN, SELL_MAX)
}
pub fn window(seed: u32, time: CivilTime) -> Option<Window> {
    let day = time.gameplay_day();
    if day == 0 {
        return None;
    }
    let ordinal = day_ordinal(day);
    let weekday = (ordinal + 1) % 7;
    let week = week_for_day(day);
    let minutes = time.minute_of_day();
    if weekday == 0 {
        if !(300..720).contains(&minutes) {
            return None;
        }
        return Some(Window {
            week,
            slot: ordinal * 2,
            side: Side::Buy,
            price: buy_price(seed, week),
        });
    }
    if !(480..1320).contains(&minutes) {
        return None;
    }
    let afternoon = u32::from(minutes >= 720);
    let half = (weekday - 1) * 2 + afternoon;
    Some(Window {
        week,
        slot: ordinal * 2 + afternoon,
        side: Side::Sell,
        price: resale_price(seed, week, half),
    })
}
/// A dedicated bounded market crate, separate from gatherable pocket items.
/// Lifetime conservation makes malformed save ledgers reject, not award extra coins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ledger {
    pub held: u8,
    pub weekly_bought: u8,
    pub week: u32,
    pub last_slot: u32,
    pub bought: u32,
    pub sold: u32,
    pub spoiled: u32,
    pub spent: u64,
    pub earned: u64,
}
pub(super) const LEDGER_BYTES: usize = 38;
impl Ledger {
    pub(super) fn advance(&mut self, day: u32) {
        if self.week != 0 && week_for_day(day) > self.week {
            self.spoiled += u32::from(self.held);
            self.held = 0;
            self.weekly_bought = 0;
            self.week = 0;
        }
    }
    pub(super) fn valid(self, day: u32) -> bool {
        if self.bought == 0 {
            return self == Self::default();
        }
        if day == 0 {
            return false;
        }
        let current = week_for_day(day);
        let ordinal = day_ordinal(day);
        if self.last_slot < 12
            || self.last_slot > ordinal * 2 + 1
            || self.bought > current * MAX_WEEKLY_BASKETS
        {
            return false;
        }
        if u64::from(self.sold) + u64::from(self.spoiled) + u64::from(self.held)
            != u64::from(self.bought)
        {
            return false;
        }
        if u32::from(self.weekly_bought) > MAX_WEEKLY_BASKETS
            || u32::from(self.weekly_bought) > self.bought
            || self.held > self.weekly_bought
        {
            return false;
        }
        let last_day = self.last_slot / 2;
        let last_week = (last_day + 1) / 7;
        if (last_day + 1).is_multiple_of(7) && self.last_slot % 2 == 1 {
            return false;
        }
        if self.week == 0 {
            if self.weekly_bought != 0 || last_week >= current {
                return false;
            }
        } else if self.week != current || last_week != current || self.weekly_bought == 0 {
            return false;
        }
        let paid = u64::from(self.bought);
        let sold = u64::from(self.sold);
        (paid * u64::from(BUY_MIN)..=paid * u64::from(BUY_MAX)).contains(&self.spent)
            && (sold * u64::from(SELL_MIN)..=sold * u64::from(SELL_MAX)).contains(&self.earned)
    }
    pub(super) fn encode(self) -> [u8; LEDGER_BYTES] {
        let mut out = [0u8; LEDGER_BYTES];
        out[0] = self.held;
        out[1] = self.weekly_bought;
        for (i, v) in [
            self.week,
            self.last_slot,
            self.bought,
            self.sold,
            self.spoiled,
        ]
        .into_iter()
        .enumerate()
        {
            out[2 + i * 4..6 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        out[22..30].copy_from_slice(&self.spent.to_le_bytes());
        out[30..38].copy_from_slice(&self.earned.to_le_bytes());
        out
    }
    pub(super) fn decode(bytes: &[u8; LEDGER_BYTES]) -> Self {
        let at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        Self {
            held: bytes[0],
            weekly_bought: bytes[1],
            week: at(2),
            last_slot: at(6),
            bought: at(10),
            sold: at(14),
            spoiled: at(18),
            spent: u64::from_le_bytes(bytes[22..30].try_into().unwrap()),
            earned: u64::from_le_bytes(bytes[30..38].try_into().unwrap()),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Review {
    pub quote: Window,
    pub held: u32,
    pub limit: u32,
    pub balance: u64,
}
/// Read-only lifetime market activity, including carried stock and spoiled baskets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarketHistory {
    pub bought: u32,
    pub sold: u32,
    pub spoiled: u32,
    pub spent: u64,
    pub earned: u64,
}
impl World {
    pub fn market_history(&self) -> MarketHistory {
        MarketHistory {
            bought: self.market.bought,
            sold: self.market.sold,
            spoiled: self.market.spoiled,
            spent: self.market.spent,
            earned: self.market.earned,
        }
    }
    /// Current quote is unavailable until the platform adopts the new gameplay day;
    /// backwards civil dates cannot replay an old quote.
    pub fn market_window(&self, time: CivilTime) -> Option<Window> {
        if self.daily_key != time.gameplay_day() {
            return None;
        }
        window(self.seed, time).filter(|q| q.slot >= self.market.last_slot)
    }
    pub fn market_held(&self) -> u32 {
        u32::from(self.market.held)
    }
    pub fn market_spoiled(&self) -> u32 {
        self.market.spoiled
    }
    pub fn market_review(&self, time: CivilTime) -> Option<Review> {
        if self.interact() != super::Action::House {
            return None;
        }
        let quote = self.market_window(time)?;
        let balance = self.balance();
        let held = self.market_held();
        let limit = match quote.side {
            Side::Buy => (MAX_WEEKLY_BASKETS - u32::from(self.market.weekly_bought))
                .min((balance / u64::from(quote.price)).min(u64::from(MAX_WEEKLY_BASKETS)) as u32),
            Side::Sell => held,
        };
        Some(Review {
            quote,
            held,
            limit,
            balance,
        })
    }
    /// 0 unavailable, 1 committed, 2 invalid quantity, 3 stale review.
    pub fn trade_market(
        &mut self,
        time: CivilTime,
        slot: u32,
        price: u32,
        held: u32,
        balance: u64,
        count: u32,
    ) -> u32 {
        let Some(review) = self.market_review(time) else {
            return 0;
        };
        if review.quote.slot != slot
            || review.quote.price != price
            || review.held != held
            || review.balance != balance
        {
            return 3;
        }
        if count == 0 || count > review.limit {
            return 2;
        }
        let mut next = self.market;
        next.last_slot = slot;
        let total = u64::from(count) * u64::from(price);
        match review.quote.side {
            Side::Buy => {
                next.week = review.quote.week;
                next.held += count as u8;
                next.weekly_bought += count as u8;
                next.bought += count;
                next.spent += total;
            }
            Side::Sell => {
                next.held -= count as u8;
                next.sold += count;
                next.earned += total;
            }
        }
        if !next.valid(self.daily_key) {
            return 2;
        }
        self.market = next;
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(day: u32, hour: u32, minute: u32) -> CivilTime {
        CivilTime::new(2027, 1, day, hour, minute).unwrap()
    }
    fn counter(w: &mut World) {
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
    }
    fn funded() -> World {
        let mut w = World::new(42);
        counter(&mut w);
        w.sold_shells = 100;
        w.shells_gathered = 100;
        w
    }
    fn trade(w: &mut World, t: CivilTime, n: u32) -> u32 {
        let r = w.market_review(t).unwrap();
        w.trade_market(t, r.quote.slot, r.quote.price, r.held, r.balance, n)
    }
    #[test]
    fn reviewed_market_buy_sell_expiry_conservation_and_empty_week() {
        let buy = at(3, 5, 0);
        let sell = at(4, 8, 0);
        let afternoon = at(4, 12, 0);
        let mut w = World::new(42);
        assert_eq!(w.market_review(buy), None);
        assert_eq!(w.trade_market(buy, 0, 0, 0, 0, 1), 0);
        counter(&mut w);
        assert!(w.refresh_day(buy));
        assert_eq!(w.market_review(buy).unwrap().limit, 0);
        assert_eq!(trade(&mut w, buy, 1), 2);
        let mut w = funded();
        assert!(w.refresh_day(buy));
        let r = w.market_review(buy).unwrap();
        let balance = w.balance();
        assert_eq!(r.limit, 20);
        assert_eq!(trade(&mut w, buy, 0), 2);
        assert_eq!(trade(&mut w, buy, 21), 2);
        for (slot, price, held, coins) in [
            (r.quote.slot + 1, r.quote.price, 0, balance),
            (r.quote.slot, r.quote.price + 1, 0, balance),
            (r.quote.slot, r.quote.price, 1, balance),
            (r.quote.slot, r.quote.price, 0, balance + 1),
        ] {
            assert_eq!(w.trade_market(buy, slot, price, held, coins, 1), 3);
        }
        assert_eq!(trade(&mut w, buy, 3), 1);
        assert_eq!(w.market_held(), 3);
        assert_eq!(w.balance(), balance - 3 * u64::from(r.quote.price));
        assert_eq!(
            w.trade_market(buy, r.quote.slot, r.quote.price, r.held, r.balance, 3),
            3
        );
        assert_eq!(trade(&mut w, buy, 17), 1);
        assert_eq!(w.market_review(buy).unwrap().limit, 0);
        let saved = w.save_hex();
        assert_eq!(World::load_hex(&saved), Ok(w.clone()));
        assert!(w.refresh_day(sell));
        let before = w.balance();
        let p = w.market_window(sell).unwrap().price;
        assert_eq!(trade(&mut w, sell, 7), 1);
        assert_eq!(w.balance(), before + 7 * u64::from(p));
        assert_eq!(w.market_held(), 13);
        let old = w.market_review(sell).unwrap();
        assert_eq!(
            w.trade_market(
                afternoon,
                old.quote.slot,
                old.quote.price,
                old.held,
                old.balance,
                1
            ),
            3
        );
        assert_eq!(trade(&mut w, afternoon, 2), 1);
        assert_eq!(w.market_window(sell), None);
        assert!(w.refresh_day(at(10, 5, 0)));
        assert_eq!(w.market_held(), 0);
        assert_eq!(w.market_spoiled(), 11);
        assert_eq!(w.market.bought, w.market.sold + w.market.spoiled);
        assert_eq!(World::load(&w.save()), Ok(w.clone()));
        assert_eq!(trade(&mut w, at(10, 5, 0), 1), 1);
        assert_eq!(w.market_held(), 1);
    }
    #[test]
    fn decoded_ledger_rejects_inconsistent_counts_prices_slots_and_weeks() {
        let buy = at(3, 5, 0);
        let sell = at(4, 8, 0);
        let mut w = funded();
        w.refresh_day(buy);
        assert_eq!(trade(&mut w, buy, 4), 1);
        w.refresh_day(sell);
        assert_eq!(trade(&mut w, sell, 1), 1);
        let l = w.market;
        let d = w.daily_key;
        assert!(l.valid(d));
        assert_eq!(Ledger::decode(&l.encode()), l);
        assert!(!l.valid(0));
        for bad in [
            Ledger { bought: 0, ..l },
            Ledger { last_slot: 1, ..l },
            Ledger {
                last_slot: u32::MAX,
                ..l
            },
            Ledger {
                bought: u32::MAX,
                ..l
            },
            Ledger { sold: 0, ..l },
            Ledger {
                weekly_bought: 21,
                ..l
            },
            Ledger {
                weekly_bought: 5,
                ..l
            },
            Ledger {
                weekly_bought: 2,
                ..l
            },
            Ledger {
                last_slot: window(42, buy).unwrap().slot + 1,
                ..l
            },
            Ledger { week: 0, ..l },
            Ledger {
                week: l.week + 1,
                ..l
            },
            Ledger {
                last_slot: window(42, buy).unwrap().slot - 2,
                ..l
            },
            Ledger {
                weekly_bought: 0,
                held: 0,
                sold: 4,
                ..l
            },
            Ledger { spent: 0, ..l },
            Ledger { earned: 0, ..l },
            Ledger {
                earned: u64::MAX,
                ..l
            },
        ] {
            assert!(!bad.valid(d), "{bad:?}");
        }
        // A ledger at its theoretical lifetime limit cannot accept another forged purchase.
        let mut at_limit = funded();
        at_limit.refresh_day(buy);
        let current = week_for_day(at_limit.daily_key);
        let n = current * MAX_WEEKLY_BASKETS;
        at_limit.market = Ledger {
            held: 0,
            weekly_bought: 1,
            week: current,
            last_slot: window(42, buy).unwrap().slot,
            bought: n,
            sold: n,
            spoiled: 0,
            spent: u64::from(n) * 100,
            earned: u64::from(n) * 101,
        };
        assert!(at_limit.market.valid(at_limit.daily_key));
        assert_eq!(trade(&mut at_limit, buy, 1), 2);
        // Expired reset must be in an actual later week, not the active week.
        let mut expired = l;
        expired.advance(at(10, 5, 0).gameplay_day());
        assert!(expired.valid(20270110));
        assert!(!expired.valid(d));
        assert!(
            !Ledger {
                held: 1,
                sold: expired.sold - 1,
                ..expired
            }
            .valid(20270110)
        );
    }
    #[test]
    fn weekly_windows_are_constant_until_the_next_half_day_and_same_week() {
        assert_eq!(window(42, CivilTime::new(1, 1, 1, 4, 59).unwrap()), None);
        assert_eq!(window(42, at(3, 4, 59)), None);
        let buy = window(42, at(3, 5, 0)).unwrap();
        assert_eq!(buy.side, Side::Buy);
        assert_eq!(window(42, at(3, 11, 59)), Some(buy));
        assert_eq!(window(42, at(3, 12, 0)), None);
        let mut quotes = Vec::new();
        for day in 4..=9 {
            assert_eq!(window(42, at(day, 7, 59)), None);
            let am = window(42, at(day, 8, 0)).unwrap();
            let pm = window(42, at(day, 12, 0)).unwrap();
            assert_eq!(am.week, buy.week);
            assert_eq!(pm.week, buy.week);
            assert_eq!(am.side, Side::Sell);
            assert_eq!(pm.side, Side::Sell);
            assert_eq!(pm.slot, am.slot + 1);
            assert_eq!(window(42, at(day, 11, 59)), Some(am));
            assert_eq!(window(42, at(day, 21, 59)), Some(pm));
            assert_eq!(window(42, at(day, 22, 0)), None);
            quotes.extend([am.price, pm.price]);
        }
        assert!(quotes.windows(2).any(|p| p[0] != p[1]));
        assert_eq!(window(42, at(10, 5, 0)).unwrap().week, buy.week + 1);
        let next = window(42, CivilTime::new(2028, 1, 2, 5, 0).unwrap()).unwrap();
        assert_eq!(next.side, Side::Buy);
        assert_eq!(week_for_day(20280102), week_for_day(20280101) + 1);
        assert_eq!(week_for_day(20240229), week_for_day(20240301));
    }
    #[test]
    fn annual_rollover_and_sunday_five_am_keep_lifetime_market_history_exact() {
        let time = |year, month, day, hour, minute| {
            CivilTime::new(year, month, day, hour, minute).unwrap()
        };
        let buy = time(2026, 12, 27, 5, 0);
        let sell = time(2026, 12, 28, 8, 0);
        let mut w = funded();
        assert_eq!(w.market_history(), MarketHistory::default());
        w.refresh_day(buy);
        let buy_price = w.market_window(buy).unwrap().price;
        assert_eq!(trade(&mut w, buy, 2), 1);
        assert_eq!(w.market_history().spent, 2 * u64::from(buy_price));
        w.refresh_day(sell);
        let resale = w.market_window(sell).unwrap().price;
        assert_eq!(trade(&mut w, sell, 1), 1);
        let history = w.market_history();
        assert_eq!(history.bought, 2);
        assert_eq!(history.sold, 1);
        assert_eq!(history.earned, u64::from(resale));
        let coins = w.balance();
        let pockets = w.pockets;
        w.refresh_day(time(2026, 12, 31, 23, 59));
        assert!(!w.refresh_day(time(2027, 1, 1, 0, 0)));
        assert_eq!(w.market_held(), 1);
        assert_eq!(w.market_history(), history);
        w.refresh_day(time(2027, 1, 1, 5, 0));
        w.refresh_day(time(2027, 1, 3, 4, 59));
        assert_eq!(w.market_held(), 1);
        let mut resumed = World::load(&w.save()).unwrap();
        assert_eq!(resumed.market_history(), history);
        assert!(resumed.refresh_day(time(2027, 1, 3, 5, 0)));
        let expired = resumed.market_history();
        assert_eq!(
            expired,
            MarketHistory {
                spoiled: 1,
                ..history
            }
        );
        assert_eq!(resumed.market_held(), 0);
        assert_eq!(resumed.balance(), coins);
        assert_eq!(resumed.pockets, pockets);
        let mut reload = World::load(&resumed.save()).unwrap();
        assert!(!reload.refresh_day(time(2027, 1, 3, 5, 0)));
        assert!(!reload.refresh_day(time(2027, 1, 3, 4, 59)));
        assert_eq!(reload.market_history(), expired);
    }
    #[test]
    fn equal_price_after_noon_still_requires_new_review() {
        let before = at(4, 11, 59);
        let after = at(4, 12, 0);
        let seed = (0..1024)
            .find(|&seed| window(seed, before).unwrap().price == window(seed, after).unwrap().price)
            .unwrap();
        let mut w = funded();
        w.seed = seed;
        let buy = at(3, 5, 0);
        w.refresh_day(buy);
        assert_eq!(trade(&mut w, buy, 1), 1);
        w.refresh_day(before);
        let reviewed = w.market_review(before).unwrap();
        assert_eq!(
            reviewed.quote.price,
            w.market_review(after).unwrap().quote.price
        );
        let original = w.clone();
        assert_eq!(
            w.trade_market(
                after,
                reviewed.quote.slot,
                reviewed.quote.price,
                reviewed.held,
                reviewed.balance,
                1
            ),
            3
        );
        assert_eq!(w, original);
        assert_eq!(trade(&mut w, after, 1), 1);
    }
    #[test]
    fn seeds_and_all_patterns_remain_bounded_and_world_quotes_are_read_only() {
        let mut seen = [false; 4];
        for seed in 0u32..256 {
            let week = week_for_day(20270103);
            seen[(mix(seed.rotate_left(13) ^ week.wrapping_mul(0x85ebca6b)) % 4) as usize] = true;
            let buy = window(seed, at(3, 5, 0)).unwrap();
            assert!((BUY_MIN..=BUY_MAX).contains(&buy.price));
            for day in 4..=9 {
                for hour in [8, 12] {
                    let quote = window(seed, at(day, hour, 0)).unwrap();
                    assert!((SELL_MIN..=SELL_MAX).contains(&quote.price));
                }
            }
        }
        assert_eq!(seen, [true; 4]);
        let mut w = World::new(42);
        assert_eq!(w.market_window(at(3, 5, 0)), None);
        assert!(w.refresh_day(at(3, 5, 0)));
        let before = w.clone();
        assert_eq!(w.market_window(at(3, 5, 0)), window(42, at(3, 5, 0)));
        assert_eq!(w, before);
        assert!(w.refresh_day(at(4, 8, 0)));
        assert_eq!(w.market_window(at(3, 5, 0)), None);
    }
}
