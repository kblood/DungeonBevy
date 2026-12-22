//! Forge, pool and web nest.

use crate::kit::*;

/// A great oven with a mouth of fire, looks along +z.
pub fn furnace() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x9A6250);
    let s = &mut p.solid;
    s.block(v(0.0, 0.14, 0.0), v(0.92, 0.14, 0.72), 0.05, I, dark_stone());
    for (row, y) in [0.42, 0.7, 0.98].into_iter().enumerate() {
        for i in 0..7 {
            let a = (i as f32 + 0.5 * (row % 2) as f32) / 7.0 * 5.0 - 2.5 + std::f32::consts::PI;
            let at = v(a.sin() * 0.68, y, a.cos() * 0.56 - 0.02);
            s.block(at, v(0.26, 0.135, 0.12), 0.04, ry(a), shade(c, 0.8 + 0.4 * chance(21, i + row as u32 * 9)));
        }
    }
    s.lathe(
        v(0.0, 1.1, -0.05),
        &[(0.82, 0.0), (0.78, 0.12), (0.46, 0.5), (0.34, 0.62), (0.32, 1.1), (0.4, 1.12), (0.4, 1.24), (0.26, 1.24), (0.24, 0.9)],
        10,
        &[shade(c, 1.1), c, shade(c, 0.85), c, dark_stone(), dark_stone(), shade(c, 1.2), ink(0x2A1A18)],
    );
    // The mouth: an arch of stones, fire behind it, teeth of iron.
    for i in 0..7 {
        let a = (i as f32 / 6.0 - 0.5) * 3.3;
        s.block(v(a.sin() * 0.45, 0.55 + a.cos() * 0.42, 0.6), v(0.12, 0.13, 0.14), 0.04, rz(-a), stone());
    }
    p.glow.taper(v(0.0, 0.56, 0.3), v(0.0, 0.56, 0.54), 0.38, 0.38, 12, shade(fire(), 0.55));
    for (x, h) in [(-0.2, 0.34), (0.02, 0.5), (0.2, 0.3)] {
        p.glow.lathe(v(x, 0.3, 0.56), &[(0.0, 0.0), (0.12, 0.1), (0.0, h)], 5, &[fire_core(), shade(fire_core(), 0.7)]);
    }
    for i in 0..3 {
        p.metal.taper(v(-0.2 + 0.2 * i as f32, 0.28, 0.62), v(-0.2 + 0.2 * i as f32, 0.52, 0.66), 0.03, 0.0, 4, dark_iron());
    }
    p.glow.plate(v(0.0, 2.02, -0.05), 0.25, 9, shade(fire_core(), 0.5), shade(fire(), 0.4));
    p.finish(200)
}
pub fn anvil(nr: u8) -> Parts {
    let mut p = Parts::default();
    p.solid.lathe(Vec3::ZERO, &[(0.36, 0.0), (0.33, 0.44), (0.0, 0.44)], 10, &[dark_wood(), pale_wood()]);
    for y in [0.1, 0.32] {
        p.metal.lathe(v(0.0, y, 0.0), &[(0.365, 0.0), (0.365, 0.05)], 10, &[dark_iron()]);
    }
    let c = ink(0x7D8496);
    p.metal.block(v(0.0, 0.5, 0.0), v(0.24, 0.07, 0.17), 0.03, I, shade(c, 0.8));
    p.metal.block(v(0.0, 0.62, 0.0), v(0.13, 0.08, 0.1), 0.03, I, shade(c, 0.9));
    p.metal.block(v(-0.03, 0.77, 0.0), v(0.36, 0.09, 0.15), 0.035, I, c);
    p.metal.taper(v(0.3, 0.77, 0.0), v(0.66, 0.82, 0.0), 0.11, 0.01, 8, shade(c, 1.1));
    p.metal.block(v(-0.42, 0.8, 0.0), v(0.08, 0.05, 0.13), 0.02, I, c);
    // Work in hand, still hot.
    let hot = shade(fire(), 0.75);
    if nr == 0 {
        p.glow.block(v(-0.05, 0.885, 0.0), v(0.26, 0.02, 0.04), 0.012, ry(0.3), hot);
    } else {
        for i in 0..8 {
            p.glow.cuboid(round(i, 8, 0.11) + v(-0.05, 0.885, 0.0), v(0.05, 0.018, 0.018), ry(i as f32 / 8.0 * 6.283), hot);
        }
    }
    let turn = ry(-0.6) * rz(0.12);
    p.solid.taper(v(0.1, 0.9, 0.16), v(-0.3, 0.97, 0.42), 0.022, 0.026, 5, pale_wood());
    p.metal.block(v(0.13, 0.92, 0.13), v(0.06, 0.055, 0.12), 0.02, turn, iron());
    // Tongs on the block, a bucket beside it.
    p.solid.lathe(v(0.6, 0.0, 0.38), &[(0.15, 0.0), (0.2, 0.32), (0.17, 0.32), (0.0, 0.25)], 10, &[wood(), pale_wood(), ink(0x3F7F9A)]);
    p.metal.lathe(v(0.6, 0.2, 0.38), &[(0.19, 0.0), (0.2, 0.05)], 10, &[dark_iron()]);
    p.finish(201)
}
/// The fixed half; the lid of leather on it breathes: [`bellows_lid`].
pub fn bellows() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.42, 0.42] {
        s.block(v(x, 0.24, 0.0), v(0.05, 0.24, 0.3), 0.02, I, dark_wood());
    }
    s.block(v(0.0, 0.48, 0.0), v(0.56, 0.035, 0.36), 0.03, I, wood());
    p.metal.taper(v(0.5, 0.52, 0.0), v(0.98, 0.42, 0.0), 0.1, 0.045, 8, brass());
    s.taper(v(-0.5, 0.5, 0.0), v(-0.85, 0.62, 0.0), 0.03, 0.035, 5, pale_wood());
    p.finish(202)
}
pub fn bellows_lid() -> Parts {
    let mut p = Parts::default();
    let c = leather();
    for i in 0..3 {
        let y = 0.09 * i as f32;
        p.solid.lathe(v(0.0, y, 0.0), &[(0.33, 0.0), (0.4, 0.045), (0.33, 0.09)], 12, &[shade(c, 0.75), shade(c, 1.2)]);
    }
    p.solid.block(v(0.0, 0.3, 0.0), v(0.5, 0.035, 0.36), 0.03, I, wood());
    p.solid.taper(v(-0.45, 0.31, 0.0), v(-0.92, 0.45, 0.0), 0.03, 0.035, 5, pale_wood());
    p.metal.ball(v(0.0, 0.34, 0.0), v(0.09, 0.03, 0.09), 8, brass());
    p.solid.soft(42.0);
    p
}
/// Chains and tools on the wall behind it.
pub fn chains(nr: u8) -> Parts {
    let mut p = Parts::default();
    p.solid.block(v(0.0, 1.75, 0.0), v(0.78, 0.06, 0.05), 0.02, I, dark_wood());
    for (i, x) in [-0.58, -0.2, 0.2, 0.58].into_iter().enumerate() {
        let i = i as u32 + u32::from(nr);
        match i % 3 {
            0 => {
                for k in 0..8 {
                    let turn = ry(if k % 2 == 0 { 0.0 } else { 1.57 });
                    let at = v(x, 1.65 - 0.11 * k as f32, 0.09);
                    for (a, b) in [(-1.0, 0.0), (1.0, 0.0)] {
                        p.metal.cuboid(at + turn * v(0.035 * a, 0.0, b), v(0.012, 0.055, 0.012), turn, iron());
                    }
                    for y in [-0.055, 0.055] {
                        p.metal.cuboid(at + v(0.0, y, 0.0), v(0.045, 0.012, 0.012), turn, iron());
                    }
                }
                p.metal.tube(
                    &[v(x, 0.78, 0.09), v(x, 0.68, 0.09), v(x + 0.09, 0.6, 0.09), v(x + 0.14, 0.7, 0.09)],
                    0.025,
                    0.012,
                    5,
                    iron(),
                );
            }
            1 => {
                p.solid.taper(v(x, 1.7, 0.08), v(x, 1.15, 0.08), 0.022, 0.028, 5, pale_wood());
                p.metal.block(v(x, 1.12, 0.08), v(0.13, 0.065, 0.06), 0.02, I, iron());
            }
            _ => {
                for a in [-0.07, 0.07] {
                    p.metal.taper(v(x + a, 1.7, 0.08), v(x - a * 0.7, 1.05, 0.08), 0.015, 0.018, 4, dark_iron());
                }
            }
        }
    }
    p.metal.soft(42.0);
    p
}
pub fn coal() -> Parts {
    let mut p = Parts::default();
    for i in 0..22 {
        let far = chance(31, i).sqrt() * 0.6;
        let a = chance(32, i) * 6.28;
        let r = 0.09 + 0.07 * chance(33, i);
        let at = v(a.sin() * far, (0.62 - far) * 0.6 + 0.05, a.cos() * far * 0.7);
        p.solid.block(
            at,
            v(r, r * 0.8, r),
            r * 0.4,
            Quat::from_euler(bevy::math::EulerRot::XYZ, a, a * 2.0, 0.3),
            shade(ink(0x4A4654), 0.7 + 0.6 * chance(34, i)),
        );
    }
    p.solid.taper(v(0.1, 0.3, 0.1), v(0.75, 0.95, 0.25), 0.03, 0.03, 5, pale_wood());
    p.metal.block(v(0.02, 0.22, 0.08), v(0.16, 0.02, 0.13), 0.015, rz(0.75), iron());
    p.finish(203)
}

/// One side of the pool's rim, along x; the pool is on the +z side of it.
pub fn pool_rim() -> Parts {
    let mut p = Parts::default();
    for i in 0..4 {
        let c = shade(ink(0xD8CDB4), 0.86 + 0.24 * chance(41, i));
        p.solid.block(v(-0.75 + 0.5 * i as f32, 0.11, 0.1), v(0.245, 0.12, 0.12), 0.04, I, c);
    }
    p.finish(210)
}
/// Broad steps into the water instead of a rim.
pub fn pool_steps() -> Parts {
    let mut p = Parts::default();
    let c = ink(0xE4D9BE);
    p.solid.block(v(0.0, 0.1, 0.12), v(0.72, 0.1, 0.16), 0.04, I, c);
    p.solid.block(v(0.0, 0.055, 0.42), v(0.66, 0.055, 0.15), 0.03, I, shade(c, 0.9));
    for x in [-0.86, 0.86] {
        p.solid.block(v(x, 0.22, 0.12), v(0.13, 0.22, 0.14), 0.05, I, shade(c, 0.94));
        p.solid.ball(v(x, 0.53, 0.12), Vec3::splat(0.13), 9, ink(0x4FB8AE));
    }
    p.finish(211)
}
/// A lamp in a flower on the water, or leaves only.
pub fn lily(nr: u8) -> Parts {
    let mut p = Parts::default();
    let leaf = ink(0x5DAE5A);
    for (i, (x, z, r)) in [(0.3, 0.1, 0.24), (-0.22, 0.28, 0.2), (-0.12, -0.3, 0.17)].into_iter().enumerate() {
        let c = shade(leaf, 0.85 + 0.15 * i as f32);
        for k in 0..9 {
            // One piece is missing, as lilies have it.
            let (a, b) = (round(k, 10, r), round(k + 1, 10, r));
            let m = v(x, 0.012, z);
            p.solid.tri([m, m + a + v(0.0, 0.012, 0.0), m + b + v(0.0, 0.012, 0.0)], if k % 2 == 0 { c } else { shade(c, 1.15) });
        }
    }
    if nr > 0 {
        let c = if nr == 1 { ink(0xFF9CC8) } else { ink(0xFFE9A8) };
        for (ring, of, r, up) in [(0, 7, 0.24, 0.1), (1, 5, 0.15, 0.2)] {
            for i in 0..of {
                let turn = ry((i as f32 + 0.5 * ring as f32) / of as f32 * std::f32::consts::TAU);
                let q = [v(0.0, 0.03, 0.02), v(0.07, 0.05 + up * 0.5, r * 0.6), v(0.0, 0.04 + up, r), v(-0.07, 0.05 + up * 0.5, r * 0.6)]
                    .map(|c| turn * c);
                p.solid.quad_out(q, Vec3::Y, shade(c, 1.0 + 0.15 * ring as f32));
                p.solid.quad_out(q.map(|c| c - v(0.0, 0.008, 0.0)), Vec3::NEG_Y, shade(c, 0.7));
            }
        }
        p.glow.ball(v(0.0, 0.13, 0.0), v(0.07, 0.08, 0.07), 8, shade(ink(0xFFE08A), 0.75));
    }
    p.solid.soft(20.0);
    p
}

/// Wrapped up for later, hanging from its own threads.
pub fn cocoon(nr: u8) -> Parts {
    let mut p = Parts::default();
    let silk = ink(0xE6E0F0);
    let k = [1.0, 0.72, 1.18][usize::from(nr) % 3];
    let s = &mut p.solid;
    s.lathe(
        v(0.0, 0.12, 0.0),
        &[
            (0.0, 0.0),
            (0.18 * k, 0.05),
            (0.3 * k, 0.32 * k),
            (0.31 * k, 0.6 * k),
            (0.2 * k, 0.95 * k),
            (0.07 * k, 1.12 * k),
            (0.03, 1.3 * k),
        ],
        10,
        &[shade(silk, 0.7), silk, shade(silk, 0.88), silk, shade(silk, 0.85), silk],
    );
    for i in 0..5 {
        let y = 0.12 + k * (0.18 + 0.17 * i as f32);
        let r = k * (0.3 - 0.02 * i as f32);
        s.lathe(v(0.0, y, 0.0), &[(r, 0.0), (r + 0.025, 0.02), (r - 0.01, 0.05)], 10, &[shade(silk, 1.1)]);
    }
    for i in 0..5 {
        s.taper(v(0.0, 0.12 + 1.1 * k, 0.0), round(i, 5, 0.72), 0.012, 0.012, 3, silk);
    }
    if nr % 3 != 1 {
        // Boots. They are still kicking on some evenings.
        for x in [-0.09, 0.09] {
            s.block(v(x, 0.1, 0.12), v(0.055, 0.05, 0.12), 0.03, ry(x * 3.0), leather());
        }
    } else {
        p.glow.ball(v(0.0, 0.45, 0.2), v(0.05, 0.05, 0.02), 6, shade(ink(0xB9FF7A), 0.4));
    }
    p.finish(220)
}
/// A spindle with yarn, for the spiders' idle hours.
pub fn spindle() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    s.lathe(Vec3::ZERO, &[(0.32, 0.0), (0.3, 0.07), (0.05, 0.1)], 9, &[dark_wood(), wood()]);
    s.taper(v(0.0, 0.05, 0.0), v(0.0, 1.1, 0.0), 0.035, 0.02, 6, pale_wood());
    let c = ink(0xCFC2F0);
    s.lathe(
        v(0.0, 0.25, 0.0),
        &[(0.04, 0.0), (0.2, 0.12), (0.24, 0.27), (0.16, 0.45), (0.04, 0.6)],
        11,
        &[shade(c, 0.8), c, shade(c, 1.1), c],
    );
    for (x, z, c) in [(0.45, 0.2, ink(0xE8A0C0)), (0.3, 0.45, ink(0xA0D8C8)), (-0.4, 0.3, ink(0xF0E2B0))] {
        s.ball(v(x, 0.13, z), Vec3::splat(0.13), 9, c);
        s.tube(&[v(x, 0.24, z), v(x + 0.1, 0.03, z + 0.2), v(x - 0.1, 0.03, z + 0.3)], 0.01, 0.01, 3, shade(c, 1.15));
    }
    p.finish(221)
}
/// A web across a corner. The corner is at -x, -z.
pub fn corner_web() -> Parts {
    let mut p = Parts::default();
    let silk = ink(0xE6E0F0);
    let hub = v(-0.62, 1.35, -0.62);
    let ends = [v(-0.98, 2.2, -0.98), v(-0.98, 1.7, 0.3), v(-0.98, 0.7, 0.1), v(-0.9, 0.05, -0.8), v(-0.1, 0.5, -0.98), v(0.3, 1.8, -0.98)];
    for (i, e) in ends.into_iter().enumerate() {
        p.solid.taper(hub, e, 0.012, 0.008, 3, silk);
        let n = ends[(i + 1) % ends.len()];
        for t in [0.3, 0.55, 0.8] {
            let (a, b) = (hub.lerp(e, t), hub.lerp(n, t));
            let m = (a + b) / 2.0 + (hub - (a + b) / 2.0) * 0.14 - v(0.0, 0.03, 0.0);
            p.solid.taper(a, m, 0.008, 0.008, 3, silk);
            p.solid.taper(m, b, 0.008, 0.008, 3, silk);
        }
    }
    p
}
