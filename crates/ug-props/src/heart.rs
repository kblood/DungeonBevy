//! The Ember, the Hollow Way, flames.

use crate::kit::*;

/// How high the Ember floats.
pub const EMBER_AT: f32 = 1.75;

/// The burning inside; `worn` 0 to 3 is how badly it has suffered.
pub fn ember_heart(worn: u8) -> Parts {
    let mut p = Parts::default();
    let heat = [1.0, 0.85, 0.66, 0.45][usize::from(worn.min(3))];
    let (a, b) = (shade(ink(0xFFC860), heat), shade(ink(0xFF5A14), heat));
    p.glow.lathe(
        Vec3::ZERO,
        &[(0.0, -0.98), (0.42, -0.72), (0.74, -0.25), (0.76, 0.2), (0.52, 0.66), (0.22, 0.95), (0.0, 1.22)],
        10,
        &[shade(b, 0.7), b, a, a, b, shade(b, 0.7)],
    );
    p
}
/// Plates of crust round it. They split, slip and fall off as it is hurt.
pub fn ember_crust(worn: u8) -> Parts {
    let mut p = Parts::default();
    let coal = ink(0x4E3440);
    let gap = [0.0, 0.05, 0.12, 0.2][usize::from(worn.min(3))];
    for ring in 0..4u32 {
        let of = [5, 8, 8, 5][ring as usize];
        for i in 0..of {
            let nr = ring * 10 + i;
            if chance(5, nr) < [0.0, 0.08, 0.24, 0.46][usize::from(worn.min(3))] {
                continue;
            }
            let lean = [-0.95, -0.32, 0.32, 0.95][ring as usize];
            let turn = ry(std::f32::consts::TAU * (i as f32 + ring as f32 * 0.5) / of as f32) * rx(-lean);
            let slip = 1.0 + gap * (0.4 + 1.6 * chance(9, nr));
            let at = turn * v(0.0, 0.0, 0.86) * slip * v(1.0, 1.12, 1.0);
            let loose = rz(gap * 5.0 * (chance(11, nr) - 0.5));
            let half = [v(0.36, 0.2, 0.07), v(0.27, 0.24, 0.08), v(0.27, 0.24, 0.08), v(0.34, 0.2, 0.07)][ring as usize];
            p.solid.block(at, half, 0.05, turn * loose, shade(coal, 0.8 + 0.6 * chance(3, nr)));
            // Hot rims show between the plates.
            p.glow.cuboid(at * 0.93, half * v(1.08, 1.1, 0.4), turn * loose, shade(fire(), 0.42));
        }
    }
    p.solid.grain(4, 0.1);
    p
}
/// Carved stones in a ring, a bowl under the Ember and the owner's cloths.
pub fn ember_ring(owner: u8) -> Parts {
    let mut p = Parts::default();
    let warm = ink(0xA98B7C);
    p.solid.lathe(
        Vec3::ZERO,
        &[(1.5, 0.0), (1.46, 0.16), (1.3, 0.2), (1.22, 0.34), (0.9, 0.38), (0.75, 0.28), (0.0, 0.24)],
        12,
        &[shade(warm, 0.7), warm, shade(warm, 0.8), shade(warm, 1.15), shade(warm, 0.6), ink(0x4A2B28)],
    );
    p.glow.plate(v(0.0, 0.3, 0.0), 0.68, 12, shade(fire_core(), 0.5), shade(fire(), 0.25));
    p.glow.ring(v(0.0, 0.035, 0.0), 1.9, 1.97, 24, shade(fire(), 0.35), shade(fire(), 0.35));
    for i in 0..8 {
        let at = round(i, 8, 2.28);
        let turn = ry(i as f32 / 8.0 * std::f32::consts::TAU);
        let tall = if i % 2 == 0 { 1.0 } else { 0.62 };
        let mut rock = Shape::default();
        rock.block(v(0.0, 0.12, 0.0), v(0.36, 0.14, 0.32), 0.05, I, shade(warm, 0.75));
        rock.block(v(0.0, 0.2 + 0.55 * tall, 0.0), v(0.25, 0.58 * tall, 0.2), 0.07, I, warm);
        rock.block(v(0.0, 0.28 + 1.12 * tall, 0.02), v(0.3, 0.1, 0.25), 0.05, I, shade(warm, 1.15));
        // Tips lean in towards the warmth.
        rock.bend(|q| q - v(0.0, 0.0, 0.16 * q.y * q.y));
        p.solid.put(&rock, at, turn, Vec3::ONE);
        // The carved sign on the inner side, lit from the Ember.
        for (x, y, w, h) in [(0.0, 0.75, 0.025, 0.2), (0.07, 0.82, 0.08, 0.022), (-0.07, 0.66, 0.08, 0.022)] {
            let y = y * tall + 0.1;
            p.glow.cuboid(at + turn * v(x, y, -0.21 - 0.16 * y * y), v(w, h * tall, 0.02), turn, shade(fire(), 0.7));
        }
        if i % 2 == 0 {
            p.solid.cuboid(at + turn * v(0.0, 0.86, 0.16), v(0.17, 0.36, 0.015), turn * rx(-0.2), livery(owner));
            p.metal.cuboid(at + turn * v(0.0, 1.22, 0.1), v(0.2, 0.03, 0.03), turn, brass());
            p.glow.lathe(at + turn * v(0.0, 1.5, -0.2), &[(0.0, 0.0), (0.09, 0.09), (0.0, 0.3)], 5, &[fire_core(), fire()]);
        }
    }
    p.finish(21)
}
/// A small coal that goes round the Ember.
pub fn ember_shard(nr: u8) -> Parts {
    let mut p = Parts::default();
    let r = 0.07 + 0.03 * f32::from(nr % 3);
    p.solid.block(Vec3::ZERO, v(r, r * 1.3, r * 0.8), r * 0.4, rz(0.5), ink(0x55363A));
    p.glow.block(Vec3::ZERO, v(r * 1.12, r * 0.5, r * 0.9), r * 0.2, rz(0.5), shade(fire(), 0.8));
    p
}

/// The hole of the Hollow Way: turning light, brighter inwards.
pub fn gate_hole() -> Parts {
    let mut p = Parts::default();
    let (deep, rim) = (ink(0xB06CFF), ink(0x1D4FD0));
    for i in 0..3 {
        let turn = ry(i as f32 / 3.0 * std::f32::consts::TAU);
        let mut last = [v(0.0, 0.0, 0.0); 2];
        for k in 0..9 {
            let t = k as f32 / 8.0;
            let (a, r) = (t * 3.4, 0.08 + t * 1.12);
            let wide = 0.34 * (1.0 - t * 0.5);
            let y = 0.12 - 0.1 * (1.0 - t);
            let now = [a, a + wide].map(|a| turn * v(a.sin() * r, y, a.cos() * r));
            if k > 0 {
                let c = shade(mix(ink(0xF2D8FF), if t < 0.5 { deep } else { rim }, (t * 1.6).min(1.0)), 0.9 - 0.5 * t);
                p.glow.quad_out([last[0], last[1], now[1], now[0]], Vec3::Y, c);
            }
            last = now;
        }
    }
    p.glow.plate(v(0.0, 0.0, 0.0), 1.2, 18, shade(deep, 0.45), shade(rim, 0.12));
    p
}
/// The crooked arch, with the rim of the hole. Looks along z.
pub fn gate_arch() -> Parts {
    let mut p = Parts::default();
    let rock = ink(0x7C76A8);
    for i in 0..14 {
        let turn = ry(i as f32 / 14.0 * std::f32::consts::TAU);
        let big = 0.75 + 0.5 * chance(31, i);
        p.solid.block(
            turn * v(0.0, 0.1 * big, 1.36),
            v(0.27, 0.16 * big, 0.2),
            0.06,
            turn * ry(0.3 * (chance(7, i) - 0.5)),
            shade(rock, 0.7 + 0.35 * chance(2, i)),
        );
    }
    // Stones of two crooked legs that nearly miss each other at the top.
    let steps = 13u32;
    let mut on = Vec::new();
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let a = (t - 0.5) * 3.35;
        on.push(v(a.sin() * 1.72 + 0.14 * (t * 9.0).sin(), a.cos() * 2.15 + 0.72 + 0.2 * (t * 5.0).sin(), 0.2 * (t * 7.0).cos()));
    }
    for (i, w) in on.windows(2).enumerate() {
        let i = i as u32;
        let turn = Quat::from_rotation_arc(Vec3::Y, (w[1] - w[0]).normalize_or(Vec3::Y));
        let fat = 0.3 - 0.1 * (i as f32 / 12.0 * std::f32::consts::PI).sin() + 0.06 * chance(15, i);
        p.solid.block(
            (w[0] + w[1]) / 2.0,
            v(fat, (w[1] - w[0]).length() * 0.55, fat * 0.95),
            0.08,
            turn,
            shade(rock, 0.8 + 0.4 * chance(8, i)),
        );
        if i % 2 == 1 {
            let c = if i % 4 == 1 { ink(0xB06CFF) } else { ink(0x5C8CFF) };
            p.glow.cuboid((w[0] + w[1]) / 2.0 + v(0.0, 0.0, 0.0), v(0.05, 0.09, fat + 0.02), turn, shade(c, 0.8));
        }
    }
    // Roots that came along from elsewhere.
    for side in [-1.0f32, 1.0] {
        let root = [
            v(side * 1.9, 0.0, 0.5),
            v(side * 1.95, 0.5, 0.25),
            v(side * 1.72, 1.2, 0.36),
            v(side * 1.95, 1.9, 0.1),
            v(side * 2.3, 2.3, 0.2),
        ];
        p.solid.tube(&root, 0.12, 0.02, 6, ink(0x6B8A5E));
    }
    p.finish(33)
}
/// A column of light over the hole, thin enough to look through.
pub fn gate_veil() -> Parts {
    let mut p = Parts::default();
    let none = [0.0, 0.0, 0.0, 1.0];
    for (r0, r1, high, c) in [(1.12, 0.8, 2.1, shade(ink(0x5C6CFF), 0.13)), (0.7, 0.34, 2.7, shade(ink(0xC08CFF), 0.17))] {
        for i in 0..14 {
            let wave = |i: u32| high * (0.75 + 0.25 * ((i % 14) as f32 * 2.7).sin());
            let (a, b) = (round(i, 14, 1.0), round(i + 1, 14, 1.0));
            let q = [a * r0, b * r0, b * r1 + v(0.0, wave(i + 1), 0.0), a * r1 + v(0.0, wave(i), 0.0)];
            p.spark.quad_of(q, [c, c, none, none]);
        }
    }
    p
}
/// Crystals that came through with it.
pub fn gate_stone(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = [ink(0x9A6CFF), ink(0x5C8CFF)][usize::from(nr) % 2];
    p.solid.block(v(0.0, 0.08, 0.0), v(0.36, 0.12, 0.3), 0.06, ry(f32::from(nr)), ink(0x4A4668));
    for i in 0..5u32 {
        let out = if i == 0 { Vec3::ZERO } else { round(i, 4, 0.2) };
        let h = if i == 0 { 1.15 } else { 0.4 + 0.35 * chance(34 + u32::from(nr), i) };
        let r = 0.07 + 0.09 * h;
        let mut one = Shape::default();
        one.lathe(Vec3::ZERO, &[(r * 0.7, 0.0), (r, h * 0.65), (0.0, h)], 6, &[shade(c, 0.09), shade(c, 0.3)]);
        one.grain(i, 0.35);
        p.glow.add(&one, out + v(0.0, 0.12, 0.0), Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + out * 1.7).normalize()), 1.0);
    }
    p.finish(35)
}
pub fn mote(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = [ink(0xB06CFF), ink(0x78B4FF), ink(0xF2D8FF)][usize::from(nr) % 3];
    p.glow.ball(Vec3::ZERO, Vec3::splat(0.035 + 0.012 * f32::from(nr % 3)), 5, shade(c, 0.9));
    p
}

/// A flame by itself, for braziers.
pub fn fire_drop(nr: u8) -> Parts {
    let mut p = Parts::default();
    let h = 0.36 + 0.05 * f32::from(nr % 3);
    flame(&mut p, Vec3::ZERO, h);
    flame(&mut p, v(0.06, 0.0, 0.03), h * 0.6);
    flame(&mut p, v(-0.05, 0.0, -0.04), h * 0.7);
    p
}
