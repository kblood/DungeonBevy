//! Shapes of our own: the stand-in for a model that is missing, and the stage of the start screen. No engine.

use bevy::math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};
use ug_shape::{Shape, ink, shade};

/// One metre high, looks along +z.
pub fn stand_in(hero: bool) -> Shape {
    let mut s = Shape::default();
    let v = Vec3::new;
    let (coat, skin, dark) =
        if hero { (ink(0x4F7FC4), ink(0xE8B98E), ink(0x2E3A5C)) } else { (ink(0x8A5BA8), ink(0x7FB069), ink(0x3B2A4A)) };
    for x in [-0.11, 0.11] {
        s.taper(v(x, 0.0, 0.02), v(x, 0.25, 0.0), 0.08, 0.07, 6, dark);
    }
    s.taper(v(0.0, 0.2, 0.0), v(0.0, 0.62, 0.0), 0.25, 0.17, 10, coat);
    for x in [-1.0, 1.0] {
        s.taper(v(0.18 * x, 0.56, 0.0), v(0.3 * x, 0.32, 0.08), 0.06, 0.05, 6, shade(coat, 0.8));
        s.ball(v(0.31 * x, 0.29, 0.09), Vec3::splat(0.06), 6, skin);
    }
    s.ball(v(0.0, 0.77, 0.02), v(0.19, 0.19, 0.18), 10, skin);
    for x in [-0.07, 0.07] {
        s.ball(v(x, 0.8, 0.18), Vec3::splat(0.04), 6, ink(0xFFF6DC));
        s.ball(v(x, 0.8, 0.215), Vec3::splat(0.018), 5, ink(0x17131C));
    }
    if hero {
        s.taper(v(0.0, 0.82, 0.0), v(0.0, 0.98, -0.02), 0.2, 0.08, 10, ink(0xB9C2CC));
        s.taper(v(0.31, 0.2, 0.12), v(0.31, 0.75, 0.2), 0.02, 0.015, 5, ink(0xDDE4EA));
    } else {
        for x in [-1.0, 1.0] {
            s.taper(v(0.12 * x, 0.88, 0.0), v(0.2 * x, 1.0, -0.03), 0.045, 0.0, 6, ink(0xE9DCC0));
        }
    }
    s
}

/// Half axes of the way of the parade.
pub const LOOP: (f32, f32) = (5.6, 2.5);

/// The stage, middle at 0: (stone and wood, what shines).
pub fn stage() -> (Shape, Shape) {
    let (mut s, mut g) = (Shape::default(), Shape::default());
    let v = Vec3::new;
    let earth = ink(0x2B2430);
    // The floor: a wide disc of uneven slabs, darker towards the edge.
    s.taper(v(0.0, -1.2, 0.0), v(0.0, -0.12, 0.0), 12.5, 12.0, 40, earth);
    for ring in 0..9u32 {
        let (r0, r1) = (ring as f32 * 1.25, ring as f32 * 1.25 + 1.2);
        let n = (ring * 6).max(5);
        for i in 0..n {
            let odd = noise(ring * 97 + i);
            let (a, b) = ((i as f32 + odd * 0.2) / n as f32 * TAU, (i as f32 + 0.965 + odd * 0.2) / n as f32 * TAU);
            let up = -0.05 + odd * 0.045;
            let at = |r: f32, a: f32, y: f32| v(r * a.sin(), y, r * a.cos());
            let dim = 1.0 - (ring as f32 / 9.0).powi(2) * 0.75;
            let c = shade(if odd > 0.72 { ink(0x8A6B58) } else { ink(0x6E6272) }, (0.75 + odd * 0.45) * dim);
            s.quad([at(r0, a, up), at(r1, a, up), at(r1, b, up), at(r0, b, up)], c);
            s.quad([at(r1, a, up - 0.1), at(r1, b, up - 0.1), at(r1, b, up), at(r1, a, up)], shade(c, 0.5));
        }
    }
    // Behind it a rough wall with an arch, from which a warm light comes.
    for i in 0..26u32 {
        let a = PI * (0.62 + i as f32 / 25.0 * 0.76);
        for row in 0..6u32 {
            let odd = noise(i * 31 + row * 7 + 400);
            let side = (a - PI).abs();
            if side < 0.17 && row < 5 {
                continue;
            }
            let r = 9.6 + odd * 0.35;
            let c = shade(ink(0x5D5266), (0.55 + odd * 0.5) * (1.0 - row as f32 * 0.09));
            s.cuboid(v(r * a.sin(), 0.35 + row as f32 * 0.78, r * a.cos()), v(0.5, 0.37, 0.5), Quat::from_rotation_y(a), c);
        }
    }
    for i in 0..9 {
        let a = PI * i as f32 / 8.0;
        s.cuboid(
            v(1.75 * a.cos(), 2.7 + 1.5 * a.sin(), -9.3),
            v(0.36, 0.3, 0.6),
            Quat::from_rotation_z(a),
            shade(ink(0x9A8574), 0.8 + noise(i as u32) * 0.3),
        );
    }
    for x in [-1.8, 1.8] {
        s.taper(v(x, 0.0, -9.3), v(x, 2.7, -9.3), 0.42, 0.36, 8, ink(0x8B7868));
    }
    // Bright far down in it, dark red under the stones; and steps that lead down there.
    let deep = |i: u32, k: f32| {
        let a = i as f32 / 16.0 * TAU;
        v(2.1 * k * a.cos(), 1.3 + 2.7 * k * a.sin(), -9.9)
    };
    let (hot, warm, dull) = ([0.62, 0.27, 0.08, 1.0], [0.34, 0.10, 0.025, 1.0], [0.05, 0.010, 0.008, 1.0]);
    for i in 0..16 {
        g.quad_of([v(0.0, 1.0, -9.9), deep(i, 0.5), deep(i + 1, 0.5), v(0.0, 1.0, -9.9)], [hot, warm, warm, hot]);
        g.quad_of([deep(i, 0.5), deep(i, 1.0), deep(i + 1, 1.0), deep(i + 1, 0.5)], [warm, dull, dull, warm]);
    }
    for i in 0..3 {
        let up = 0.12 + i as f32 * 0.2;
        s.cuboid(v(0.0, up, -9.35 - i as f32 * 0.14), v(1.45, 0.11, 0.2), Quat::IDENTITY, shade(ink(0x6A5A5C), 0.8 - i as f32 * 0.25));
    }

    // The ember in the middle: a crystal on a step, the reason why they all are here.
    s.taper(v(0.0, -0.05, 0.0), v(0.0, 0.22, 0.0), 1.15, 1.0, 12, ink(0x857484));
    s.taper(v(0.0, 0.22, 0.0), v(0.0, 0.62, 0.0), 0.62, 0.42, 8, ink(0xA58A5A));
    for (x, z, high, lean) in [(0.0, 0.0, 1.0, 0.0), (0.26, 0.1, 0.55, 0.35), (-0.24, 0.12, 0.6, -0.3), (0.02, -0.26, 0.5, 0.1)] {
        let (foot, mid, tip) = (v(x, 0.6, z), v(x + lean * 0.4, 0.6 + high * 0.55, z), v(x + lean * 0.7, 0.6 + high, z));
        g.taper(foot, mid, 0.1, 0.17, 6, [0.75, 0.2, 0.05, 1.0]);
        g.taper(mid, tip, 0.17, 0.0, 6, [1.0, 0.45, 0.12, 1.0]);
    }
    // Braziers, banners, gold and barrels.
    for x in [-1.0, 1.0] {
        let at = v(6.6 * x, 0.0, -3.4);
        s.taper(at, at + v(0.0, 1.1, 0.0), 0.32, 0.12, 8, ink(0x3A3440));
        s.taper(at + v(0.0, 1.1, 0.0), at + v(0.0, 1.45, 0.0), 0.2, 0.5, 10, ink(0x57483E));
        g.taper(at + v(0.0, 1.38, 0.0), at + v(0.0, 1.46, 0.0), 0.44, 0.44, 10, [0.9, 0.25, 0.04, 1.0]);
        for i in 0..5 {
            let a = i as f32 * 1.3;
            let foot = at + v(0.2 * a.sin(), 1.4, 0.2 * a.cos());
            g.taper(
                foot,
                foot + v(-0.1 * a.sin(), 0.45 + 0.12 * (i % 3) as f32, 0.0),
                0.15,
                0.0,
                6,
                [1.0, 0.42 + 0.06 * i as f32, 0.08, 1.0],
            );
        }
        let pole = v(4.4 * x, 0.0, -7.6);
        s.taper(pole, pole + v(0.0, 4.3, 0.0), 0.07, 0.06, 6, ink(0x6B4A2E));
        let cloth = if x < 0.0 { ink(0xC2512F) } else { ink(0x3E7F86) };
        let c = pole + v(0.0, 4.1, 0.1);
        s.quad([c + v(-0.6, -2.3, 0.0), c + v(0.6, -2.3, 0.0), c + v(0.6, 0.0, 0.0), c + v(-0.6, 0.0, 0.0)], cloth);
        s.tri([c + v(-0.6, -2.3, 0.0), c + v(0.0, -2.9, 0.0), c + v(0.6, -2.3, 0.0)], cloth);
        s.ball(c + v(0.0, -1.1, 0.03), v(0.3, 0.3, 0.03), 10, ink(0xF2D28A));
    }
    for i in 0..46u32 {
        let (a, r) = (noise(i + 900) * TAU, noise(i + 950).sqrt() * 1.1);
        let up = (1.1 - r) * 0.55 * noise(i + 980);
        let tilt = Quat::from_rotation_x(noise(i + 990) * 0.8) * Quat::from_rotation_z(noise(i + 995) * 0.8);
        s.cuboid(v(7.6 + r * a.sin(), 0.04 + up, 0.4 + r * a.cos()), v(0.12, 0.03, 0.12), tilt, shade(ink(0xF2B632), 0.8 + noise(i) * 0.5));
    }
    for (x, z, up) in [(-7.6, 0.2, 0.0), (-8.3, 1.0, 0.0), (-7.9, 0.6, 0.95)] {
        let (low, mid, top) = (v(x, up, z), v(x, up + 0.46, z), v(x, up + 0.92, z));
        s.taper(low, mid, 0.32, 0.42, 10, ink(0x7C5230));
        s.taper(mid, top, 0.42, 0.32, 10, ink(0x8A5E38));
        s.taper(mid - v(0.0, 0.05, 0.0), mid + v(0.0, 0.05, 0.0), 0.435, 0.435, 10, ink(0x3D3A42));
    }
    // What shines has no shadow side, so its faces would run together: each gets its own strength.
    let light = v(-0.5, 0.6, 0.62);
    for (c, n) in g.colours.iter_mut().zip(&g.normals) {
        let k = 0.78 + 0.42 * Vec3::from(*n).dot(light);
        c[..3].iter_mut().for_each(|x| *x *= k);
    }
    (s, g)
}

/// 0 to 1, the same for the same number.
fn noise(n: u32) -> f32 {
    let h = (n ^ 0x5BD1).wrapping_mul(0x9E37_79B1);
    ((h ^ (h >> 15)).wrapping_mul(0x85EB_CA77) >> 8) as f32 / 16_777_216.0
}
