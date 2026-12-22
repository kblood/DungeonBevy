//! Small pieces: nuggets, crystals, stones, torches, banners, mushrooms.

use crate::look::{LampAt, Parts, hash, mix, owner_ink};
use crate::vec::{Quat, Vec3};
use ug_contract::Keeper;
use ug_shape::{Ink, Shape, ink, shade};

/// Where the painted light on things that shine by themselves comes from: without it they would have no shape.
const PAINTED_LIGHT: Vec3 = Vec3::new(0.35, 0.8, 0.48);

/// An eight-sided lump, pulled out of shape by its number.
fn lump(into: &mut Shape, at: Vec3, size: f32, nr: i32, ink_of: impl Fn(Vec3) -> Ink) {
    let r = |k: i32| hash(nr, 500 + k, 7);
    let turn = Quat::from_rotation_y(r(0) * 6.3) * Quat::from_rotation_x(r(1) * 2.0 - 1.0);
    let tip = |v: Vec3, k: i32| at + turn * (v * size * (0.7 + 0.6 * r(k)));
    let (up, down) = (tip(Vec3::Y * 0.85, 2), tip(Vec3::NEG_Y * 0.85, 3));
    let ring = [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z];
    let ring: [Vec3; 4] = std::array::from_fn(|i| tip(ring[i], 4 + i as i32));
    for i in 0..4 {
        let (a, b) = (ring[i], ring[(i + 1) % 4]);
        for p in [[a, b, up], [b, a, down]] {
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
            into.tri(p, ink_of(n));
        }
    }
}

/// A nugget. Most are polished metal; some shine a little by themselves, so that a seam is found in the dark.
pub fn gold(out: &mut Parts, at: Vec3, size: f32, nr: i32, sight: f32) {
    let k = hash(nr, 1, 3);
    if k < 0.10 {
        // The glow material is three times white; so this is a warm yellow just under the bloom, with a few sparks over it.
        let c = shade(if k < 0.04 { [0.80, 0.52, 0.14, 1.0] } else { [0.36, 0.21, 0.04, 1.0] }, sight);
        lump(&mut out.glow, at, if k < 0.04 { size * 0.5 } else { size }, nr, |n| shade(c, 0.45 + 0.75 * n.dot(PAINTED_LIGHT).max(0.0)));
    } else {
        let c = shade(mix(ink(0xFFC23A), ink(0xE88E1E), hash(nr, 2, 3)), sight);
        lump(&mut out.metal, at, size, nr, |_| c);
    }
}
pub fn stone(into: &mut Shape, at: Vec3, size: f32, nr: i32, c: Ink) {
    lump(into, at, size, nr, |n| shade(c, 0.85 + 0.25 * n.y));
}

/// A five-sided crystal with a point; every face has its own light.
pub fn crystal(into: &mut Shape, foot: Vec3, way: Vec3, long: f32, r: f32, nr: i32) {
    let inks = [[0.10, 0.42, 0.62, 1.0], [0.34, 0.14, 0.62, 1.0], [0.62, 0.14, 0.44, 1.0], [0.08, 0.5, 0.42, 1.0]];
    let c: Ink = inks[(hash(nr, 9, 2) * 4.0) as usize % 4];
    let turn = Quat::from_rotation_arc(Vec3::Y, way);
    let rim = |i: i32, by: f32| {
        let a = i as f32 / 5.0 * std::f32::consts::TAU;
        turn * Vec3::new(a.sin() * by, 0.0, a.cos() * by)
    };
    let (neck, tip) = (foot + way * long * 0.7, foot + way * long);
    for i in 0..5 {
        let (a, b) = (rim(i, r), rim(i + 1, r));
        let light = 0.3 + 0.8 * (a + b).normalize_or(Vec3::Y).dot(PAINTED_LIGHT).max(0.0);
        let (low, high) = (shade(c, light * 0.45), shade(c, light));
        into.quad_of([foot + a * 0.8, foot + b * 0.8, neck + b, neck + a], [low, low, high, high]);
        into.tri([neck + a, neck + b, tip], shade(c, light * 1.7));
    }
}

/// A torch on a wall; `n` looks away from the wall.
pub fn torch(out: &mut Parts, at: Vec3, n: Vec3, seen: bool) {
    let foot = at + n * 0.05;
    let cup = at + n * 0.27 + Vec3::Y * 0.36;
    let turn = Quat::from_rotation_arc(Vec3::Z, n);
    out.metal.cuboid(at + n * 0.03 + Vec3::Y * 0.02, Vec3::new(0.09, 0.15, 0.03), turn, ink(0x4B4A52));
    out.solid.taper(foot, cup, 0.035, 0.05, 5, ink(0x6B4526));
    out.metal.taper(cup - Vec3::Y * 0.03, cup + Vec3::Y * 0.09, 0.055, 0.105, 6, ink(0x5A5760));
    if seen {
        // The light hangs well before the wall: close to it, it would burn a white spot into the stones.
        out.lamps.push(LampAt {
            at: cup + n * 0.75 + Vec3::Y * 0.3,
            ink: ink(0xFFBE78),
            reach: 8.5,
            power: 1.25,
            flicker: 0.45,
            flame: Some(cup + Vec3::Y * 0.06),
        });
    }
}

/// A flame from its foot at zero, one metre is its height at rest: broad and nearly white low down, orange at the edge and the tip.
pub fn flame() -> Shape {
    let mut out = Shape::default();
    let rows: [(f32, f32, Ink); 5] = [
        (0.0, 0.10, [0.85, 0.22, 0.03, 1.0]),
        (0.16, 0.21, [1.10, 0.50, 0.08, 1.0]),
        (0.36, 0.20, [1.30, 0.80, 0.24, 1.0]),
        (0.64, 0.11, [1.20, 0.55, 0.10, 1.0]),
        (1.0, 0.0, [0.95, 0.28, 0.03, 1.0]),
    ];
    let sides = 6;
    let at = |row: usize, i: usize| {
        let (y, r, _) = rows[row];
        // The rows are turned against each other: a flame is no pillar.
        let a = (i as f32 + row as f32 * 0.35) / sides as f32 * std::f32::consts::TAU;
        Vec3::new(a.sin() * r, y, a.cos() * r)
    };
    for row in 0..rows.len() - 1 {
        for i in 0..sides {
            let (low, high) = (rows[row].2, rows[row + 1].2);
            out.quad_of([at(row, i), at(row, i + 1), at(row + 1, i + 1), at(row + 1, i)], [low, low, high, high]);
        }
    }
    out
}

/// Light in the air round a flame: a disc that looks along +z, bright in the middle, nothing at its rim. To be added to the picture.
pub fn halo() -> Shape {
    let mut out = Shape::default();
    let rings: [(f32, f32); 5] = [(0.0, 0.62), (0.16, 0.34), (0.36, 0.13), (0.65, 0.035), (1.0, 0.0)];
    let sides = 20;
    let at = |r: f32, i: usize| {
        let a = i as f32 / sides as f32 * std::f32::consts::TAU;
        Vec3::new(-a.sin(), a.cos(), 0.0) * r
    };
    for pair in rings.windows(2) {
        let ((r0, b0), (r1, b1)) = (pair[0], pair[1]);
        let c = |b: f32| [b, b * 0.50, b * 0.15, 1.0];
        for i in 0..sides {
            out.quad_of([at(r0, i), at(r1, i), at(r1, i + 1), at(r0, i + 1)], [c(b0), c(b1), c(b1), c(b0)]);
        }
    }
    out
}

/// Cloth in the owner's colour, hanging from a pole, with a light sign. `e` is to the right of who looks at it.
pub fn banner(out: &mut Parts, top: Vec3, e: Vec3, n: Vec3, owner: Keeper, by: f32, nr: i32) {
    let cloth = shade(owner_ink(owner), by);
    let turn = Quat::from_rotation_arc(Vec3::Z, n);
    out.metal.cuboid(top + n * 0.1, Vec3::new(0.46, 0.03, 0.03), turn, ink(0xB98A3E));
    let wave = |u: f32, y: f32| {
        let bend = (u * 5.0 + y * 3.0 + hash(nr, 3, 1) * 6.0).sin() * 0.035;
        top + e * u - Vec3::Y * y + n * (0.12 + bend)
    };
    let cols = [-0.38, -0.13, 0.13, 0.38];
    for c in 0..3 {
        for row in 0..4 {
            let (y0, mut y1) = (row as f32 * 0.27, (row + 1) as f32 * 0.27);
            let mut y2 = y1;
            if row == 3 {
                // A swallow's tail.
                (y1, y2) = ([1.24, 0.98, 0.98][c], [0.98, 0.98, 1.24][c]);
            }
            let fold = if c == 1 { 0.82 } else { 1.0 } * (1.08 - 0.1 * row as f32);
            let edge = if row == 0 { ink(0xE9D9A8) } else { cloth };
            out.solid.quad([wave(cols[c], y1), wave(cols[c + 1], y2), wave(cols[c + 1], y0), wave(cols[c], y0)], shade(edge, fold));
        }
    }
    let at = |u: f32, y: f32| wave(u, y) + n * 0.012;
    let pale = shade(ink(0xF4E7BE), by);
    out.solid.quad([at(0.0, 0.88), at(0.15, 0.62), at(0.0, 0.36), at(-0.15, 0.62)], pale);
    out.solid.quad([at(0.0, 0.74) + n * 0.01, at(0.07, 0.62) + n * 0.01, at(0.0, 0.5) + n * 0.01, at(-0.07, 0.62) + n * 0.01], cloth);
}

pub fn mushroom(out: &mut Parts, at: Vec3, high: f32, sight: f32) {
    let head = at + Vec3::Y * high;
    out.solid.taper(at, head, high * 0.13, high * 0.1, 5, shade(ink(0xCDBFA0), sight));
    let c = if hash((at.x * 9.0) as i32, 4, (at.z * 9.0) as i32) < 0.6 { [0.03, 0.30, 0.24, 1.0] } else { [0.28, 0.11, 0.34, 1.0] };
    out.glow.taper(head - Vec3::Y * high * 0.08, head + Vec3::Y * high * 0.14, high * 0.42, high * 0.24, 6, shade(c, sight * 0.7));
    out.glow.taper(head + Vec3::Y * high * 0.14, head + Vec3::Y * high * 0.3, high * 0.24, 0.0, 6, shade(c, sight));
}
