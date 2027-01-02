//! A cutaway cottage mesh derived from the same layout and collision cells as the simulation.
use super::Mesh;
use driftwillow_world::{World, room::RugPlacement};
fn rug_palette(design: u8) -> Option<[[f32; 3]; 3]> {
    let rgb = match design {
        1 => [0x375a4du32, 0xa5bf91, 0xf2db9e],
        2 => [0x954c3b, 0xf4c58d, 0xc66c52],
        3 => [0x3c5068, 0xa0b8ca, 0xe0dfda],
        _ => return None,
    };
    Some(rgb.map(|c| {
        [
            ((c >> 16) & 255) as f32 / 255.,
            ((c >> 8) & 255) as f32 / 255.,
            (c & 255) as f32 / 255.,
        ]
    }))
}
fn rug(mesh: &mut Mesh, pose: RugPlacement, design: u8) {
    let Some([edge, fill, stripe]) = rug_palette(design) else {
        return;
    };
    // Match the browser's inset geometry inside the reviewed footprint.
    // Three thin layers, separated by 1 mm, avoid z-fighting.
    let mut rectangle = |x: f32, z: f32, w: f32, d: f32, y: f32, color: [f32; 3]| {
        let (x, z, w, d) = if pose.turned {
            (pose.x as f32 + 3. - z - d, pose.z as f32 + x, d, w)
        } else {
            (pose.x as f32 + x, pose.z as f32 + z, w, d)
        };
        mesh.quad(
            [[x, y, z], [x + w, y, z], [x + w, y, z + d], [x, y, z + d]],
            color,
        );
    };
    rectangle(0.4, 0.6, 3.2, 2.15, 0.01, edge);
    rectangle(0.52, 0.72, 2.96, 1.91, 0.011, fill);
    for n in 0..6 {
        let x = 0.68 + n as f32 * 0.45;
        rectangle(x, 0.86, 0.12, 1.67, 0.012, stripe);
        rectangle(x + 0.02, 0.48, 0.06, 0.12, 0.01, edge);
        rectangle(x + 0.02, 2.75, 0.06, 0.12, 0.01, edge);
    }
    for n in 0..3 {
        rectangle(0.62, 1.1 + n as f32 * 0.51, 2.72, 0.09, 0.013, edge);
    }
}
/// Original wall-mounted tideglass keepsake shadowbox; never occupies a floor tile.
fn keepsake_gallery(mesh: &mut Mesh, width: i32, badges: u32) {
    if badges == 0 {
        return;
    }
    let x = width as f32 / 2. + 1.06;
    let mut face = |x: f32, y: f32, w: f32, h: f32, z: f32, color: [f32; 3]| {
        mesh.quad(
            [[x, y, z], [x + w, y, z], [x + w, y + h, z], [x, y + h, z]],
            color,
        );
    };
    face(
        x,
        0.56,
        1.06,
        0.78,
        0.015,
        [134. / 255., 99. / 255., 68. / 255.],
    );
    face(
        x + 0.05,
        0.61,
        0.96,
        0.68,
        0.016,
        [234. / 255., 219. / 255., 181. / 255.],
    );
    for (i, &rgb) in driftwillow_world::trail::KEEPSAKE_COLORS.iter().enumerate() {
        let earned = badges & (1 << i) != 0;
        let rgb = if earned { rgb } else { 0xb3a187 };
        let color = [
            ((rgb >> 16) & 255) as f32 / 255.,
            ((rgb >> 8) & 255) as f32 / 255.,
            (rgb & 255) as f32 / 255.,
        ];
        let x = x + 0.18 + (i % 2) as f32 * 0.48;
        let y = 0.78 + (i / 2) as f32 * 0.32;
        mesh.quad(
            [
                [x, y + 0.105, 0.018],
                [x + 0.105, y, 0.018],
                [x, y - 0.105, 0.018],
                [x - 0.105, y, 0.018],
            ],
            color,
        );
        if earned {
            mesh.quad(
                [
                    [x, y + 0.06, 0.019],
                    [x + 0.04, y + 0.10, 0.019],
                    [x + 0.065, y + 0.045, 0.019],
                    [x + 0.025, y + 0.04, 0.019],
                ],
                [1., 244. / 255., 203. / 255.],
            );
        }
    }
}
/// Small original portraits of the island's own residents, mounted on the left back wall.
/// Coordinates keep the frames clear of the window, pennants, and keepsake shadowbox.
fn friendship_portraits(mesh: &mut Mesh, mask: u32) {
    for (id, palette) in driftwillow_world::resident::MEMENTO_PALETTES
        .iter()
        .enumerate()
    {
        if mask & (1 << id) == 0 {
            continue;
        }
        let x = 0.20 + id as f32 * 0.84;
        let colors = palette.map(|rgb| {
            [
                ((rgb >> 16) & 255) as f32 / 255.,
                ((rgb >> 8) & 255) as f32 / 255.,
                (rgb & 255) as f32 / 255.,
            ]
        });
        let mut face = |dx: f32, y: f32, w: f32, h: f32, layer: f32, color: [f32; 3]| {
            mesh.quad(
                [
                    [x + dx, y, layer],
                    [x + dx + w, y, layer],
                    [x + dx + w, y + h, layer],
                    [x + dx, y + h, layer],
                ],
                color,
            );
        };
        face(0., 0.57, 0.74, 0.86, 0.020, colors[0]);
        face(0.045, 0.615, 0.65, 0.77, 0.021, colors[1]);
        face(0.18, 0.67, 0.38, 0.23, 0.022, colors[3]);
        if id == 1 {
            face(0.22, 1.08, 0.09, 0.22, 0.022, colors[2]);
            face(0.43, 1.08, 0.09, 0.22, 0.022, colors[2]);
        }
        face(0.17, 0.87, 0.40, 0.26, 0.023, colors[2]);
        face(0.26, 1.02, 0.035, 0.045, 0.024, [0.20, 0.18, 0.18]);
        face(0.445, 1.02, 0.035, 0.045, 0.024, [0.20, 0.18, 0.18]);
        face(0.32, 0.94, 0.10, 0.05, 0.024, colors[4]);
        face(0.23, 0.79, 0.28, 0.045, 0.024, colors[4]);
    }
}
/// An original string of earned fabric pennants, above the back-wall window.
fn fishing_pennants(mesh: &mut Mesh, width: i32, earned: u32) {
    if earned == 0 {
        return;
    }
    let start = width as f32 / 2. - 1.1;
    mesh.quad(
        [
            [start - 0.04, 1.53, 0.025],
            [start + 2.19, 1.53, 0.025],
            [start + 2.19, 1.55, 0.025],
            [start - 0.04, 1.55, 0.025],
        ],
        [0.45, 0.31, 0.22],
    );
    for (index, &rgb) in driftwillow_world::catch_day::PENNANT_COLORS
        .iter()
        .enumerate()
    {
        if earned & (1 << index) == 0 {
            continue;
        }
        let color = [
            ((rgb >> 16) & 255) as f32 / 255.,
            ((rgb >> 8) & 255) as f32 / 255.,
            (rgb & 255) as f32 / 255.,
        ];
        let x = start + 0.55 * index as f32;
        mesh.quad(
            [
                [x, 1.53, 0.026],
                [x + 0.40, 1.53, 0.026],
                [x + 0.20, 1.35, 0.026],
                [x + 0.20, 1.35, 0.026],
            ],
            color,
        );
        mesh.quad(
            [
                [x + 0.09, 1.48, 0.027],
                [x + 0.31, 1.48, 0.027],
                [x + 0.28, 1.46, 0.027],
                [x + 0.12, 1.46, 0.027],
            ],
            [0.98, 0.86, 0.64],
        );
    }
}
pub fn cottage(world: &World) -> Mesh {
    let (width, depth) = world.room_size();
    let mut mesh = Mesh::default();
    let colors = match world.room_decor() {
        2 => [[0.53, 0.73, 0.66], [0.79, 0.86, 0.77]],
        3 => [[0.74, 0.57, 0.35], [0.88, 0.77, 0.60]],
        _ => [[0.69, 0.54, 0.37], [0.93, 0.86, 0.71]],
    };
    for z in 0..depth {
        for x in 0..width {
            let (xf, zf) = (x as f32, z as f32);
            let floor = colors[0].map(|c| c * (1. - 0.05 * ((x + z) % 2) as f32));
            mesh.quad(
                [
                    [xf, 0., zf],
                    [xf + 1., 0., zf],
                    [xf + 1., 0., zf + 1.],
                    [xf, 0., zf + 1.],
                ],
                floor,
            );
            match world.cottage_furniture(x, z) {
                1 => {
                    mesh.block(
                        xf + 0.5,
                        0.,
                        zf + 0.5,
                        [0.92, 0.33, 0.96],
                        [0.45, 0.32, 0.25],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.33,
                        zf + 0.5,
                        [0.88, 0.14, 0.96],
                        [0.84, 0.87, 0.76],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.47,
                        zf + 0.5,
                        [0.86, 0.12, 0.9],
                        [0.38, 0.61, 0.54],
                    );
                }
                2 => {
                    mesh.block(
                        xf + 0.5,
                        0.,
                        zf + 0.5,
                        [0.92, 0.85, 0.92],
                        [0.49, 0.34, 0.23],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.85,
                        zf + 0.5,
                        [0.94, 0.12, 0.95],
                        [0.84, 0.67, 0.46],
                    );
                }
                3 => {
                    let colors = if world.storage_expanded() {
                        driftwillow_world::storage::UPGRADED_CHEST_PALETTE.map(|c| {
                            [
                                ((c >> 16) & 255) as f32 / 255.,
                                ((c >> 8) & 255) as f32 / 255.,
                                (c & 255) as f32 / 255.,
                            ]
                        })
                    } else {
                        [[0.52, 0.36, 0.27], [0.71, 0.55, 0.35], [0.78, 0.72, 0.45]]
                    };
                    mesh.block(xf + 0.5, 0., zf + 0.5, [0.92, 0.52, 0.9], colors[0]);
                    mesh.block(xf + 0.5, 0.52, zf + 0.5, [0.98, 0.12, 0.94], colors[1]);
                    mesh.block(xf + 0.5, 0.3, zf + 0.96, [0.17, 0.12, 0.05], colors[2]);
                }
                4 => {
                    // Original cedar side table: four tapered-looking square legs,
                    // slab top, and teal woven runner. Collision is the shared tile.
                    for (dx, dz) in [(-0.34, -0.34), (-0.34, 0.34), (0.34, -0.34), (0.34, 0.34)] {
                        mesh.block(
                            xf + 0.5 + dx,
                            0.,
                            zf + 0.5 + dz,
                            [0.12, 0.56, 0.12],
                            [0.46, 0.33, 0.25],
                        );
                    }
                    mesh.block(
                        xf + 0.5,
                        0.56,
                        zf + 0.5,
                        [0.86, 0.14, 0.80],
                        [0.84, 0.67, 0.47],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.701,
                        zf + 0.5,
                        [0.40, 0.003, 0.70],
                        [0.44, 0.61, 0.55],
                    );
                }
                _ => {}
            }
        }
    }
    // Original two-tile upholstered window seat, one shared solid footprint.
    if let [Some((ax, az)), Some((bx, bz))] = world.window_seat_cells() {
        let turned = ax == bx;
        let (cx, cz, wide, deep) = (
            (ax + bx) as f32 / 2. + 0.5,
            (az + bz) as f32 / 2. + 0.5,
            if turned { 0.88 } else { 1.88 },
            if turned { 1.84 } else { 0.84 },
        );
        mesh.block(cx, 0., cz, [wide, 0.40, deep], [0.66, 0.44, 0.32]);
        for (x, z) in [(ax, az), (bx, bz)] {
            let (x, z) = (x as f32 + 0.5, z as f32 + 0.5);
            mesh.block(x, 0.40, z, [0.74, 0.12, 0.72], [0.47, 0.64, 0.61]);
            mesh.block(
                x - 0.04,
                0.52,
                z - 0.12,
                [0.36, 0.025, 0.25],
                [0.89, 0.79, 0.60],
            );
        }
    }
    if let Some(pose) = world.rug_placement() {
        rug(&mut mesh, pose, world.woven_rug());
    }
    // Far and side walls only, so the actual door and walkable floor remain visible.
    mesh.block(
        width as f32 / 2.,
        0.,
        -0.12,
        [width as f32 + 0.3, 1.65, 0.24],
        colors[1],
    );
    friendship_portraits(&mut mesh, world.friendship_mementos());
    keepsake_gallery(&mut mesh, width, world.trail_badges());
    fishing_pennants(&mut mesh, width, world.catch_day_pennants());
    for x in [-0.12, width as f32 + 0.12] {
        mesh.block(
            x,
            0.,
            depth as f32 / 2.,
            [0.24, 0.75, depth as f32],
            colors[1],
        );
    }
    mesh.block(
        width as f32 / 2.,
        0.012,
        depth as f32 - 0.25,
        [0.9, 0.02, 0.5],
        [0.27, 0.51, 0.48],
    );
    mesh
}
/// A flat, fixed-center indoor projection; keep full cottage visible in narrow viewports.
pub fn camera(world: &World, width: u32, height: u32, actor: [f32; 3]) -> [u8; 48] {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let (rw, rh) = world.room_size();
    let center = [rw as f32 / 2., rh as f32 / 2.];
    let mut bytes = super::View::Island.lit_uniform(width, height, center, actor, 1.);
    let unit = (w / (rw as f32 + 2.)).min(h / (rh as f32 + 3.));
    let distance = 22.;
    for (offset, value) in [
        (8, 2. * unit * distance / w),
        (12, 2. * unit * distance / h),
        (44, 1.),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expanded_chest_changes_original_palette_not_room_occupancy_or_mesh_size() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw72-chest-upgrade-counter.hex").trim(),
        )
        .unwrap();
        let before = cottage(&w);
        let (width, depth) = w.room_size();
        let floor = (0..depth)
            .flat_map(|z| (0..width).map(move |x| (x, z)))
            .map(|(x, z)| w.cottage_furniture(x, z))
            .collect::<Vec<_>>();
        assert_eq!(w.redeem_storage_upgrade(), 1);
        let after = cottage(&w);
        assert_ne!(before.bytes, after.bytes);
        assert_eq!(before.count(), after.count());
        assert_eq!(
            floor,
            (0..depth)
                .flat_map(|z| (0..width).map(move |x| (x, z)))
                .map(|(x, z)| w.cottage_furniture(x, z))
                .collect::<Vec<_>>()
        );
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, after.bytes);
    }
    #[test]
    fn earned_friendship_portrait_changes_only_wall_art_and_reappears_after_load() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/mira-portrait-ready.hex").trim(),
        )
        .unwrap();
        assert_eq!(w.friendship_mementos(), 0);
        let before = cottage(&w);
        let (width, depth) = w.room_size();
        let floor = (0..depth)
            .flat_map(|z| (0..width).map(move |x| (x, z)))
            .map(|(x, z)| w.cottage_furniture(x, z))
            .collect::<Vec<_>>();
        w.refresh_day(driftwillow_world::calendar::CivilTime::new(2027, 2, 12, 12, 0).unwrap());
        assert_eq!(w.greet_mira(), 1);
        assert_eq!(w.friendship_mementos(), 2);
        let after = cottage(&w);
        assert_eq!(after.count(), before.count() + 60);
        assert_ne!(after.bytes, before.bytes);
        assert_eq!(
            floor,
            (0..depth)
                .flat_map(|z| (0..width).map(move |x| (x, z)))
                .map(|(x, z)| w.cottage_furniture(x, z))
                .collect::<Vec<_>>()
        );
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, after.bytes);
        let mut both = Mesh::default();
        friendship_portraits(&mut both, 3);
        assert_eq!(both.count(), 108);
    }
    #[test]
    fn earned_fishing_pennant_changes_only_room_art_and_persists() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/catch-day-ready.hex").trim())
                .unwrap();
        let time = driftwillow_world::calendar::CivilTime::new(2027, 1, 17, 12, 0).unwrap();
        let before = cottage(&w);
        let (width, depth) = w.room_size();
        let collision = (0..depth)
            .flat_map(|z| (0..width).map(move |x| (x, z)))
            .map(|(x, z)| w.cottage_furniture(x, z))
            .collect::<Vec<_>>();
        assert_eq!(w.claim_catch_day(time, 20270117), 1);
        let after = cottage(&w);
        assert_eq!(after.count(), before.count() + 18);
        assert_ne!(after.bytes, before.bytes);
        assert_eq!(
            collision,
            (0..depth)
                .flat_map(|z| (0..width).map(move |x| (x, z)))
                .map(|(x, z)| w.cottage_furniture(x, z))
                .collect::<Vec<_>>()
        );
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, after.bytes);
        let mut all = Mesh::default();
        fishing_pennants(&mut all, 8, 15);
        assert_eq!(all.count(), 54);
    }
    #[test]
    fn keepsake_shadowbox_appears_after_earned_trail_without_floor_collision() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/trail-final-station.hex").trim(),
        )
        .unwrap();
        let t = driftwillow_world::calendar::CivilTime::new(2027, 1, 2, 12, 0).unwrap();
        let before = cottage(&w);
        let (width, depth) = w.room_size();
        let floor = (0..depth)
            .flat_map(|z| (0..width).map(move |x| (x, z)))
            .map(|(x, z)| w.cottage_furniture(x, z))
            .collect::<Vec<_>>();
        assert_eq!(w.stamp_trail(t, 20270102, 4), 2);
        let after = cottage(&w);
        assert_eq!(after.count(), before.count() + 42);
        assert_ne!(after.bytes, before.bytes);
        let floor_after = (0..depth)
            .flat_map(|z| (0..width).map(move |x| (x, z)))
            .map(|(x, z)| w.cottage_furniture(x, z))
            .collect::<Vec<_>>();
        assert_eq!(floor, floor_after);
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, after.bytes);
        let mut all = Mesh::default();
        keepsake_gallery(&mut all, 8, 15);
        assert_eq!(all.count(), 60);
    }
    #[test]
    fn seat_mesh_rotates_and_saved_rest_anchor_stays_on_actual_furniture() {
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
        assert_eq!(w.buy_window_seat(), 1);
        assert!(w.enter_cottage());
        let bare = cottage(&w);
        let pose = 2 + 2 + 8 * 2;
        assert_eq!(w.change_window_seat(1, pose), 1);
        let horizontal = cottage(&w);
        assert_eq!(horizontal.count(), bare.count() + 180);
        for _ in 0..65 {
            w.step(0, -100, true);
        }
        assert_eq!(w.use_furniture(), 1);
        let anchor = crate::avatar::anchor(&w);
        assert_eq!(anchor.position, [3.5, 0.52, 2.5]);
        assert_eq!(w.use_furniture(), 2);
        let turned = 2 + 2 + 8 + 64;
        assert_eq!(w.change_window_seat(pose, turned), 1);
        let vertical = cottage(&w);
        assert_eq!(vertical.count(), horizontal.count());
        assert_ne!(vertical.bytes, horizontal.bytes);
        assert_eq!(
            cottage(&World::load(&w.save()).unwrap()).bytes,
            vertical.bytes
        );
        assert_eq!(w.change_window_seat(turned, 1), 1);
        assert_eq!(cottage(&w).bytes, bare.bytes);
    }
    #[test]
    fn real_owned_solid_table_updates_mesh_on_placement_relocation_and_stow() {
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
        assert_eq!(w.buy_side_table(), 1);
        assert!(w.enter_cottage());
        let bare = cottage(&w);
        let first = 2 + 3 + 8 * 2;
        let second = 2 + 2 + 8;
        assert_eq!(w.change_side_table(1, first), 1);
        let placed = cottage(&w);
        assert_eq!(placed.count(), bare.count() + 216);
        assert_eq!(w.cottage_furniture(3, 2), 4);
        assert_eq!(w.change_side_table(first, second), 1);
        let moved = cottage(&w);
        assert_eq!(moved.count(), placed.count());
        assert_ne!(moved.bytes, placed.bytes);
        assert_eq!(w.cottage_furniture(3, 2), 0);
        assert_eq!(w.cottage_furniture(2, 1), 4);
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, moved.bytes);
        assert_eq!(w.change_side_table(second, 1), 1);
        assert_eq!(cottage(&w).bytes, bare.bytes);
    }
    #[test]
    fn reviewed_rug_position_rotation_and_stow_change_only_floor_mesh() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        let bare = cottage(&w);
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.buy_woven_rug(), 1);
        assert!(w.enter_cottage());
        let centered = cottage(&w);
        let position = w.room();
        let pose = RugPlacement {
            x: 3,
            z: 2,
            turned: true,
        };
        let packed = pose.packed().unwrap();
        assert_eq!(w.change_rug_pose(0, packed), 1);
        let rotated = cottage(&w);
        assert_eq!(rotated.count(), centered.count());
        assert_ne!(rotated.bytes, centered.bytes);
        assert_eq!(w.room(), position);
        assert_eq!(w.balance(), 0);
        assert_eq!(
            cottage(&World::load(&w.save()).unwrap()).bytes,
            rotated.bytes
        );
        assert_eq!(w.change_rug_pose(packed, 1), 1);
        assert_eq!(cottage(&w).bytes, bare.bytes);
        let mut invalid = Mesh::default();
        rug(&mut invalid, pose, 4);
        assert_eq!(invalid.count(), 0);
    }
    #[test]
    fn real_woven_rug_changes_only_the_original_cottage_geometry() {
        let mut w = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim(),
        )
        .unwrap();
        assert_eq!(rug_palette(0), None);
        assert_eq!(rug_palette(4), None);
        let unowned = cottage(&w);
        for _ in 0..5 {
            w.step(-100, 0, true);
        }
        for _ in 0..80 {
            w.step(0, 100, true);
        }
        assert!(w.leave_cottage());
        assert_eq!(w.buy_woven_rug(), 1);
        assert!(w.enter_cottage());
        let tide = cottage(&w);
        assert_eq!(tide.count(), unowned.count() + 23 * 6);
        assert_eq!(tide.bytes, cottage(&w).bytes);
        let room = w.room();
        assert_eq!(w.change_woven_rug(1, 2), 1);
        let sunset = cottage(&w);
        assert_eq!(sunset.count(), tide.count());
        assert_ne!(sunset.bytes, tide.bytes);
        assert_eq!(w.change_woven_rug(2, 3), 1);
        let storm = cottage(&w);
        assert_eq!(storm.count(), tide.count());
        assert_ne!(storm.bytes, tide.bytes);
        assert_ne!(storm.bytes, sunset.bytes);
        assert_eq!(w.room(), room);
        assert_eq!(cottage(&World::load(&w.save()).unwrap()).bytes, storm.bytes);
    }
    #[test]
    fn cottage_uses_actual_collision_layout_and_expanded_size() {
        let mut w =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw36-cottage.hex").trim())
                .unwrap();
        let first = cottage(&w);
        assert!(first.count() > 300);
        assert_eq!(first.bytes, cottage(&w).bytes);
        assert_eq!(w.arrange_cottage(1 - w.cottage_layout() as u32), 1);
        assert_ne!(first.bytes, cottage(&w).bytes);
        let expanded = World::load_hex(
            include_str!("../../../web/tests/fixtures/dw37-expanded-cottage.hex").trim(),
        )
        .unwrap();
        assert!(cottage(&expanded).count() > first.count());
        let mut decor =
            World::load_hex(include_str!("../../../web/tests/fixtures/dw41-decor.hex").trim())
                .unwrap();
        assert!(decor.room().is_some());
        let old = cottage(&decor);
        assert!(decor.cycle_room_decor() > 0);
        assert_ne!(old.bytes, cottage(&decor).bytes);
        assert!(decor.cycle_room_decor() > 0);
        assert_ne!(old.bytes, cottage(&decor).bytes);
        let a = camera(&w, 256, 192, [0., 0., 0.]);
        let b = camera(&w, 192, 256, [1., 0., 2.]);
        assert_ne!(a, b);
        assert_eq!(&a[44..48], &1f32.to_ne_bytes());
    }
}
