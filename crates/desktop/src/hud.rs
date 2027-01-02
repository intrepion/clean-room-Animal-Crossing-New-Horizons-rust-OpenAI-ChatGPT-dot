//! Small original bitmap lettering, rendered as opaque triangles without a font library.
use super::journal::JournalPanel;
use super::resident::ResidentPanel;
use super::storage::StoragePanel;
use super::{
    Mesh, View, bench::BenchPanel, pocket::PocketPanel, shop::ShopPanel, trade::TradePanel,
};
use driftwillow_world::{World, calendar::CivilTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hud {
    pub minute: u32,
    pub balance: u64,
    pub pockets: usize,
    pub capacity: usize,
    pub hint: u32,
    pub view: View,
    pub inside: bool,
    pub rug: u8,
    pub rug_panel: Option<crate::rug::RugPanel>,
    pub table_panel: Option<crate::table::TablePanel>,
    pub table_owned: bool,
    pub seat_panel: Option<crate::seat::SeatPanel>,
    pub market_panel: Option<crate::market::MarketPanel>,
    pub cultivar_panel: Option<crate::cultivar::CultivarPanel>,
    pub roof_panel: Option<crate::roof::RoofPanel>,
    pub care_panel: Option<crate::care::CarePanel>,
    pub mail_panel: Option<crate::mail::MailPanel>,
    pub weather_panel: Option<crate::weather::WeatherPanel>,
    pub trail_panel: Option<crate::trail::TrailPanel>,
    pub looks_panel: Option<crate::looks::LooksPanel>,
    pub island_review_panel: Option<driftwillow_world::island_review::IslandReview>,
    pub catch_day_panel: Option<crate::catch_day::CatchDayPanel>,
    pub unread_mail: u32,
    pub fence_panel: Option<crate::fence::FencePanel>,
    pub care_status: Option<(u8, bool)>,
    pub seat_owned: bool,
    pub aiming: bool,
    pub controller: Option<super::pad::Profile>,
    pub path: u8,
    pub paused: bool,
    pub dirty: bool,
    pub tool_panel: Option<crate::tool_ring::ToolPanel>,
    pub pocket: Option<PocketPanel>,
    pub bench: Option<BenchPanel>,
    pub trade: Option<TradePanel>,
    pub shop: Option<ShopPanel>,
    pub journal: Option<JournalPanel>,
    pub storage: Option<StoragePanel>,
    pub resident: Option<ResidentPanel>,
    pub atlas: Option<super::atlas::Atlas>,
}
impl Hud {
    pub fn new(world: &World, time: CivilTime, view: View, paused: bool, dirty: bool) -> Self {
        Self {
            minute: time.minute_of_day(),
            balance: world.balance(),
            pockets: world.pockets.used(),
            capacity: world.pockets.capacity(),
            hint: world.context_hint(),
            view,
            inside: world.room().is_some(),
            rug: if world.room().is_some() {
                world.woven_rug()
            } else {
                0
            },
            rug_panel: None,
            table_panel: None,
            table_owned: world.room().is_some() && world.side_table() != 0,
            seat_panel: None,
            market_panel: None,
            cultivar_panel: None,
            roof_panel: None,
            care_panel: None,
            mail_panel: None,
            weather_panel: None,
            trail_panel: None,
            looks_panel: None,
            island_review_panel: None,
            catch_day_panel: None,
            unread_mail: world.unread_mail(),
            fence_panel: None,
            care_status: world.care_board().map(|b| {
                (
                    u8::from(b.shells == 2) + u8::from(b.greeted) + u8::from(b.activity == 1),
                    b.claimed,
                )
            }),
            seat_owned: world.room().is_some() && world.window_seat() != 0,
            aiming: world.net_aiming(),
            controller: None,
            path: if world.path_mode() {
                world.path_material()
            } else {
                0
            },
            paused,
            dirty,
            tool_panel: None,
            pocket: None,
            bench: None,
            trade: None,
            shop: None,
            journal: None,
            storage: None,
            resident: None,
            atlas: None,
        }
    }
    pub fn lines(self) -> [String; 3] {
        let view = if self.inside {
            "COTTAGE"
        } else {
            match self.view {
                View::Island => "ISLAND",
                View::Vista => "VISTA",
                View::Overhead => "OVERHEAD",
            }
        };
        let action = if self.paused {
            "PAUSED - ESC RESUME"
        } else if self.aiming {
            "RELEASE ACTION TO SWING"
        } else {
            match self.hint {
                1 | 3 | 11 | 23 | 47 | 50 => "F PICK UP",
                17 => "E CAST",
                18 => "WAIT FOR BITE",
                19 => "E REEL NOW",
                25..=28 | 35..=37 | 46 | 48 => "E DIG",
                30 | 32 => "HOLD ACTION TO BRACE",
                49 => "E CHOP",
                2 | 22 => "E SHAKE",
                6 => "E ENTER  B CRAFT  T TRADE  U SHOP  N MARKET",
                7 | 45 => "E TALK",
                12 => "E EXIT",
                15 | 33 => "E EXHIBITS",
                44 => "E HOME CHEST",
                13 => "E REST",
                14 => "E STAND",
                8 => "E PLANT CORAL  L SEEDS",
                9..=10 | 20 => "E TEND",
                38 | 39 | 41 => "E EDIT PATH  1/2/3 STYLE",
                40 => "PATH BLOCKED",
                29 => "E FILL HOLE",
                42 => "E ROTATE BENCH",
                43 => "E STAND",
                53 => "E SWITCH LIGHT",
                54 => "E MOVE ADULT SUNPEAR",
                55 => "EAT A SUNPEAR FIRST",
                56 => "LET THE TREE REST",
                _ => "WASD MOVE  SHIFT RUN",
            }
        };
        let save = if self.dirty { "UNSAVED" } else { "SAVED" };
        let care = match self.care_status {
            None => "F2 CARE".into(),
            Some((_, true)) => "F2 CARE DONE".into(),
            Some((3, false)) => "F2 CARE READY".into(),
            Some((n, false)) => format!("F2 CARE {n}/3"),
        };
        [
            format!(
                "{:02}:{:02}  COINS {}  {care}",
                self.minute / 60,
                self.minute % 60,
                self.balance
            ),
            format!(
                "POCKET {}/{}  {view}{}{}{}{}",
                self.pockets,
                self.capacity,
                match self.path {
                    1 => "  EARTH",
                    2 => "  STONE",
                    3 => "  BOARDWALK",
                    _ => "",
                },
                match self.rug {
                    1 => "  G RUG TIDEGRASS Y ARRANGE",
                    2 => "  G RUG SUNSET Y ARRANGE",
                    3 => "  G RUG STORM Y ARRANGE",
                    _ => "",
                },
                if self.table_owned { "  K TABLE" } else { "" },
                if self.seat_owned { "  Z SEAT" } else { "" }
            ),
            format!(
                "{action}  {save}  I POCKETS TAB TOOLS  J JOURNAL  F4 MAIL {} F6 OUTLOOK F7 TRAIL F9 LOOK F10 ISLAND F11 CATCH{}",
                self.unread_mail,
                self.controller.map_or_else(String::new, |profile| format!(
                    "  PAD {} F8",
                    profile.label()
                ))
            ),
        ]
    }
    /// Fit the three lines inside the viewport, including narrow resized windows.
    pub fn mesh(self, width: u32, height: u32) -> Mesh {
        if let Some(atlas) = self.atlas {
            return atlas.mesh(width, height);
        }
        let lines = if let Some(p) = self.catch_day_panel {
            p.lines()
        } else if let Some(p) = self.island_review_panel {
            crate::island_review::lines(p)
        } else if let Some(p) = self.looks_panel {
            p.lines()
        } else if let Some(p) = self.trail_panel {
            p.lines()
        } else if let Some(p) = self.weather_panel {
            p.lines()
        } else if let Some(p) = self.mail_panel {
            p.lines()
        } else if let Some(p) = self.fence_panel {
            p.lines()
        } else if let Some(p) = self.care_panel {
            p.lines()
        } else if let Some(p) = self.roof_panel {
            p.lines()
        } else if let Some(p) = self.cultivar_panel {
            p.lines()
        } else if let Some(p) = self.market_panel {
            p.lines()
        } else if let Some(p) = self.seat_panel {
            p.lines()
        } else if let Some(p) = self.table_panel {
            p.lines()
        } else if let Some(p) = self.rug_panel {
            p.lines()
        } else if let Some(p) = self.resident {
            p.lines()
        } else if let Some(p) = self.storage {
            p.lines()
        } else if let Some(p) = self.journal {
            p.lines()
        } else if let Some(p) = self.shop {
            p.lines()
        } else if let Some(p) = self.trade {
            p.lines()
        } else if let Some(p) = self.bench {
            p.lines()
        } else if let Some(p) = self.tool_panel {
            p.lines()
        } else if let Some(p) = self.pocket {
            p.lines()
        } else {
            Vec::from(self.lines())
        };
        let columns = lines.iter().map(String::len).max().unwrap_or(0) as f32;
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let panel_height = lines.len() as f32 * 10. + 5.;
        let scale = (w / (columns * 6. + 8.)).min(h / panel_height).min(3.);
        let mut mesh = Mesh::default();
        let mut rect = |x: f32, y: f32, rw: f32, rh: f32, color| {
            let left = 2. * x / w - 1.;
            let right = 2. * (x + rw) / w - 1.;
            let top = 1. - 2. * y / h;
            let bottom = 1. - 2. * (y + rh) / h;
            mesh.quad(
                [
                    [left, top, 0.],
                    [right, top, 0.],
                    [right, bottom, 0.],
                    [left, bottom, 0.],
                ],
                color,
            );
        };
        rect(
            0.,
            0.,
            (columns * 6. + 8.) * scale,
            panel_height * scale,
            [0.075, 0.13, 0.11],
        );
        for (line, text) in lines.iter().enumerate() {
            for (column, ch) in text.bytes().enumerate() {
                for (row, bits) in glyph(ch).into_iter().enumerate() {
                    for bit in 0..5 {
                        if bits & (1 << (4 - bit)) != 0 {
                            rect(
                                (4. + 6. * column as f32 + bit as f32) * scale,
                                (3. + 10. * line as f32 + row as f32) * scale,
                                scale,
                                scale,
                                [0.92, 0.95, 0.82],
                            );
                        }
                    }
                }
            }
        }
        mesh
    }
}

pub(crate) fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 14],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 18, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 21, 19, 17, 17, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'.' => [0, 0, 0, 0, 0, 4, 4],
        b',' => [0, 0, 0, 0, 4, 4, 8],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b':' => [0, 4, 4, 0, 4, 4, 0],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b' ' => [0; 7],
        _ => [14, 17, 1, 2, 4, 0, 4],
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn daily_care_hud_uses_only_goal_status_and_claim_state() {
        let t = CivilTime::default_epoch();
        let mut w = World::new(42);
        assert!(Hud::new(&w, t, View::Island, false, false).lines()[0].ends_with("F2 CARE"));
        w = World::load_hex(include_str!("../../../web/tests/fixtures/care-last-shell.hex").trim())
            .unwrap();
        assert!(Hud::new(&w, t, View::Island, false, false).lines()[0].ends_with("F2 CARE 2/3"));
        assert_eq!(w.pickup(), driftwillow_world::Pickup::Collected);
        assert!(Hud::new(&w, t, View::Island, false, false).lines()[0].ends_with("F2 CARE READY"));
        assert_eq!(w.claim_care_reward(w.daily_key()), 1);
        assert!(Hud::new(&w, t, View::Island, false, false).lines()[0].ends_with("F2 CARE DONE"));
    }

    use super::*;
    #[test]
    fn all_symbols_and_fallback_are_bounded() {
        for c in b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789:/- ?.,!" {
            let rows = glyph(*c);
            assert!(rows.into_iter().all(|bits| bits <= 31));
        }
        assert_eq!(glyph(b' '), [0; 7]);
    }
    #[test]
    fn actual_world_status_and_all_contexts_fit_viewport() {
        let mut world = World::new(42);
        let time = CivilTime::new(2027, 1, 1, 9, 7).unwrap();
        let mut h = Hud::new(&world, time, View::Island, false, false);
        assert_eq!(h.lines()[0], "09:07  COINS 0  F2 CARE");
        assert_eq!(h.lines()[1], "POCKET 0/20  ISLAND");
        assert!(
            world
                .pockets
                .insert(driftwillow_world::pockets::Item::Twig, 12)
        );
        h = Hud::new(&world, time, View::Island, false, false);
        assert_eq!(h.lines()[1], "POCKET 2/20  ISLAND");
        for hint in [
            0, 1, 2, 6, 7, 8, 12, 13, 14, 15, 17, 18, 19, 20, 25, 30, 29, 38, 40, 42, 43, 44, 49,
            53, 54, 55, 56,
        ] {
            h.hint = hint;
            assert!(h.lines()[2].ends_with(
                "SAVED  I POCKETS TAB TOOLS  J JOURNAL  F4 MAIL 0 F6 OUTLOOK F7 TRAIL F9 LOOK F10 ISLAND F11 CATCH"
            ));
        }
        for style in 1..=3 {
            h.path = style;
            assert!(h.lines()[1].len() > 20);
        }
        let mut land =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw33-earth.hex").trim())
                .unwrap();
        land.x = 16500;
        land.z = 16500;
        land.facing = (0, -1);
        assert_eq!(land.toggle_path_mode(), 1);
        assert!(land.select_path_material(3));
        let status = Hud::new(&land, time, View::Island, false, true);
        assert_eq!(status.path, 3);
        assert!(status.lines()[1].ends_with("BOARDWALK"));
        assert_eq!(land.path_action(), 4);
        assert_eq!(land.path_style(16, 15), 3);
        h.path = 0;
        h.controller = Some(crate::pad::Profile::Switch);
        assert!(h.lines()[2].ends_with("PAD SWITCH F8"));
        h.controller = None;
        h.aiming = true;
        assert!(h.lines()[2].starts_with("RELEASE ACTION"));
        h.aiming = false;
        h.inside = true;
        assert!(h.lines()[1].ends_with("COTTAGE"));
        h.inside = false;
        h.view = View::Vista;
        h.dirty = true;
        assert!(h.lines()[1].ends_with("VISTA"));
        h.view = View::Overhead;
        h.paused = true;
        let lines = h.lines();
        assert_eq!(
            lines[2],
            "PAUSED - ESC RESUME  UNSAVED  I POCKETS TAB TOOLS  J JOURNAL  F4 MAIL 0 F6 OUTLOOK F7 TRAIL F9 LOOK F10 ISLAND F11 CATCH"
        );
        assert!(lines[1].ends_with("OVERHEAD"));
        for (w, t) in [(0, 0), (256, 192), (320, 720), (1280, 720)] {
            let m = h.mesh(w, t);
            assert!(m.count() > 6);
            for vertex in m.bytes.as_chunks::<{ super::super::STRIDE }>().0 {
                for coordinate in vertex[..12].as_chunks::<4>().0 {
                    let v = f32::from_ne_bytes(*coordinate);
                    assert!((-1.00001..=1.00001).contains(&v));
                }
            }
            assert!(
                Hud {
                    weather_panel: Some(crate::weather::WeatherPanel::new(&world, time)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    trail_panel: Some(crate::trail::TrailPanel::new(&world, time, 0, 0, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    looks_panel: Some(crate::looks::LooksPanel::new(&world, 0, 0, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    island_review_panel: Some(world.island_review()),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    catch_day_panel: Some(crate::catch_day::CatchDayPanel::new(&world, time, 0, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert_eq!(m.bytes, h.mesh(w, t).bytes);
            assert!(
                Hud {
                    resident: Some(ResidentPanel::new(&world, time, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    storage: Some(StoragePanel::new(&world, 0, 1, true)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    journal: Some(JournalPanel::new(&world, 0, false)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    shop: Some(ShopPanel::new(&world, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    trade: Some(TradePanel::new(&world, 0, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    bench: Some(BenchPanel::new(&world, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
            assert!(
                Hud {
                    pocket: Some(PocketPanel::new(&world, 0)),
                    ..h
                }
                .mesh(w, t)
                .count()
                    > 6
            );
        }
    }
}
