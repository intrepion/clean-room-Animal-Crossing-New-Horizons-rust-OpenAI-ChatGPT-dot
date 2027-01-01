//! A cutaway cottage mesh derived from the same layout and collision cells as the simulation.
use super::Mesh;
use driftwillow_world::World;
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
                    mesh.block(
                        xf + 0.5,
                        0.,
                        zf + 0.5,
                        [0.92, 0.52, 0.9],
                        [0.52, 0.36, 0.27],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.52,
                        zf + 0.5,
                        [0.98, 0.12, 0.94],
                        [0.71, 0.55, 0.35],
                    );
                    mesh.block(
                        xf + 0.5,
                        0.3,
                        zf + 0.96,
                        [0.17, 0.12, 0.05],
                        [0.78, 0.72, 0.45],
                    );
                }
                _ => {}
            }
        }
    }
    // Far and side walls only, so the actual door and walkable floor remain visible.
    mesh.block(
        width as f32 / 2.,
        0.,
        -0.12,
        [width as f32 + 0.3, 1.65, 0.24],
        colors[1],
    );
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
