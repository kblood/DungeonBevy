//! Study, pool, web nest, shrine and crypt: the pieces one remembers a room by.

use crate::kit::*;

/// Foot of the great orrery; its worlds go round in [`orrery_arms`].
pub fn orrery() -> Parts {
    let mut p = Parts::default();
    p.metal.lathe(Vec3::ZERO, &[(0.5, 0.0), (0.46, 0.07), (0.16, 0.14), (0.08, 0.3), (0.12, 0.62), (0.05, 0.7), (0.04, 1.2)], 12, &[brass(), gold(), brass()]);
    let sun = ink(0xFFB83A);
    p.glow.ball(v(0.0, 1.3, 0.0), Vec3::splat(0.2), 10, shade(sun, 0.55));
    p.finish(102)
}
pub fn orrery_arms(nr: u8) -> Parts {
    let mut p = Parts::default();
    let worlds: &[(f32, f32, f32, u32)] =
        if nr == 0 { &[(0.0, 0.42, 0.085, 0x5AB0E8), (3.4, 0.86, 0.15, 0xD8704A)] } else { &[(1.2, 0.62, 0.11, 0x7FD068), (4.2, 1.04, 0.12, 0xC08CF0)] };
    for (i, &(a, far, r, c)) in worlds.iter().enumerate() {
        let out = ry(a) * v(0.0, 0.0, far);
        let y = if nr == 0 { 0.0 } else { -0.1 };
        p.metal.taper(v(0.0, y, 0.0), out + v(0.0, y, 0.0), 0.018, 0.014, 5, brass());
        p.metal.taper(out + v(0.0, y, 0.0), out + v(0.0, 0.1, 0.0), 0.014, 0.014, 4, brass());
        p.solid.ball(out + v(0.0, 0.1 + r, 0.0), Vec3::splat(r), 9, ink(c));
        if i == 1 {
            let tilt = rz(0.35);
            for k in 0..14 {
                let q = [round(k, 14, r * 1.35), round(k, 14, r * 1.8), round(k + 1, 14, r * 1.8), round(k + 1, 14, r * 1.35)]
                    .map(|q| out + v(0.0, 0.1 + r, 0.0) + tilt * q);
                p.metal.quad_out(q, Vec3::Y, gold());
                p.metal.quad_out(q.map(|q| q - v(0.0, 0.008, 0.0)), Vec3::NEG_Y, brass());
            }
        }
    }
    p.solid.soft(42.0);
    p.metal.soft(42.0);
    p
}
/// A stand with a book that reads itself.
pub fn lectern() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    s.lathe(Vec3::ZERO, &[(0.26, 0.0), (0.24, 0.07), (0.06, 0.12), (0.05, 0.95)], 8, &[dark_wood(), wood()]);
    let turn = rx(0.45);
    s.block(v(0.0, 1.0, 0.0), v(0.36, 0.03, 0.26), 0.015, turn, wood());
    for x in [-1.0f32, 1.0] {
        s.block(v(0.0, 1.05, 0.0) + turn * v(x * 0.15, 0.01, 0.0), v(0.145, 0.025, 0.2), 0.012, turn * rz(x * 0.12), paper());
        for i in 0..4 {
            let at = v(0.0, 1.08, 0.0) + turn * v(x * 0.15, 0.018, -0.12 + 0.075 * i as f32);
            p.glow.cuboid(at, v(0.09, 0.004, 0.012), turn * rz(x * 0.12), shade(ink(0x6FB4FF), 0.5));
        }
    }
    p.spark.lathe(v(0.0, 1.08, 0.0), &[(0.1, 0.0), (0.3, 0.55)], 10, &[shade(ink(0x5A9CFF), 0.09)]);
    p.finish(103)
}

/// Bottom and surface of one tile of the pool. Bits of `rim`: north, east, south, west have an edge there.
pub fn pool_tile(rim: u8, nr: u8) -> Parts {
    let mut p = Parts::default();
    let far = |x: f32, z: f32| {
        let mut d = 2.4f32;
        for (i, gap) in [z + 1.0, 1.0 - x, 1.0 - z, x + 1.0].into_iter().enumerate() {
            if rim >> i & 1 == 1 {
                d = d.min(gap);
            }
        }
        d
    };
    let deep = |x: f32, z: f32| ((far(x, z) - 0.3) / 1.6).clamp(0.0, 1.0);
    // Small tiles that darken with the depth; a broad lighter step runs along the edge.
    let n = 6u32;
    let half = 1.0 / n as f32;
    p.solid.quad([v(-1.0, 0.012, 1.0), v(1.0, 0.012, 1.0), v(1.0, 0.012, -1.0), v(-1.0, 0.012, -1.0)], ink(0x0F3A4C));
    for a in 0..n {
        for b in 0..n {
            let (x, z) = (-1.0 + half + 2.0 * half * a as f32, -1.0 + half + 2.0 * half * b as f32);
            let c = [ink(0x9BE8D8), ink(0x6CCFC8), ink(0xC8F4E4)][((a * 3 + b * 5 + u32::from(nr)) % 7 % 3) as usize];
            let c = shade(mix(c, ink(0x0E4C78), deep(x, z) * 0.9), 0.9 + 0.2 * chance(u32::from(nr) + 212, a * 9 + b));
            let r = half - 0.016;
            p.solid.quad([v(x - r, 0.024, z + r), v(x + r, 0.024, z + r), v(x + r, 0.024, z - r), v(x - r, 0.024, z - r)], c);
        }
    }
    let n = 5;
    let at = |i: i32| -1.0 + 2.0 * i as f32 / n as f32;
    let paint = |x: f32, z: f32| alpha(mix(ink(0x63E0DC), ink(0x1674A8), deep(x, z)), 0.34 + 0.42 * deep(x, z));
    for i in 0..n {
        for j in 0..n {
            let q = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)].map(|(i, j)| v(at(i), 0.15, at(j)));
            p.water.quad_of(q, q.map(|q| paint(q.x, q.z)));
        }
    }
    // Foam where it touches the rim.
    let foam = |a: f32| [0.85, 1.0, 1.0, a];
    for i in 0..4 {
        if rim >> i & 1 == 1 {
            let turn = ry([0.0, -1.5708, 3.1416, 1.5708][i]);
            for k in 0..8 {
                let x = |k: i32| -1.0 + 0.25 * k as f32;
                let w = |k: i32| -0.74 + 0.045 * (k as f32 * 2.4 + f32::from(nr)).sin();
                let q = [v(x(k), 0.158, w(k)), v(x(k + 1), 0.158, w(k + 1)), v(x(k + 1), 0.158, -0.8), v(x(k), 0.158, -0.8)].map(|q| turn * q);
                p.ghost.quad_of(q, [foam(0.0), foam(0.0), foam(0.6), foam(0.6)]);
            }
        }
    }
    p
}
/// Light that swims on the water: a net of bright lines.
pub fn ripples(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = shade(ink(0x8FF4F0), 0.15);
    let knot = |i: i32, j: i32| {
        let k = (i * 13 + j * 7 + i32::from(nr) * 31 + 200) as u32;
        v(-1.0 + 0.4 * i as f32 + 0.36 * (chance(213, k) - 0.5), 0.0, -1.0 + 0.4 * j as f32 + 0.36 * (chance(214, k) - 0.5))
    };
    for i in 0..6 {
        for j in 0..6 {
            for (a, b, side) in [(1, 0, i < 5), (0, 1, j < 5)] {
                if side && chance(215 + u32::from(nr), (i * 11 + j * 3 + a) as u32) < 0.6 {
                    let (from, to) = (knot(i, j), knot(i + a, j + b));
                    let bow = (from + to) / 2.0 + v(b as f32 * 0.07, 0.0, a as f32 * 0.07);
                    crate::floors::thread(&mut p.spark, from, bow, 0.011, c);
                    crate::floors::thread(&mut p.spark, bow, to, 0.011, c);
                }
            }
        }
    }
    p
}
/// A stone fish on its tail that spits water into the pool.
pub fn fountain() -> Parts {
    let mut p = Parts::default();
    let c = ink(0xD8D2C0);
    p.solid.lathe(Vec3::ZERO, &[(0.5, 0.0), (0.46, 0.28), (0.3, 0.32), (0.24, 0.5)], 10, &[shade(c, 0.8), c, shade(c, 1.1)]);
    p.solid.lathe(v(0.0, 0.5, 0.0), &[(0.2, 0.0), (0.58, 0.16), (0.62, 0.22), (0.52, 0.2), (0.0, 0.12)], 14, &[shade(c, 0.85), shade(c, 1.2), c, ink(0x4FB4B8)]);
    p.water.plate(v(0.0, 0.69, 0.0), 0.52, 14, [0.35, 0.85, 0.85, 0.8], [0.6, 1.0, 0.95, 0.8]);
    let fish = ink(0xF0A860);
    p.solid.tube(&[v(0.0, 0.62, 0.0), v(0.0, 0.85, 0.12), v(0.0, 1.1, 0.02), v(0.0, 1.3, -0.04)], 0.13, 0.2, 9, fish);
    p.solid.ball(v(0.0, 1.38, 0.0), v(0.23, 0.2, 0.25), 10, shade(fish, 1.1));
    p.solid.lathe(v(0.0, 1.52, 0.06), &[(0.07, 0.0), (0.1, 0.05), (0.06, 0.05)], 8, &[shade(fish, 1.3)]);
    for x in [-1.0f32, 1.0] {
        p.solid.ball(v(x * 0.17, 1.44, 0.12), Vec3::splat(0.065), 7, paper());
        p.solid.ball(v(x * 0.205, 1.45, 0.155), Vec3::splat(0.035), 5, ink(0x201820));
        p.solid.tri_out([v(x * 0.18, 1.2, 0.0), v(x * 0.48, 1.34, -0.05), v(x * 0.4, 1.06, 0.0)], v(0.0, 0.0, 1.0), shade(fish, 0.85));
        p.solid.tri_out([v(x * 0.18, 1.2, -0.01), v(x * 0.48, 1.34, -0.06), v(x * 0.4, 1.06, -0.01)], v(0.0, 0.0, -1.0), shade(fish, 0.7));
    }
    p.finish(216)
}
/// The water out of its mouth; made round the mouth, so that it can swell.
pub fn jet() -> Parts {
    let mut p = Parts::default();
    let c = [0.62, 0.95, 1.0, 0.5];
    p.ghost.taper(Vec3::ZERO, v(0.0, 0.34, 0.0), 0.05, 0.03, 6, c);
    for i in 0..7 {
        let out = |t: f32| round(i, 7, 0.55 * t) + v(0.0, 0.34 + 0.35 * t - 1.75 * t * t, 0.0);
        let mut last = out(0.0);
        for k in 1..6 {
            let next = out(k as f32 / 5.0 * 0.92);
            p.ghost.taper(last, next, 0.022, 0.03, 4, alpha(c, 0.62 - 0.07 * k as f32));
            last = next;
        }
    }
    p
}
pub fn duck() -> Parts {
    let mut p = Parts::default();
    let c = ink(0xFFD028);
    let s = &mut p.solid;
    s.ball(v(0.0, 0.06, 0.0), v(0.13, 0.1, 0.17), 9, c);
    s.taper(v(0.0, 0.1, -0.12), v(0.0, 0.2, -0.24), 0.06, 0.0, 6, c);
    s.ball(v(0.0, 0.23, 0.09), Vec3::splat(0.088), 8, shade(c, 1.1));
    s.block(v(0.0, 0.22, 0.19), v(0.045, 0.014, 0.04), 0.01, I, ink(0xF07A20));
    for x in [-0.05, 0.05] {
        s.ball(v(x, 0.255, 0.155), Vec3::splat(0.018), 4, ink(0x201820));
    }
    // It has horns. Of course it has.
    for x in [-0.045, 0.045f32] {
        s.taper(v(x, 0.3, 0.08), v(x * 1.7, 0.375, 0.08), 0.02, 0.0, 5, ink(0xC93A32));
    }
    s.soft(42.0);
    p
}
/// A breath of steam or smoke: 0 steam, 1 green from the pot, 2 violet incense.
pub fn puff(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = [[0.85, 0.95, 1.0, 0.07], [0.62, 0.85, 0.35, 0.09], [0.75, 0.5, 0.95, 0.10]][usize::from(nr) % 3];
    for (at, r) in [(v(0.0, 0.0, 0.0), 0.2), (v(0.13, 0.07, 0.05), 0.15), (v(-0.1, 0.12, -0.06), 0.13)] {
        p.ghost.ball(at, Vec3::splat(r), 8, c);
    }
    p
}

/// A web against the wall behind, with somebody's hat in it.
pub fn wall_web(nr: u8) -> Parts {
    let mut p = Parts::default();
    let silk = ink(0xEDE8F8);
    let hub = v(0.1 - 0.12 * f32::from(nr % 3), 1.2, 0.1);
    let spokes = 9;
    let rim = |i: u32| {
        let a = i as f32 / spokes as f32 * std::f32::consts::TAU;
        let (x, y) = (a.sin(), a.cos());
        let r = (0.96 / x.abs().max(0.01)).min(1.05 / y.abs().max(0.01));
        v(x * r, 1.2 + y * r, 0.02)
    };
    for i in 0..spokes {
        let (a, b) = (rim(i), rim(i + 1));
        p.solid.taper(hub, a, 0.011, 0.009, 3, silk);
        for t in [0.22, 0.42, 0.62, 0.82] {
            let (q, r) = (hub.lerp(a, t), hub.lerp(b, t));
            let m = (q + r) / 2.0 + (hub - (q + r) / 2.0) * 0.13;
            p.solid.taper(q, m, 0.008, 0.008, 3, silk);
            p.solid.taper(m, r, 0.008, 0.008, 3, silk);
        }
    }
    if nr % 3 == 0 {
        p.solid.lathe(v(0.4, 0.85, 0.1), &[(0.17, 0.0), (0.1, 0.02), (0.09, 0.14), (0.0, 0.17)], 9, &[cloth(1), cloth(0), cloth(1)]);
    }
    for i in 0..5 {
        p.glow.ball(rim(i * 2).lerp(hub, 0.35), Vec3::splat(0.012), 4, shade(ink(0xCFE0FF), 0.6));
    }
    p
}
/// The nursery: a mound of silk between struts of thread. The [`eggs`] on it pulse.
pub fn silk_mound() -> Parts {
    let mut p = Parts::default();
    let silk = ink(0xDCD4EC);
    let mut hill = Shape::default();
    hill.lathe(Vec3::ZERO, &[(0.98, 0.0), (0.8, 0.12), (0.62, 0.32), (0.4, 0.42), (0.0, 0.34)], 14, &[shade(silk, 0.6), shade(silk, 0.8), silk, shade(silk, 0.7)]);
    hill.bend(|q| q * (1.0 + 0.12 * (q.x * 6.0).sin() * (q.z * 5.0).cos()));
    p.solid = hill;
    for i in 0..9 {
        let (foot, top) = (round(i, 9, 1.05), round(i, 9, 0.5) + v(0.0, 0.42, 0.0));
        p.solid.tube(&[foot + v(0.0, 0.02, 0.0), (foot + top) * 0.5 + v(0.0, 0.1, 0.0), top], 0.02, 0.014, 4, shade(silk, 1.15));
    }
    // Three pillars of thread that go up into the dark, and what hangs between them.
    for i in 0..3 {
        let foot = round(i, 3, 0.92);
        let head = round(i, 3, 0.62) + v(0.0, 2.3, 0.0);
        for k in 0..3 {
            p.solid.taper(foot + round(k, 3, 0.09), head + round(k + 1, 3, 0.05), 0.022, 0.012, 4, silk);
        }
        let next = round(i + 1, 3, 0.7) + v(0.0, 1.75, 0.0);
        let here = round(i, 3, 0.72) + v(0.0, 1.6, 0.0);
        let m = (next + here) / 2.0 - v(0.0, 0.3, 0.0);
        p.solid.tube(&[here, m, next], 0.012, 0.012, 3, silk);
        p.solid.tube(&[here - v(0.0, 0.35, 0.0), m - v(0.0, 0.3, 0.0), next - v(0.0, 0.4, 0.0)], 0.01, 0.01, 3, silk);
        p.solid.taper(m, m - v(0.0, 0.32, 0.0), 0.01, 0.01, 3, silk);
    }
    p.finish(222)
}
pub fn eggs() -> Parts {
    let mut p = Parts::default();
    for i in 0..10u32 {
        let at = if i == 0 { v(0.0, 0.4, 0.0) } else { round(i, 9, 0.24 + 0.2 * (i % 2) as f32) + v(0.0, 0.32 - 0.05 * (i % 2) as f32, 0.0) };
        let k = 0.12 + 0.05 * chance(223, i);
        let c = [ink(0xB98CFF), ink(0x9CF0C0), ink(0xD8A8FF)][i as usize % 3];
        p.glow.ball(at + v(0.0, k * 0.8, 0.0), v(k, k * 1.3, k), 8, shade(c, 0.17));
        p.glow.ball(at + v(0.0, k * 1.1, 0.0) + v(0.3, 0.4, 0.8) * k * 0.6, Vec3::splat(k * 0.42), 5, shade(c, 0.5));
    }
    p
}
/// A twisted column of silk from the floor up, with bundles in it.
pub fn silk_post(nr: u8) -> Parts {
    let mut p = Parts::default();
    let silk = ink(0xDCD4EC);
    let s = &mut p.solid;
    s.lathe(Vec3::ZERO, &[(0.34, 0.0), (0.14, 0.18), (0.08, 0.6), (0.06, 1.1), (0.1, 1.8), (0.24, 2.25)], 9, &[shade(silk, 0.75), silk, shade(silk, 1.1), silk, shade(silk, 0.7)]);
    for i in 0..6 {
        let (a, b) = (round(i, 6, 0.75) + v(0.0, 0.01, 0.0), round(i + 1, 6, 0.06) + v(0.0, 1.0, 0.0));
        s.taper(a, b, 0.014, 0.01, 3, silk);
    }
    for (i, y) in [0.75, 1.35].into_iter().enumerate() {
        let at = round(i as u32 * 2 + u32::from(nr), 5, 0.17) + v(0.0, y, 0.0);
        s.ball(at, v(0.13, 0.19, 0.13), 8, shade(silk, 1.1));
        if i == 0 {
            s.block(at + v(0.0, -0.22, 0.05), v(0.04, 0.035, 0.09), 0.02, I, leather());
        }
    }
    p.finish(224)
}

/// A pillar with candles on its head and eyes on its shaft, for the shrine.
pub fn pillar(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = ink(0x9A6A9C);
    let high = [1.5, 1.05][usize::from(nr) % 2];
    p.solid.lathe(
        Vec3::ZERO,
        &[(0.3, 0.0), (0.3, 0.12), (0.19, 0.18), (0.16, high - 0.14), (0.27, high - 0.04), (0.27, high), (0.0, high)],
        8,
        &[shade(c, 0.7), shade(c, 0.8), c, shade(c, 1.1), shade(c, 1.25)],
    );
    for y in [0.32, high - 0.26] {
        p.metal.lathe(v(0.0, y, 0.0), &[(0.19, 0.0), (0.21, 0.03), (0.19, 0.06)], 8, &[gold()]);
    }
    for i in 0..4 {
        let turn = ry(i as f32 * std::f32::consts::FRAC_PI_2);
        p.glow.ball(turn * v(0.0, high * 0.55, 0.165), v(0.07, 0.035, 0.02), 6, shade(ink(0xE08CFF), 0.45));
    }
    for (x, z, h) in [(0.0, 0.0, 0.3), (0.12, 0.08, 0.16), (-0.1, 0.1, 0.2), (0.02, -0.14, 0.14)] {
        candle(&mut p, v(x, high, z), h, 0.05);
    }
    p.finish(231)
}
/// Cloth with an eye that follows one, on the wall behind.
pub fn drape() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x6E2F86);
    p.metal.taper(v(-0.62, 2.0, 0.09), v(0.62, 2.0, 0.09), 0.03, 0.03, 6, gold());
    for x in [-0.64, 0.64] {
        p.metal.ball(v(x, 2.0, 0.09), Vec3::splat(0.055), 6, gold());
    }
    let at = |i: u32, y: f32| v(-0.52 + 0.13 * i as f32, y, 0.09 + 0.035 * (i as f32 * 2.2).sin());
    for i in 0..8 {
        let foot = |i: u32| 0.62 - 0.2 * (1.0 - (i as f32 / 4.0 - 1.0).abs());
        p.solid.quad_out([at(i, foot(i)), at(i + 1, foot(i + 1)), at(i + 1, 1.98), at(i, 1.98)], Vec3::Z, shade(c, 0.85 + 0.3 * (i % 2) as f32));
        p.metal.quad_out([at(i, foot(i)), at(i + 1, foot(i + 1)), at(i + 1, foot(i + 1) + 0.07), at(i, foot(i) + 0.07)].map(|q| q + v(0.0, 0.0, 0.008)), Vec3::Z, gold());
    }
    p.solid.ball(v(0.0, 1.38, 0.13), v(0.27, 0.13, 0.03), 10, paper());
    p.glow.ball(v(0.0, 1.38, 0.155), v(0.1, 0.1, 0.02), 9, shade(ink(0xE46CFF), 0.5));
    p.solid.ball(v(0.0, 1.38, 0.175), v(0.03, 0.075, 0.01), 6, ink(0x20102A));
    p
}
/// Cushions to kneel on and a bowl that smokes.
pub fn incense() -> Parts {
    let mut p = Parts::default();
    p.metal.lathe(Vec3::ZERO, &[(0.2, 0.0), (0.17, 0.05), (0.05, 0.12), (0.05, 0.4), (0.24, 0.52), (0.26, 0.6), (0.2, 0.58), (0.0, 0.54)], 10, &[brass(), brass(), gold(), gold(), gold(), brass(), ink(0x3A2418)]);
    for i in 0..4 {
        p.glow.ball(round(i, 4, 0.09) + v(0.0, 0.58, 0.0), Vec3::splat(0.05), 5, shade(ink(0xE04CC0), 0.5));
    }
    for (i, a) in [0.6f32, 2.7, 4.8].into_iter().enumerate() {
        cushion(&mut p.solid, v(a.sin() * 0.52, 0.08, a.cos() * 0.52), v(0.2, 0.08, 0.18), ry(a), [ink(0x9A3A6E), ink(0x4A4E9A), ink(0xC98A3A)][i]);
    }
    p.finish(232)
}
/// Skulls on two shelves of stone, with lights between them; back against the wall.
pub fn skulls(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = ink(0x7F9490);
    for x in [-0.8, 0.8] {
        p.solid.block(v(x, 0.62, 0.0), v(0.1, 0.62, 0.17), 0.04, I, shade(c, 0.8));
    }
    for y in [0.08, 0.62, 1.24] {
        p.solid.block(v(0.0, y, 0.0), v(0.86, 0.05, 0.19), 0.025, I, c);
    }
    for row in 0..2 {
        for i in 0..4u32 {
            let at = v(-0.52 + 0.35 * i as f32, 0.27 + 0.54 * row as f32, 0.02);
            if (i + row + u32::from(nr)) % 4 == 1 {
                candle(&mut p, at - v(0.0, 0.14, 0.0), 0.16, 0.045);
            } else {
                skull(&mut p.solid, at, ry((chance(233, i * 2 + row) - 0.5) * 0.9), 0.14);
            }
        }
    }
    p.solid.lathe(v(-0.4, 1.29, 0.0), &[(0.09, 0.0), (0.16, 0.13), (0.08, 0.26), (0.11, 0.3), (0.0, 0.3)], 9, &[ink(0x4F8A7A), ink(0x6FB09A), ink(0x4F8A7A), brass()]);
    skull(&mut p.solid, v(0.25, 1.42, 0.02), ry(-0.25), 0.15);
    p.finish(234)
}
/// Washing on a line along the wall behind: socks, seldom in pairs.
pub fn socks(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let on = |t: f32| v(-0.9 + 1.8 * t, 1.72 - 0.2 * (t * std::f32::consts::PI).sin(), 0.12);
    s.tube(&[on(0.0), on(0.25), on(0.5), on(0.75), on(1.0)], 0.011, 0.011, 3, straw());
    for x in [0.0, 1.0] {
        s.block(on(x) - v(0.0, 0.0, 0.07), v(0.035, 0.05, 0.07), 0.015, I, dark_wood());
    }
    for i in 0..5u32 {
        let at = on(0.14 + 0.18 * i as f32);
        let (c, k) = (cloth(i * 2 + u32::from(nr)), 0.8 + 0.5 * chance(48 + u32::from(nr), i));
        if (i + u32::from(nr)) % 4 == 3 {
            // Somebody's drawers, with a patch.
            s.block(at - v(0.0, 0.1, 0.0), v(0.15, 0.1, 0.025), 0.015, I, paper());
            for x in [-0.085, 0.085] {
                s.block(at + v(x, -0.27, 0.0), v(0.062, 0.1, 0.025), 0.015, I, paper());
            }
            s.cuboid(at + v(0.06, -0.12, 0.026), v(0.04, 0.04, 0.004), rz(0.3), c);
        } else {
            s.block(at - v(0.0, 0.15 * k, 0.0), v(0.055, 0.15 * k, 0.03), 0.015, I, c);
            s.block(at + v(0.04, -0.32 * k, 0.0), v(0.1, 0.05, 0.03), 0.015, I, shade(c, 0.9));
            s.cuboid(at - v(0.0, 0.05, 0.0), v(0.058, 0.02, 0.033), I, paper());
        }
        s.block(at, v(0.012, 0.035, 0.02), 0.005, I, pale_wood());
    }
    p
}
