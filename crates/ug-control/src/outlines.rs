//! See-through shapes that show what a click would do. No Bevy types but its numbers.

use bevy::math::{Quat, Vec3};
use ug_contract::{Device, TrapKind};
use ug_shape::{Ink, Shape};
use ug_view::{TILE, WALL};

pub fn alpha(c: Ink, a: f32) -> Ink {
    [c[0], c[1], c[2], a]
}
/// Colours of the previews.
pub mod hue {
    pub const DIG: u32 = 0xFFB648;
    pub const UNDIG: u32 = 0x7FA6C9;
    pub const GOOD: u32 = 0x7CE38B;
    pub const BAD: u32 = 0xF0553A;
    pub const SELL: u32 = 0xFF8A5C;
    pub const SPELL: u32 = 0xB58CFF;
    pub const PLAIN: u32 = 0xFFE9C2;
}

/// A flat rectangle that looks up.
pub fn plate(s: &mut Shape, x: [f32; 2], z: [f32; 2], y: f32, c: Ink) {
    s.quad([Vec3::new(x[0], y, z[0]), Vec3::new(x[0], y, z[1]), Vec3::new(x[1], y, z[1]), Vec3::new(x[1], y, z[0])], c);
}
/// Its border, `wide` metres inwards.
pub fn frame(s: &mut Shape, x: [f32; 2], z: [f32; 2], y: f32, wide: f32, c: Ink) {
    plate(s, x, [z[0], z[0] + wide], y, c);
    plate(s, x, [z[1] - wide, z[1]], y, c);
    plate(s, [x[0], x[0] + wide], [z[0] + wide, z[1] - wide], y, c);
    plate(s, [x[1] - wide, x[1]], [z[0] + wide, z[1] - wide], y, c);
}
/// Only its corners, for a look without a promise.
pub fn corners(s: &mut Shape, x: [f32; 2], z: [f32; 2], y: f32, wide: f32, long: f32, c: Ink) {
    for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let (sx, sz) = (if a == 0 { 1.0 } else { -1.0 }, if b == 0 { 1.0 } else { -1.0 });
        let span = |from: f32, by: f32| [from.min(from + by), from.max(from + by)];
        plate(s, span(x[a], sx * long), span(z[b], sz * wide), y, c);
        plate(s, span(x[a], sx * wide), span(z[b] + sz * wide, sz * (long - wide)), y, c);
    }
}
/// The four sides of a block; bright at the top, fading downwards. `open` says at which sides one sees them: north, east, south, west.
pub fn skirt(s: &mut Shape, middle: Vec3, open: [bool; 4], c: Ink) {
    // Clear of the lumps in the wall.
    let h = TILE * 0.5 + 0.21;
    for (nr, _) in open.into_iter().enumerate().filter(|(_, o)| *o) {
        let turn = Quat::from_rotation_y(-(nr as f32) * std::f32::consts::FRAC_PI_2);
        let at = |x: f32, y: f32| middle + turn * Vec3::new(x, y, -h);
        let (top, foot) = (alpha(c, c[3] * 1.3), alpha(c, 0.0));
        s.quad_of([at(h, 0.02), at(-h, 0.02), at(-h, WALL + 0.26), at(h, WALL + 0.26)], [foot, foot, top, top]);
    }
}
/// A ring on the floor from radius to radius, each with its colour.
pub fn ring(s: &mut Shape, middle: Vec3, r: [f32; 2], sides: u32, c: [Ink; 2]) {
    dashes(s, middle, r, sides, 1, 1, c);
}
/// The same with gaps: of every `of` pieces only the first `on` are there.
pub fn dashes(s: &mut Shape, middle: Vec3, r: [f32; 2], sides: u32, on: u32, of: u32, c: [Ink; 2]) {
    for i in (0..sides).filter(|i| i % of < on) {
        piece(s, middle, r, i, sides, c);
    }
}
fn piece(s: &mut Shape, middle: Vec3, r: [f32; 2], nr: u32, sides: u32, c: [Ink; 2]) {
    let at = |i: u32, r: f32| {
        let a = i as f32 / sides as f32 * std::f32::consts::TAU;
        middle + Vec3::new(a.sin(), 0.0, a.cos()) * r
    };
    s.quad_of([at(nr, r[0]), at(nr, r[1]), at(nr + 1, r[1]), at(nr + 1, r[0])], [c[0], c[1], c[1], c[0]]);
}

/// The rough form of a door or trap. `across`: the way through the door goes east and west.
pub fn device(s: &mut Shape, what: Device, foot: Vec3, across: bool, c: Ink) {
    let (body, light) = (alpha(c, 0.45), alpha(c, 0.75));
    let turn = Quat::from_rotation_y(if across { std::f32::consts::FRAC_PI_2 } else { 0.0 });
    let mut block = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32, c: Ink| {
        s.cuboid(foot + turn * Vec3::new(x, y, z), Vec3::new(hx, hy, hz), turn, c);
    };
    match what {
        Device::Door(_) => {
            block(-0.86, 1.05, 0.0, 0.12, 1.05, 0.2, light);
            block(0.86, 1.05, 0.0, 0.12, 1.05, 0.2, light);
            block(0.0, 2.2, 0.0, 0.98, 0.12, 0.2, light);
            block(0.0, 1.0, 0.0, 0.72, 1.0, 0.07, body);
        }
        Device::Trap(TrapKind::Boulder) => s.ball(foot + Vec3::Y * 0.8, Vec3::splat(0.75), 14, body),
        Device::Trap(TrapKind::Gong) => {
            block(-0.6, 0.75, 0.0, 0.07, 0.75, 0.07, light);
            block(0.6, 0.75, 0.0, 0.07, 0.75, 0.07, light);
            block(0.0, 1.5, 0.0, 0.7, 0.07, 0.07, light);
            s.taper(foot + turn * Vec3::new(0.0, 0.85, -0.05), foot + turn * Vec3::new(0.0, 0.85, 0.05), 0.45, 0.45, 16, body);
        }
        Device::Trap(_) => {
            s.taper(foot, foot + Vec3::Y * 0.12, 0.72, 0.6, 8, body);
            s.taper(foot + Vec3::Y * 0.12, foot + Vec3::Y * 0.4, 0.28, 0.12, 8, light);
        }
    }
}
/// A pole with a pennant.
pub fn flag(s: &mut Shape, foot: Vec3, c: Ink) {
    s.taper(foot, foot + Vec3::Y * 2.6, 0.06, 0.04, 6, alpha(c, 0.9));
    let at = |x: f32, y: f32| foot + Vec3::new(x, y, 0.0);
    s.quad([at(0.05, 1.7), at(0.7, 1.8), at(0.7, 2.4), at(0.05, 2.5)], alpha(c, 0.7));
    s.tri([at(0.7, 1.8), at(1.3, 2.1), at(0.7, 2.4)], alpha(c, 0.7));
}
