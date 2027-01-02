//! One active native menu and one semantic command stream, independent of the OS input API.
use crate::{
    bench::BenchPanel, hud::Hud, journal::JournalPanel, pocket::PocketPanel,
    resident::ResidentPanel, shop::ShopPanel, storage::StoragePanel, trade::TradePanel,
};
use driftwillow_world::{World, calendar::CivilTime, crafting::Craft};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Menu {
    #[default]
    None,
    Pockets(usize),
    Tools(u32, u32, u32),
    Bench(usize),
    Trade(usize, u32),
    Shop(usize),
    Journal(usize, bool),
    Storage(usize, u32, bool),
    Resident(usize),
    Atlas(i32, i32),
    Rug(u32, u32),
    Table(u32, u32),
    Seat(u32, u32),
    Cultivar(usize),
    Roof(u32, u32),
    Care(u32),
    Mail(u32, u32),
    Weather,
    Trail(u32, u32, u32),
    Looks(u16, u16, usize),
    IslandReview(driftwillow_world::island_review::IslandReview),
    CatchDay(u32, u32),
    Fence(u32, u32, u32, u32),
    Market(Option<driftwillow_world::market::Review>, u32, u32),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Tab,
    Mark,
    Activate,
    Close,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Change {
    pub changed: bool,
    pub rebuild: bool,
}
impl Menu {
    pub fn is_open(self) -> bool {
        self != Self::None
    }
    pub fn overlay(self, mut hud: Hud, w: &World, time: CivilTime) -> Hud {
        hud.tool_panel = None;
        hud.pocket = None;
        hud.bench = None;
        hud.trade = None;
        hud.shop = None;
        hud.journal = None;
        hud.storage = None;
        hud.resident = None;
        hud.atlas = None;
        hud.rug_panel = None;
        hud.table_panel = None;
        hud.seat_panel = None;
        hud.market_panel = None;
        hud.cultivar_panel = None;
        hud.roof_panel = None;
        hud.care_panel = None;
        hud.mail_panel = None;
        hud.weather_panel = None;
        hud.trail_panel = None;
        hud.looks_panel = None;
        hud.island_review_panel = None;
        hud.catch_day_panel = None;
        hud.fence_panel = None;
        match self {
            Self::None => {}
            Self::CatchDay(day, feedback) => {
                hud.catch_day_panel =
                    Some(crate::catch_day::CatchDayPanel::new(w, time, day, feedback))
            }
            Self::IslandReview(review) => hud.island_review_panel = Some(review),
            Self::Looks(expected, desired, cursor) => {
                hud.looks_panel = Some(crate::looks::LooksPanel::new(w, expected, desired, cursor))
            }
            Self::Trail(day, station, feedback) => {
                hud.trail_panel = Some(crate::trail::TrailPanel::new(
                    w, time, day, station, feedback,
                ))
            }
            Self::Weather => hud.weather_panel = Some(crate::weather::WeatherPanel::new(w, time)),
            Self::Tools(expected, cursor, feedback) => {
                hud.tool_panel = Some(crate::tool_ring::ToolPanel::new(
                    w, expected, cursor, feedback,
                ))
            }
            Self::Pockets(c) => hud.pocket = Some(PocketPanel::new(w, c)),
            Self::Bench(c) => hud.bench = Some(BenchPanel::new(w, c)),
            Self::Trade(c, m) => hud.trade = Some(TradePanel::new(w, c, m)),
            Self::Shop(c) => hud.shop = Some(ShopPanel::new(w, c)),
            Self::Journal(c, m) => {
                hud.journal = Some(JournalPanel::new(w, c, m).with_time(w, time))
            }
            Self::Storage(c, q, d) => hud.storage = Some(StoragePanel::new(w, c, q, d)),
            Self::Resident(c) => hud.resident = Some(ResidentPanel::new(w, time, c)),
            Self::Atlas(x, z) => hud.atlas = Some(crate::atlas::Atlas::new(w, (x, z))),
            Self::Fence(target, expected, desired, result) => {
                hud.fence_panel = Some(crate::fence::FencePanel::new(
                    w, target, expected, desired, result,
                ))
            }
            Self::Mail(day, kind) => {
                hud.mail_panel = Some(crate::mail::MailPanel::new(w, day, kind))
            }
            Self::Care(day) => hud.care_panel = Some(crate::care::CarePanel::new(w, day)),
            Self::Roof(expected, desired) => {
                hud.roof_panel = Some(crate::roof::RoofPanel::new(expected, desired))
            }
            Self::Cultivar(c) => {
                hud.cultivar_panel = Some(crate::cultivar::CultivarPanel::new(w, c))
            }
            Self::Market(review, count, feedback) => {
                hud.market_panel = Some(crate::market::MarketPanel::new(
                    w, time, review, count, feedback,
                ))
            }
            Self::Seat(expected, candidate) => {
                hud.seat_panel = Some(crate::seat::SeatPanel::new(w, expected, candidate))
            }
            Self::Table(expected, candidate) => {
                hud.table_panel = Some(crate::table::TablePanel::new(w, expected, candidate))
            }
            Self::Rug(expected, candidate) => {
                hud.rug_panel = Some(crate::rug::RugPanel::new(w, expected, candidate))
            }
        }
        hud
    }
    pub fn apply(&mut self, w: &mut World, time: CivilTime, command: MenuCommand) -> Change {
        use MenuCommand::*;
        let mut result = Change::default();
        if command == Close {
            *self = Self::None;
            return result;
        }
        match *self {
            Self::None | Self::Weather => {}
            Self::CatchDay(day, _) => match command {
                Tab => *self = Self::CatchDay(w.catch_day_open(time), 0),
                Activate => {
                    let code = w.claim_catch_day(time, day);
                    result.changed = code == 1;
                    *self = Self::CatchDay(day, code);
                }
                _ => {}
            },
            Self::IslandReview(_) => {
                if command == Tab {
                    *self = Self::IslandReview(w.island_review());
                }
            }
            Self::Looks(expected, desired, cursor) => {
                let panel = crate::looks::LooksPanel::new(w, expected, desired, cursor);
                match command {
                    Up | Down => {
                        *self = Self::Looks(
                            expected,
                            desired,
                            panel.cursor(if command == Up { -1 } else { 1 }),
                        )
                    }
                    Left | Right => {
                        *self = Self::Looks(
                            expected,
                            panel.adjusted(if command == Left { -1 } else { 1 }),
                            cursor,
                        )
                    }
                    Tab => *self = Self::Looks(w.appearance_code(), w.appearance_code(), cursor),
                    Activate if w.change_appearance(expected.into(), desired.into()) == 1 => {
                        result.changed = true;
                        *self = Self::None;
                    }
                    _ => {}
                }
            }
            Self::Trail(day, station, _) => match command {
                Tab => {
                    let (d, s) = crate::trail::TrailPanel::current(w, time);
                    *self = Self::Trail(d, s, 0);
                }
                Activate => {
                    let code = w.stamp_trail(time, day, station);
                    result.changed = matches!(code, 1 | 2);
                    *self = Self::Trail(day, station, code);
                }
                _ => {}
            },

            Self::Tools(expected, cursor, feedback) => {
                let panel = crate::tool_ring::ToolPanel::new(w, expected, cursor, feedback);
                match command {
                    Left | Up => *self = Self::Tools(expected, panel.moved(-1), 0),
                    Right | Down => *self = Self::Tools(expected, panel.moved(1), 0),
                    Activate => {
                        let code = w.choose_tool(expected, cursor);
                        result.changed = code == 1;
                        if matches!(code, 1 | 2) {
                            *self = Self::None;
                        } else {
                            *self = Self::Tools(w.tool_choice_state(), cursor, code);
                        }
                    }
                    _ => {}
                }
            }
            Self::Pockets(c) => {
                let p = PocketPanel::new(w, c);
                match command {
                    Left => *self = Self::Pockets(p.moved(-1)),
                    Right => *self = Self::Pockets(p.moved(1)),
                    Up => *self = Self::Pockets(p.moved(-5)),
                    Down => *self = Self::Pockets(p.moved(5)),
                    Activate => {
                        result.changed = PocketPanel::activate(w, c);
                        result.rebuild = result.changed;
                    }
                    Mark => result.changed = PocketPanel::snack(w, c),
                    _ => {}
                }
            }
            Self::Bench(c) => {
                let p = BenchPanel::new(w, c);
                match command {
                    Up => *self = Self::Bench(p.moved(-1)),
                    Down => *self = Self::Bench(p.moved(1)),
                    Activate => result.changed = BenchPanel::activate(w, c) == Craft::Built,
                    _ => {}
                }
            }
            Self::Trade(c, m) => {
                let p = TradePanel::new(w, c, m);
                match command {
                    Up => *self = Self::Trade(p.moved(-1), p.mask),
                    Down => *self = Self::Trade(p.moved(1), p.mask),
                    Mark => *self = Self::Trade(p.cursor, p.toggled()),
                    Activate => {
                        result.changed = p.activate(w) == 1;
                        if result.changed {
                            *self = Self::Trade(c, 0);
                        }
                    }
                    _ => {}
                }
            }
            Self::Shop(c) => {
                let p = ShopPanel::new(w, c);
                match command {
                    Up => *self = Self::Shop(p.moved(-1)),
                    Down => *self = Self::Shop(p.moved(1)),
                    Activate => {
                        result.changed = ShopPanel::activate(w, c) == 1;
                        result.rebuild = result.changed;
                    }
                    _ => {}
                }
            }
            Self::Journal(c, m) => {
                let p = JournalPanel::new(w, c, m);
                match command {
                    Up => *self = Self::Journal(p.moved(-1), m),
                    Down => *self = Self::Journal(p.moved(1), m),
                    Tab => *self = Self::Journal(c, !m),
                    Activate => result.changed = p.activate(w) == 1,
                    _ => {}
                }
            }
            Self::Storage(c, q, d) => {
                let p = StoragePanel::new(w, c, q, d);
                match command {
                    Up => *self = Self::Storage(p.moved(-1), q, d),
                    Down => *self = Self::Storage(p.moved(1), q, d),
                    Left => *self = Self::Storage(c, p.quantity(-1), d),
                    Right => *self = Self::Storage(c, p.quantity(1), d),
                    PageUp => *self = Self::Storage(c, p.quantity(10), d),
                    PageDown => *self = Self::Storage(c, p.quantity(-10), d),
                    Tab => *self = Self::Storage(c, q, !d),
                    Mark if p.max_quantity() > 0 => *self = Self::Storage(c, p.max_quantity(), d),
                    Activate => result.changed = p.activate(w) == 1,
                    _ => {}
                }
            }
            Self::Fence(target, expected, desired, feedback) => {
                let panel = crate::fence::FencePanel::new(w, target, expected, desired, feedback);
                match command {
                    Up | Down => {
                        let design = panel.moved(if command == Up { -1 } else { 1 });
                        *self = Self::Fence(
                            target,
                            expected,
                            design,
                            w.fence_preview(target, expected, design),
                        );
                    }
                    Activate => {
                        let code = w.change_fence(target, expected, desired);
                        result.changed = matches!(code, 1 | 2);
                        result.rebuild = result.changed;
                        if result.changed {
                            *self = Self::None;
                        } else {
                            *self = Self::Fence(target, expected, desired, code);
                        }
                    }
                    _ => {}
                }
            }
            Self::Mail(day, kind) => {
                let panel = crate::mail::MailPanel::new(w, day, kind);
                match command {
                    Up | Down => {
                        let (d, k) = panel.moved(if command == Up { -1 } else { 1 });
                        *self = Self::Mail(d, k);
                    }
                    Tab => {
                        let (d, k) = crate::mail::MailPanel::newest(w);
                        *self = Self::Mail(d, k);
                    }
                    Activate => result.changed = w.read_postcard(day, kind) == 1,
                    _ => {}
                }
            }
            Self::Care(day) => match command {
                Tab => *self = Self::Care(w.daily_key()),
                Activate => result.changed = w.claim_care_reward(day) == 1,
                _ => {}
            },
            Self::Roof(expected, desired) => {
                let panel = crate::roof::RoofPanel::new(expected, desired);
                match command {
                    Up => *self = Self::Roof(expected, panel.moved(-1)),
                    Down => *self = Self::Roof(expected, panel.moved(1)),
                    Activate if expected != desired => {
                        result.changed = w.change_roof_finish(expected, desired) == 1;
                        result.rebuild = result.changed;
                        if result.changed {
                            *self = Self::None;
                        }
                    }
                    _ => {}
                }
            }
            Self::Cultivar(c) => {
                let panel = crate::cultivar::CultivarPanel::new(w, c);
                match command {
                    Up => *self = Self::Cultivar(panel.moved(-1)),
                    Down => *self = Self::Cultivar(panel.moved(1)),
                    Activate => {
                        result.changed = crate::cultivar::CultivarPanel::activate(w, c) == 1;
                        result.rebuild = result.changed;
                        if result.changed {
                            *self = Self::None;
                        }
                    }
                    _ => {}
                }
            }
            Self::Market(review, count, feedback) => {
                let delta = match command {
                    Up | Right => 1,
                    Down | Left => -1,
                    PageUp => 5,
                    PageDown => -5,
                    _ => 0,
                };
                match command {
                    Tab => *self = Self::Market(w.market_review(time), 1, 0),
                    Activate => {
                        let code = review.map_or(0, |r| {
                            w.trade_market(
                                time,
                                r.quote.slot,
                                r.quote.price,
                                r.held,
                                r.balance,
                                count,
                            )
                        });
                        result.changed = code == 1;
                        *self = Self::Market(
                            if code == 1 { None } else { review },
                            if code == 1 { 1 } else { count },
                            if code == 0 { 4 } else { code },
                        );
                    }
                    Up | Down | Left | Right | PageUp | PageDown => {
                        *self = Self::Market(
                            review,
                            crate::market::MarketPanel::amount(review, count, delta),
                            feedback,
                        )
                    }
                    _ => {}
                }
            }
            Self::Seat(expected, candidate) => {
                let next = match command {
                    Up => w.adjust_window_seat_pose(candidate, 0, -1, false),
                    Down => w.adjust_window_seat_pose(candidate, 0, 1, false),
                    Left => w.adjust_window_seat_pose(candidate, -1, 0, false),
                    Right => w.adjust_window_seat_pose(candidate, 1, 0, false),
                    Tab => w.adjust_window_seat_pose(candidate, 0, 0, true),
                    Mark => Some(1),
                    PageUp => w.adjust_window_seat_pose(1, 0, 0, false),
                    Activate => {
                        if w.change_window_seat(expected, candidate) == 1 {
                            result.changed = expected != candidate;
                            result.rebuild = result.changed;
                            *self = Self::Seat(candidate, candidate);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    *self = Self::Seat(expected, next);
                }
            }
            Self::Table(expected, candidate) => {
                let next = match command {
                    Up => w.adjust_side_table_pose(candidate, 0, -1),
                    Down => w.adjust_side_table_pose(candidate, 0, 1),
                    Left => w.adjust_side_table_pose(candidate, -1, 0),
                    Right => w.adjust_side_table_pose(candidate, 1, 0),
                    Mark => Some(1),
                    PageUp => w.adjust_side_table_pose(1, 0, 0),
                    Activate => {
                        if w.change_side_table(expected, candidate) == 1 {
                            result.changed = expected != candidate;
                            result.rebuild = result.changed;
                            *self = Self::Table(candidate, candidate);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    *self = Self::Table(expected, next);
                }
            }
            Self::Rug(expected, candidate) => {
                let next = match command {
                    Up => w.adjust_rug_pose(candidate, 0, -1, false),
                    Down => w.adjust_rug_pose(candidate, 0, 1, false),
                    Left => w.adjust_rug_pose(candidate, -1, 0, false),
                    Right => w.adjust_rug_pose(candidate, 1, 0, false),
                    Tab => w.adjust_rug_pose(candidate, 0, 0, true),
                    Mark => Some(1),
                    PageUp => Some(0),
                    Activate => {
                        if w.change_rug_pose(expected, candidate) == 1 {
                            result.changed = expected != candidate;
                            result.rebuild = result.changed;
                            *self = Self::Rug(candidate, candidate);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    *self = Self::Rug(expected, next);
                }
            }
            Self::Atlas(x, z) => {
                let direction = match command {
                    Up => (0, -1),
                    Down => (0, 1),
                    Left => (-1, 0),
                    Right => (1, 0),
                    _ => (0, 0),
                };
                let (x, z) = crate::atlas::Atlas::moved((x, z), direction);
                *self = Self::Atlas(x, z);
            }
            Self::Resident(c) => {
                let p = ResidentPanel::new(w, time, c);
                match command {
                    Up => *self = Self::Resident(p.moved(-1)),
                    Down => *self = Self::Resident(p.moved(1)),
                    Activate => result.changed = p.activate(w) == 1,
                    _ => {}
                }
            }
        };
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_space_reviews_maximum_before_enter_and_preserves_zero_maximum() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw72-expanded-chest.hex").trim(),
        )
        .unwrap();
        let t = CivilTime::default_epoch();
        let before = w.save();
        let mut m = Menu::Storage(0, 1, false);
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert_eq!(m, Menu::Storage(0, 120, false));
        assert_eq!(w.save(), before);
        assert!(
            StoragePanel::new(&w, 0, 120, false)
                .lines()
                .iter()
                .any(|s| s.contains("MAX 120"))
        );
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.stored_material(1), 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert_eq!(m, Menu::Storage(0, 120, false));
        m.apply(&mut w, t, MenuCommand::Tab);
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.save(), before);
    }
    #[test]
    fn native_catch_day_claim_is_checked_and_no_terrain_rebuild() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let t = CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        let old = w.save_hex();
        let mut menu = Menu::CatchDay(0, 0);
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change::default()
        );
        assert_eq!(w.save_hex(), old);
        menu.apply(&mut w, t, MenuCommand::Tab);
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(w.balance(), 460);
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change::default()
        );
    }
    #[test]
    fn island_review_menu_does_not_mutate_save_or_rebuild() {
        let mut w = World::new(42);
        let t = CivilTime::default_epoch();
        let before = w.save_hex();
        let mut menu = Menu::IslandReview(w.island_review());
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change::default()
        );
        assert_eq!(menu.apply(&mut w, t, MenuCommand::Tab), Change::default());
        assert_eq!(menu, Menu::IslandReview(w.island_review()));
        menu.apply(&mut w, t, MenuCommand::Close);
        assert_eq!(menu, Menu::None);
        assert_eq!(w.save_hex(), before);
    }
    #[test]
    fn looks_menu_cancels_without_mutation_and_commits_actor_only() {
        let mut w = World::new(42);
        let t = CivilTime::default_epoch();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        let before = w.save_hex();
        let mut menu = Menu::Looks(0, 0, 0);
        menu.apply(&mut w, t, MenuCommand::Right);
        assert_eq!(w.save_hex(), before);
        menu.apply(&mut w, t, MenuCommand::Close);
        assert_eq!(w.save_hex(), before);
        menu = Menu::Looks(0, 0, 0);
        menu.apply(&mut w, t, MenuCommand::Right);
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(w.appearance_code(), 1);
    }
    #[test]
    fn trail_menu_stamps_once_and_never_rebuilds_geometry() {
        let mut w = World::new(42);
        let t = CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        w.refresh_day(t);
        let (x, z) = driftwillow_world::trail::STATIONS[0];
        w.x = x * 1000 + 500;
        w.z = z * 1000 + 500;
        let mut menu = Menu::Trail(0, 0, 0);
        let old = w.save_hex();
        assert!(!menu.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.save_hex(), old);
        menu.apply(&mut w, t, MenuCommand::Tab);
        assert_eq!(
            menu.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(w.trail_review(t).visits, 1);
        assert!(!menu.apply(&mut w, t, MenuCommand::Activate).changed);
    }
    #[test]
    fn each_menu_owns_commands_and_cannot_open_another() {
        let mut w = World::new(42);
        let t = CivilTime::default_epoch();
        let menu_values = [
            Menu::None,
            Menu::Pockets(0),
            Menu::Bench(0),
            Menu::Trade(0, 0),
            Menu::Shop(0),
            Menu::Journal(0, false),
            Menu::Storage(0, 1, true),
            Menu::Resident(0),
            Menu::Atlas(0, 0),
            Menu::Rug(0, 0),
            Menu::Table(0, 0),
            Menu::Seat(0, 0),
            Menu::Market(None, 1, 0),
            Menu::Cultivar(0),
            Menu::Roof(0, 0),
            Menu::Care(0),
            Menu::Mail(0, 0),
            Menu::Weather,
            Menu::Trail(0, 0, 0),
            Menu::Looks(0, 0, 0),
            Menu::IslandReview(w.island_review()),
            Menu::CatchDay(0, 0),
            Menu::Fence(0, 0, 0, 0),
        ];
        for m in menu_values {
            let hud = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
            assert_eq!(
                [
                    hud.pocket.is_some(),
                    hud.bench.is_some(),
                    hud.trade.is_some(),
                    hud.shop.is_some(),
                    hud.journal.is_some(),
                    hud.storage.is_some(),
                    hud.resident.is_some(),
                    hud.atlas.is_some(),
                    hud.rug_panel.is_some(),
                    hud.table_panel.is_some(),
                    hud.seat_panel.is_some(),
                    hud.market_panel.is_some(),
                    hud.cultivar_panel.is_some(),
                    hud.roof_panel.is_some(),
                    hud.care_panel.is_some(),
                    hud.mail_panel.is_some(),
                    hud.weather_panel.is_some(),
                    hud.trail_panel.is_some(),
                    hud.looks_panel.is_some(),
                    hud.island_review_panel.is_some(),
                    hud.catch_day_panel.is_some(),
                    hud.fence_panel.is_some()
                ]
                .into_iter()
                .filter(|x| *x)
                .count(),
                usize::from(m.is_open())
            );
            for key in [
                MenuCommand::Up,
                MenuCommand::Down,
                MenuCommand::Left,
                MenuCommand::Right,
                MenuCommand::PageUp,
                MenuCommand::PageDown,
                MenuCommand::Tab,
                MenuCommand::Mark,
                MenuCommand::Activate,
            ] {
                let mut menu = m;
                let before = w.clone();
                let change = menu.apply(&mut w, t, key);
                assert_eq!(std::mem::discriminant(&menu), std::mem::discriminant(&m));
                assert!(!change.changed);
                assert_eq!(w, before);
            }
            let mut close = m;
            close.apply(&mut w, t, MenuCommand::Close);
            assert_eq!(close, Menu::None);
        }
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim(),
        )
        .unwrap();
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        let mut trade = Menu::Trade(0, 0);
        trade.apply(&mut w, t, MenuCommand::Mark);
        assert_eq!(trade, Menu::Trade(0, 1));
        assert!(trade.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(trade, Menu::Trade(0, 0));
    }
    #[test]
    fn native_mail_review_marks_exact_postcard_without_rebuilding_geometry() {
        let mut w = World::new(42);
        let time = CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        w.refresh_day(time);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        let (d, k) = crate::mail::MailPanel::newest(&w);
        let mut menu = Menu::Mail(d, k);
        let prior = w.balance();
        let hud = menu.overlay(
            Hud::new(&w, time, crate::View::Island, false, false),
            &w,
            time,
        );
        assert!(!hud.mesh(640, 480).bytes.is_empty());
        let result = menu.apply(&mut w, time, MenuCommand::Activate);
        assert!(result.changed);
        assert!(!result.rebuild);
        assert_eq!(w.balance(), prior);
        assert_eq!(w.unread_mail(), 0);
        assert!(!menu.apply(&mut w, time, MenuCommand::Activate).changed);
        w.refresh_day(CivilTime::new(2027, 1, 2, 5, 0).unwrap());
        menu.apply(&mut w, time, MenuCommand::Up);
        assert_eq!(
            menu,
            Menu::Mail(
                crate::mail::MailPanel::newest(&w).0,
                crate::mail::MailPanel::newest(&w).1
            )
        );
        assert!(menu.apply(&mut w, time, MenuCommand::Activate).changed);
    }
    #[test]
    fn native_fence_shop_preview_and_confirm_reuses_stock() {
        let t = CivilTime::default_epoch();
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        let coins = w.balance();
        let panel = ShopPanel::new(&w, 10);
        assert!(panel.lines()[12].contains("CEDAR FENCE KIT"));
        assert_eq!(w.balance(), coins);
        assert_eq!(ShopPanel::activate(&mut w, 10), 1);
        assert_eq!(w.balance(), coins - 100);
        w.x = 16500;
        w.z = 16500;
        w.facing = (0, -1);
        let (target, expected) = crate::fence::FencePanel::current(&w);
        let mut m = Menu::Fence(target, expected, expected, 0);
        let before = w.clone();
        m.apply(&mut w, t, MenuCommand::Down);
        let hud = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(
            hud.fence_panel
                .unwrap()
                .lines()
                .iter()
                .any(|l| l.contains("ENTER APPLY"))
        );
        assert!(hud.mesh(320, 240).count() > 0);
        assert_eq!(w, before);
        assert_eq!(
            m.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        assert_eq!(w.fence_stock(), 7);
        let (_, expected) = crate::fence::FencePanel::current(&w);
        assert_eq!(expected, 1);
        m = Menu::Fence(target, expected, expected, 0);
        m.apply(&mut w, t, MenuCommand::Up);
        assert_eq!(
            m.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        assert_eq!(w.fence_stock(), 8);
        m = Menu::Fence(target + 1, 0, 1, 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(m, Menu::Fence(target + 1, 0, 1, 5));
    }
    #[test]
    fn native_daily_board_exact_review_reward_and_rollover() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/care-last-shell.hex").trim())
                .unwrap();
        let t = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut m = Menu::Care(w.daily_key());
        let h = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(
            h.care_panel
                .unwrap()
                .lines()
                .iter()
                .any(|l| l.contains("FINISH ALL"))
        );
        assert!(h.mesh(320, 240).count() > 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
        assert_eq!(
            m.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(w.balance(), 40);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert!(
            crate::care::CarePanel::new(&w, w.daily_key())
                .lines()
                .iter()
                .any(|l| l.contains("REWARD CLAIMED"))
        );
        let next = CivilTime::new(2027, 1, 2, 5, 0).unwrap();
        assert!(w.refresh_day(next));
        assert!(!m.apply(&mut w, next, MenuCommand::Activate).changed);
        m.apply(&mut w, next, MenuCommand::Tab);
        assert_eq!(m, Menu::Care(20270102));
        assert_eq!(w.balance(), 40);
    }
    #[test]
    fn native_roof_menu_review_cancel_and_rebuild() {
        let t = CivilTime::default_epoch();
        let mut w = World::new(42);
        assert!(!crate::roof::RoofPanel::can_open(&w));
        w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        assert!(!crate::roof::RoofPanel::can_open(&w));
        assert_eq!(w.buy_cottage_expansion(), 1);
        assert!(crate::roof::RoofPanel::can_open(&w));
        let mut m = Menu::Roof(0, 0);
        let before = w.clone();
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        m.apply(&mut w, t, MenuCommand::Up);
        assert_eq!(m, Menu::Roof(0, 3));
        let hud = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(
            hud.roof_panel
                .unwrap()
                .lines()
                .iter()
                .any(|s| s.contains("> DUSK PLUM"))
        );
        assert!(hud.mesh(320, 240).count() > 0);
        m.apply(&mut w, t, MenuCommand::Close);
        assert_eq!(w, before);
        m = Menu::Roof(3, 2);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w, before);
        m = Menu::Roof(0, 0);
        m.apply(&mut w, t, MenuCommand::Down);
        assert_eq!(
            m.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        assert_eq!(m, Menu::None);
        assert_eq!(w.roof_finish(), 1);
        assert_eq!(w.balance(), before.balance());
        w.x = 16500;
        w.z = 16500;
        assert!(!crate::roof::RoofPanel::can_open(&w));
    }
    #[test]
    fn original_cultivar_panel_uses_discovery_and_checked_planting() {
        let t = CivilTime::new(2027, 1, 1, 5, 0).unwrap();
        let mut w = World::new(42);
        assert!(!crate::cultivar::CultivarPanel::can_open(&w));
        w.refresh_day(t);
        w.x = 14500;
        w.z = 16250;
        w.facing = (0, 1);
        assert!(crate::cultivar::CultivarPanel::can_open(&w));
        assert_eq!(
            crate::cultivar::CultivarPanel::activate(&mut w, usize::MAX),
            4
        );
        assert!(Hud::new(&w, t, crate::View::Island, false, false).lines()[2].contains("L SEEDS"));
        let mut m = Menu::Cultivar(0);
        let before = w.clone();
        assert!(!m.apply(&mut w, t, MenuCommand::Up).changed);
        assert_eq!(m, Menu::Cultivar(3));
        let h = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(
            h.cultivar_panel
                .unwrap()
                .lines()
                .iter()
                .any(|l| l.contains("SEAGLASS") && l.contains("DISCOVER"))
        );
        assert!(h.mesh(320, 240).count() > 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w, before);
        m.apply(&mut w, t, MenuCommand::Down);
        m.apply(&mut w, t, MenuCommand::Down);
        assert_eq!(m, Menu::Cultivar(1));
        assert_eq!(
            m.apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        assert_eq!(m, Menu::None);
        assert_eq!(w.cultivar_at(14, 17), 1);
        assert_eq!(w.garden_at(14, 17), 2);
    }
    #[test]
    fn desktop_market_freezes_exact_quote_and_preserves_currency_when_stale() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/side-table-counter.hex").trim(),
        )
        .unwrap();
        let sunday = CivilTime::new(2027, 1, 3, 5, 0).unwrap();
        let monday = CivilTime::new(2027, 1, 4, 8, 0).unwrap();
        let afternoon = CivilTime::new(2027, 1, 4, 12, 0).unwrap();
        w.refresh_day(sunday);
        let review = w.market_review(sunday).unwrap();
        let before = w.balance();
        let mut menu = Menu::Market(Some(review), 1, 0);
        assert!(!menu.apply(&mut w, sunday, MenuCommand::Up).changed);
        assert!(!menu.apply(&mut w, sunday, MenuCommand::Up).changed);
        let hud = menu.overlay(
            Hud::new(&w, sunday, crate::View::Island, false, false),
            &w,
            sunday,
        );
        assert!(
            hud.market_panel
                .unwrap()
                .lines()
                .iter()
                .any(|l| l.contains("BUY"))
        );
        assert!(hud.mesh(640, 480).count() > 0);
        assert_eq!(
            menu.apply(&mut w, sunday, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(w.market_held(), 3);
        assert_eq!(w.balance(), before - 3 * u64::from(review.quote.price));
        assert!(
            menu.overlay(
                Hud::new(&w, sunday, crate::View::Island, false, false),
                &w,
                sunday
            )
            .market_panel
            .unwrap()
            .lines()
            .iter()
            .any(|l| l.contains("TRADE COMPLETE"))
        );
        w.refresh_day(monday);
        menu.apply(&mut w, monday, MenuCommand::Tab);
        let before = w.clone();
        let stale = menu
            .overlay(
                Hud::new(&w, afternoon, crate::View::Island, false, false),
                &w,
                afternoon,
            )
            .market_panel
            .unwrap();
        assert!(stale.lines().iter().any(|l| l.contains("QUOTE CHANGED")));
        assert!(stale.lines().iter().any(|l| l.contains("SELL")));
        assert!(!menu.apply(&mut w, afternoon, MenuCommand::Activate).changed);
        assert_eq!(w, before);
        menu.apply(&mut w, afternoon, MenuCommand::Tab);
        assert!(menu.apply(&mut w, afternoon, MenuCommand::Activate).changed);
        assert_eq!(w.market_held(), 2);
        let invalid = Menu::Market(w.market_review(afternoon), 0, 0).apply(
            &mut w,
            afternoon,
            MenuCommand::Activate,
        );
        assert!(!invalid.changed);
        for feedback in 0..5 {
            let p = crate::market::MarketPanel::new(&w, afternoon, None, 1, feedback);
            assert!(!p.lines().is_empty());
        }
    }
    #[test]
    fn seat_panel_reviews_rotated_footprints_and_earned_catalog_purchase() {
        let t = CivilTime::default_epoch();
        let mut w = World::new(42);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == driftwillow_world::Feature::Shell {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
                }
            }
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_bundle(1), 1);
        assert!(!crate::seat::SeatPanel::can_open(&w));
        assert!(w.enter_cottage());
        assert!(!crate::seat::SeatPanel::can_open(&w));
        assert_eq!(w.adjust_window_seat_pose(1, 0, 0, false), None);
        assert!(w.leave_cottage());
        let mut rested =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw36-cottage.hex").trim())
                .unwrap();
        for _ in 0..22 {
            rested.step(-100, 0, false);
        }
        for _ in 0..34 {
            rested.step(0, -100, false);
        }
        assert_eq!(rested.use_furniture(), 1);
        assert!(!crate::seat::SeatPanel::can_open(&rested));
        assert_eq!(rested.adjust_window_seat_pose(1, 0, 0, false), None);
        assert!(ShopPanel::new(&w, 9).lines()[11].contains("WINDOW SEAT"));
        let balance = w.balance();
        assert_eq!(ShopPanel::activate(&mut w, 9), 1);
        assert_eq!(ShopPanel::activate(&mut w, 9), 3);
        assert_eq!(w.balance(), balance - 160);
        assert!(w.enter_cottage());
        assert!(crate::seat::SeatPanel::can_open(&w));
        assert!(Hud::new(&w, t, crate::View::Island, false, false).lines()[1].contains("Z SEAT"));
        assert!(w.adjust_window_seat_pose(130, 0, 0, false).is_none());
        let mut m = Menu::Seat(1, 1);
        let before = w.clone();
        assert!(!m.apply(&mut w, t, MenuCommand::PageUp).changed);
        assert!(!m.apply(&mut w, t, MenuCommand::Left).changed);
        assert!(!m.apply(&mut w, t, MenuCommand::Tab).changed);
        assert_eq!(w, before);
        let h = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        let lines = h.seat_panel.unwrap().lines();
        assert!(lines[1].contains("VERTICAL"));
        assert!(lines.iter().any(|l| l.contains("S ")));
        assert!(h.mesh(640, 480).count() > 0);
        let result = m.apply(&mut w, t, MenuCommand::Activate);
        assert!(result.changed);
        assert!(result.rebuild);
        let current = w.window_seat();
        assert_eq!(current, 2 + 2 + 8 * 2 + 64);
        let repeated = m.apply(&mut w, t, MenuCommand::Activate);
        assert!(!repeated.changed);
        assert!(!repeated.rebuild);
        let stale = crate::seat::SeatPanel::new(&w, 1, 1);
        assert!(stale.lines().iter().any(|l| l == "ARRANGEMENT CHANGED"));
        let blocked = crate::seat::SeatPanel::new(&w, current, 2);
        assert!(blocked.lines().iter().any(|l| l == "POSITION BLOCKED"));
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.window_seat(), 1);
        let unavailable = crate::seat::SeatPanel::new(&World::new(42), 0, 1);
        assert!(unavailable.lines().iter().any(|l| l == "UNAVAILABLE"));
        assert_eq!(w.balance(), balance - 160);
    }
    #[test]
    fn table_panel_reviews_solid_placement_and_uses_shared_catalog() {
        let t = CivilTime::default_epoch();
        let mut w = World::new(42);
        for z in 0..32 {
            for x in 0..32 {
                if w.cell(x, z).feature == driftwillow_world::Feature::Shell {
                    w.x = x * 1000 + 500;
                    w.z = z * 1000 + 500;
                    assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
                }
            }
        }
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert_eq!(w.sell_bundle(1), 1);
        let balance = w.balance();
        assert!(!crate::table::TablePanel::can_open(&w));
        let shop = crate::shop::ShopPanel::new(&w, 8);
        assert!(shop.lines()[10].contains("CEDAR SIDE TABLE"));
        assert_eq!(crate::shop::ShopPanel::activate(&mut w, 8), 1);
        assert_eq!(w.balance(), balance - 120);
        assert_eq!(crate::shop::ShopPanel::activate(&mut w, 8), 3);
        assert!(!crate::table::TablePanel::can_open(&w));
        assert!(w.enter_cottage());
        assert!(crate::table::TablePanel::can_open(&w));
        let mut m = Menu::Table(1, 1);
        let before = w.clone();
        assert!(!m.apply(&mut w, t, MenuCommand::PageUp).changed);
        assert_eq!(w, before);
        let h = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(
            h.table_panel
                .unwrap()
                .lines()
                .iter()
                .any(|l| l == "READY - ENTER APPLY")
        );
        assert!(h.mesh(320, 240).count() > 0);
        assert!(h.lines()[1].contains("K TABLE"));
        assert!(m.apply(&mut w, t, MenuCommand::Activate).rebuild);
        assert_eq!(w.side_table(), 2 + 3 + 8 * 2);
        assert_eq!(w.cottage_furniture(3, 2), 4);
        assert_eq!(
            w.adjust_side_table_pose(w.side_table(), 1, 0),
            Some(2 + 4 + 8 * 2)
        );
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        let mut stale = Menu::Table(1, 1);
        assert!(!stale.apply(&mut w, t, MenuCommand::Activate).changed);
        let blocked = crate::table::TablePanel::new(&w, w.side_table(), 2);
        assert!(blocked.lines().iter().any(|l| l == "POSITION BLOCKED"));
        assert!(
            crate::table::TablePanel::new(&w, 1, 1)
                .lines()
                .iter()
                .any(|l| l == "ARRANGEMENT CHANGED")
        );
        assert!(
            crate::table::TablePanel::new(&World::new(42), 0, 1)
                .lines()
                .iter()
                .any(|l| l == "UNAVAILABLE")
        );
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.side_table(), 1);
        assert_eq!(w.adjust_side_table_pose(99, 1, 0), None);
        let mut empty = World::new(42);
        assert_eq!(empty.adjust_side_table_pose(1, 1, 0), None);
        empty.x = 13500;
        empty.z = 14250;
        empty.facing = (0, -1);
        assert!(empty.enter_cottage());
        assert_eq!(empty.adjust_side_table_pose(1, 1, 0), None);
    }
    #[test]
    fn rug_menu_preview_confirm_stale_and_stow_use_shared_authority() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        let t = CivilTime::default_epoch();
        assert!(!crate::rug::RugPanel::can_open(&w));
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.buy_woven_rug(), 1);
        assert!(!crate::rug::RugPanel::can_open(&w));
        assert!(w.enter_cottage());
        assert!(crate::rug::RugPanel::can_open(&w));
        assert!(crate::rug::RugPanel::new(&w, 0, 0).lines()[1].contains("STRAIGHT"));
        let mut m = Menu::Rug(0, 0);
        let before = w.clone();
        assert!(!m.apply(&mut w, t, MenuCommand::Tab).changed);
        assert!(!m.apply(&mut w, t, MenuCommand::Right).changed);
        assert_eq!(w, before);
        let panel = m
            .overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t)
            .rug_panel
            .unwrap();
        assert!(panel.lines()[1].contains("ROTATED"));
        assert_eq!(panel.status, 1);
        let hud = m.overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t);
        assert!(hud.mesh(320, 240).count() > 0);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).rebuild);
        assert_ne!(w.rug_pose(), 0);
        assert!(!m.apply(&mut w, t, MenuCommand::Activate).changed);
        let mut stale = Menu::Rug(0, 1);
        assert!(!stale.apply(&mut w, t, MenuCommand::Activate).changed);
        assert!(
            stale
                .overlay(Hud::new(&w, t, crate::View::Island, false, false), &w, t)
                .rug_panel
                .unwrap()
                .lines()
                .iter()
                .any(|s| s == "ARRANGEMENT CHANGED")
        );
        assert!(!m.apply(&mut w, t, MenuCommand::Mark).changed);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.rug_placement(), None);
        assert!(!m.apply(&mut w, t, MenuCommand::PageUp).changed);
        assert!(m.apply(&mut w, t, MenuCommand::Activate).changed);
        assert_eq!(w.rug_pose(), 0);
        assert_eq!(w.balance(), 0);
        // Every validation state is exposed without mutating the live island.
        let invalid = crate::rug::RugPanel::new(&w, 0, 129);
        assert!(invalid.lines().iter().any(|s| s == "DOES NOT FIT"));
        let empty = World::new(42);
        assert!(
            crate::rug::RugPanel::new(&empty, 0, 0)
                .lines()
                .iter()
                .any(|s| s == "UNAVAILABLE")
        );
        assert_eq!(empty.adjust_rug_pose(0, 1, 0, false), None);
        assert_eq!(w.adjust_rug_pose(129, 1, 0, false), None);
        assert_eq!(w.preview_rug_placement(129), None);
        assert_eq!(w.adjust_rug_pose(1, 1, 0, false), Some(13));
        let mut unowned = World::new(42);
        unowned.x = 13500;
        unowned.z = 14250;
        unowned.facing = (0, -1);
        assert!(unowned.enter_cottage());
        assert_eq!(unowned.adjust_rug_pose(0, 1, 0, false), None);
    }
    #[test]
    fn explicit_menu_actions_share_real_transactions_and_rebuild_only_when_needed() {
        use driftwillow_world::pockets::Item;
        let t = CivilTime::new(2027, 1, 1, 12, 0).unwrap();
        let mut w = World::new(42);
        w.x = 13500;
        w.z = 14250;
        w.facing = (0, -1);
        assert!(w.pockets.insert(Item::Twig, 5));
        let crafted = Menu::Bench(0).apply(&mut w, t, MenuCommand::Activate);
        assert_eq!(
            crafted,
            Change {
                changed: true,
                rebuild: false
            }
        );
        assert_eq!(
            Menu::Pockets(0).apply(&mut w, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        let mut earned = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw51-earned-milestones.hex").trim(),
        )
        .unwrap();
        assert!(
            Menu::Journal(5, false)
                .apply(&mut earned, t, MenuCommand::Activate)
                .changed
        );
        earned.x = 13500;
        earned.z = 14250;
        earned.facing = (0, -1);
        assert_eq!(
            Menu::Shop(4).apply(&mut earned, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: true
            }
        );
        let mut chest = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex").trim(),
        )
        .unwrap();
        let mut m = Menu::Storage(0, 1, false);
        assert_eq!(
            m.apply(&mut chest, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        m.apply(&mut chest, t, MenuCommand::Tab);
        assert_eq!(
            m.apply(&mut chest, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        let mut neighbor = World::load_hex(
            include_str!("../../../web/tests/fixtures/v0.22-sold-retained.hex").trim(),
        )
        .unwrap();
        neighbor.refresh_day(t);
        neighbor.x = 18500;
        neighbor.z = 15250;
        neighbor.facing = (0, -1);
        assert_eq!(ResidentPanel::greet(&mut neighbor), 1);
        assert_eq!(
            Menu::Resident(0).apply(&mut neighbor, t, MenuCommand::Activate),
            Change {
                changed: true,
                rebuild: false
            }
        );
        let first = Menu::Pockets(0).overlay(
            Hud::new(&neighbor, t, crate::View::Island, false, false),
            &neighbor,
            t,
        );
        let second = Menu::Journal(0, false).overlay(first, &neighbor, t);
        assert!(second.pocket.is_none());
        assert!(second.journal.is_some());
    }
}
