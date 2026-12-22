//! Small things that figures of the film carry.

use crate::sets::v;
use bevy::math::{Quat, Vec3};
use ug_props::{Model, Parts};
use ug_shape::{Ink, chance, ink, shade};

const I: Quat = Quat::IDENTITY;

/// Held at the origin, burning at [`FLAME`].
pub fn torch() -> Parts {
    let mut p = Parts::default();
    p.solid.taper(v(0.0, -0.34, 0.0), v(0.0, 0.3, 0.0), 0.026, 0.038, 7, ink(0x8A5C36));
    p.solid.lathe(v(0.0, 0.26, 0.0), &[(0.04, 0.0), (0.075, 0.05), (0.07, 0.17), (0.03, 0.2), (0.0, 0.19)], 8, &[ink(0xC8B08A), ink(0x6A4A34), ink(0x2A1C18)]);
    p.metal.lathe(v(0.0, 0.26, 0.0), &[(0.05, 0.0), (0.06, 0.02), (0.05, 0.04)], 8, &[ink(0xC89A4A)]);
    p
}
pub const FLAME: Vec3 = Vec3::new(0.0, 0.42, 0.0);

/// A sheet in the xy plane whose drawing looks to +z: rooms, a way through them, a cross, and arrows for the draught.
pub fn map() -> Parts {
    let mut p = Parts::default();
    let paper: Ink = ink(0xEBD3A0);
    let n = 6;
    let at = |i: i32, k: i32, z: f32| {
        let (x, y) = ((i as f32 / n as f32 - 0.5) * 0.46, (k as f32 / n as f32 - 0.5) * 0.36);
        let ragged = if i == 0 || i == n || k == 0 || k == n { 0.012 * (chance(3, (i * 9 + k) as u32) - 0.5) } else { 0.0 };
        v(x + ragged, y + ragged, z + 0.05 * (x * 5.0).powi(2) + 0.012 * (y * 14.0).sin())
    };
    for i in 0..n {
        for k in 0..n {
            let c = shade(paper, 0.86 + 0.16 * chance(5, (i * 9 + k) as u32));
            p.solid.quad([at(i, k, 0.0), at(i + 1, k, 0.0), at(i + 1, k + 1, 0.0), at(i, k + 1, 0.0)], c);
            p.solid.quad([at(i, k + 1, -0.004), at(i + 1, k + 1, -0.004), at(i + 1, k, -0.004), at(i, k, -0.004)], shade(c, 0.8));
        }
    }
    let pen = |p: &mut Parts, a: (f32, f32), b: (f32, f32), c: u32, wide: f32| {
        let bow = |(x, y): (f32, f32)| v(x, y, 0.006 + 0.05 * (x * 5.0).powi(2) + 0.012 * (y * 14.0).sin());
        let (a, b) = (bow(a), bow(b));
        let mid = (a + b) / 2.0;
        let way = b - a;
        p.solid.cuboid(mid, v(way.length() / 2.0 + wide / 2.0, wide / 2.0, 0.002), Quat::from_rotation_z(way.y.atan2(way.x)), ink(c));
    };
    let brown = 0x5A3220;
    // Rooms: left, right, bottom, top.
    for (l, r, b, t) in [(-0.19, -0.09, -0.12, -0.03), (-0.04, 0.05, -0.02, 0.09), (0.1, 0.19, -0.13, -0.02), (0.11, 0.18, 0.05, 0.13)] {
        for (from, to) in [((l, b), (r, b)), ((r, b), (r, t)), ((r, t), (l, t)), ((l, t), (l, b))] {
            pen(&mut p, from, to, brown, 0.007);
        }
    }
    let way = [(-0.2, -0.155), (-0.14, -0.08), (-0.09, 0.0), (0.0, 0.03), (0.07, 0.0), (0.12, -0.05), (0.15, 0.02), (0.145, 0.085)];
    for w in way.windows(2) {
        let mid = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
        pen(&mut p, w[0], mid, 0xB03A24, 0.008);
    }
    pen(&mut p, (0.12, 0.062), (0.17, 0.112), 0xC02818, 0.013);
    pen(&mut p, (0.12, 0.112), (0.17, 0.062), 0xC02818, 0.013);
    // Top left: a face with three heads, crossed out by an earlier owner.
    for x in [-0.17, -0.13, -0.09] {
        pen(&mut p, (x - 0.012, 0.09), (x + 0.012, 0.09), brown, 0.022);
        pen(&mut p, (x - 0.012, 0.11), (x - 0.012, 0.118), brown, 0.007);
        pen(&mut p, (x + 0.012, 0.11), (x + 0.012, 0.118), brown, 0.007);
    }
    p
}

pub fn coin() -> Parts {
    let mut p = Parts::default();
    p.metal.lathe(v(0.0, -0.01, 0.0), &[(0.0, 0.0), (0.06, 0.0), (0.066, 0.01), (0.06, 0.02), (0.0, 0.02)], 14, &[ink(0xFFC83C)]);
    p.glow.block(v(0.0, 0.014, 0.0), v(0.022, 0.002, 0.022), 0.001, I, shade(ink(0xFFD060), 0.4));
    p
}

/// Two eyes that look to +z, `wide` apart.
pub fn eyes(c: u32) -> Parts {
    let mut p = Parts::default();
    for x in [-1.0f32, 1.0] {
        p.glow.ball(v(x * 0.105, 0.0, 0.0), v(0.062, 0.05, 0.03), 10, shade(ink(c), 1.25));
        p.solid.ball(v(x * 0.095, 0.0, 0.026), v(0.012, 0.04, 0.012), 6, ink(0x100810));
    }
    p
}

/// What she wore: steel with a yellow crest. The skeleton's head is at the origin, its eyes to +z.
pub fn helmet() -> Parts {
    let mut p = Parts::default();
    let steel = ink(0xB8C0D4);
    p.metal.lathe(v(0.0, 0.1, -0.02), &[(0.25, 0.0), (0.262, 0.03), (0.25, 0.06), (0.235, 0.16), (0.16, 0.27), (0.0, 0.32)], 14, &[ink(0xE0A83C), ink(0xE0A83C), steel, steel, shade(steel, 1.1)]);
    p.metal.block(v(0.0, 0.08, 0.235), v(0.025, 0.1, 0.02), 0.008, I, ink(0xE0A83C));
    for i in 0..7 {
        let a = -0.5 + 0.38 * i as f32;
        let from = v(0.0, 0.14 + 0.28 * a.cos(), -0.02 - 0.27 * a.sin());
        let out = v(0.0, a.cos(), -a.sin() - 0.25).normalize();
        p.solid.ball(from + out * 0.07, v(0.045, 0.1, 0.09), 7, shade(ink(0xF4C83C), 0.85 + 0.05 * i as f32));
    }
    p.solid.soft(60.0);
    p.metal.soft(40.0);
    p
}

/// Hangs from the shoulders at the origin, down behind.
pub fn cape() -> Parts {
    let mut p = Parts::default();
    let (blue, gold) = (ink(0x3C62B4), ink(0xE0A83C));
    let at = |i: i32, k: i32, back: f32| {
        let (u, d) = (i as f32 / 6.0 * 2.0 - 1.0, k as f32 / 6.0);
        let wide = 0.24 + 0.1 * d;
        v(u * wide, 0.06 - 0.72 * d - 0.03 * (i % 2) as f32 * d, back - 0.1 - 0.12 * d - 0.05 * (1.0 - u * u) + 0.03 * (u * 9.0).sin() * d)
    };
    for i in 0..6 {
        for k in 0..6 {
            let c = if k == 5 { gold } else { shade(blue, 0.85 + 0.12 * (i % 2) as f32) };
            p.solid.quad([at(i, k, 0.0), at(i, k + 1, 0.0), at(i + 1, k + 1, 0.0), at(i + 1, k, 0.0)], c);
            p.solid.quad([at(i + 1, k, -0.012), at(i + 1, k + 1, -0.012), at(i, k + 1, -0.012), at(i, k, -0.012)], c);
        }
    }
    p
}

/// Held at the origin, its head up.
pub fn pick() -> Parts {
    let mut p = Parts::default();
    p.solid.taper(v(0.0, -0.42, 0.0), v(0.0, 0.5, 0.0), 0.026, 0.034, 7, ink(0xA9713F));
    let bow: Vec<Vec3> = (0..=6).map(|i| (i as f32 / 6.0 - 0.5) * 2.0).map(|u| v(0.0, 0.5 - 0.13 * u * u, u * 0.36)).collect();
    p.metal.tube(&bow[0..4], 0.012, 0.05, 6, ink(0x9AA2B8));
    p.metal.tube(&bow[3..], 0.05, 0.012, 6, ink(0x9AA2B8));
    p.metal.block(v(0.0, 0.5, 0.0), v(0.05, 0.06, 0.07), 0.015, I, ink(0x6E7488));
    p
}

/// The gate of the hall: [`Model::Bars`] would let a goblin jump over it.
pub fn portcullis() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x7C8298);
    for i in 0..7 {
        let x = -1.08 + 0.36 * i as f32;
        p.metal.taper(v(x, 0.12, 0.0), v(x, 2.9, 0.0), 0.05, 0.05, 6, c);
        p.metal.taper(v(x, 0.16, 0.0), v(x, 0.0, 0.0), 0.07, 0.0, 4, shade(c, 1.3));
    }
    for y in [0.5, 1.15, 1.8, 2.45] {
        p.metal.block(v(0.0, y, 0.0), v(1.2, 0.05, 0.06), 0.015, I, shade(c, 0.85));
    }
    p
}

pub fn flame() -> Parts {
    Model::Fire(0).build()
}
