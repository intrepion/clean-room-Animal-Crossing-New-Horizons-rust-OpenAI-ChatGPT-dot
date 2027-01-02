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
impl World {
    /// Current quote is unavailable until the platform adopts the new gameplay day;
    /// backwards civil dates cannot replay an old quote.
    pub fn market_window(&self, time: CivilTime) -> Option<Window> {
        if self.daily_key != time.gameplay_day() {
            return None;
        }
        window(self.seed, time)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(day: u32, hour: u32, minute: u32) -> CivilTime {
        CivilTime::new(2027, 1, day, hour, minute).unwrap()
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
