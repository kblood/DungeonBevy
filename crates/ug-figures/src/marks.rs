//! Flat marks on the floor under a creature: a soft shadow and a ring in the colour of its keeper. No engine.

use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::Keeper;
use ug_shape::{Ink, Shape, ink};

/// The colours of `ug_contract::COLOURS`, a little brighter: they lie in the dark. Heroes keep their warm colour: whoever comes to
/// fight is no friend.
pub fn owner(k: Keeper) -> Ink {
    let colours = ug_contract::COLOURS;
    match k.0 {
        0..=3 => ink(lit(colours[usize::from(k.0)])),
        4 => ink(0xFF7A3C),
        _ => ink(colours[colours.len() - 1]),
    }
}
/// A colour of the table a seventh brighter in each channel.
fn lit(c: u32) -> u32 {
    let one = |shift: u32| (((c >> shift) & 255) as f32 * 1.15).min(255.0) as u32;
    (one(16) << 16) | (one(8) << 8) | one(0)
}
pub fn faint(c: Ink, alpha: f32) -> Ink {
    [c[0], c[1], c[2], alpha]
}

pub struct Ring {
    /// Relative to the middle of the mesh.
    pub at: Vec3,
    pub r: f32,
    pub yaw: f32,
    /// Metres over the floor: the shadow fades with it.
    pub high: f32,
    pub ink: Ink,
    pub worker: bool,
    /// Fights against me.
    pub foe: bool,
    pub hover: bool,
    /// Metres from the eye.
    pub far: f32,
}

/// A place on a circle that is made of so many sides.
fn round(at: Vec3, yaw: f32, sides: u32, i: u32, r: f32) -> Vec3 {
    let a = i as f32 / sides as f32 * TAU + yaw;
    at + Vec3::new(a.sin() * r, 0.0, a.cos() * r)
}
/// Dark under the feet and soft towards the edge, wider and paler the higher it flies.
pub fn shadow(s: &mut Shape, at: Vec3, r: f32, high: f32, sides: u32) {
    let rim = |i: u32, r: f32| round(at, 0.0, sides, i, r);
    let lift = 1.0 / (1.0 + high * 1.5);
    let shade = |alpha: f32| [0.0, 0.0, 0.004, alpha * lift];
    let (core, soft) = (r * (0.62 + 0.3 * high.min(1.5)), r * (1.45 + 0.4 * high.min(1.5)));
    let (dark, mid, none) = (shade(0.78), shade(0.60), shade(0.0));
    for i in 0..sides {
        fan(s, [at, rim(i, core), rim(i + 1, core)], [dark, mid, mid]);
        band(s, [rim(i, core), rim(i, soft), rim(i + 1, soft), rim(i + 1, core)], [mid, none, none, mid]);
    }
}

pub fn ring(s: &mut Shape, m: &Ring) {
    // Round near by, simple far away.
    let sides = if m.far < 14.0 { 28 } else { 18 };
    let rim = |i: u32, r: f32| round(m.at, m.yaw, sides, i, r);
    shadow(s, m.at, m.r, m.high, sides);
    // A thin line that is as thin on the screen from anywhere, with a soft inner edge.
    // `ug-control` lays its own turning ring round the one under the mouse; here it only gets brighter.
    let thin = (m.far / 18.0).clamp(0.5, 1.9);
    let (r, wide, strength) = match () {
        _ if m.foe => (m.r * 1.12, 0.055 * thin, 0.92),
        _ if m.worker && !m.hover => (m.r * 1.05, 0.022 * thin, 0.42),
        _ => (m.r * 1.12, 0.032 * thin, 0.66),
    };
    let up = Vec3::Y * 0.012;
    let c = if m.hover { [m.ink[0] + 0.3, m.ink[1] + 0.3, m.ink[2] + 0.3, 0.95] } else { faint(m.ink, strength) };
    let soft = [c[0], c[1], c[2], 0.0];
    for i in 0..sides {
        band(s, [rim(i, r) + up, rim(i, r + wide) + up, rim(i + 1, r + wide) + up, rim(i + 1, r) + up], [c; 4]);
        band(s, [rim(i, r - wide * 2.5) + up, rim(i, r) + up, rim(i + 1, r) + up, rim(i + 1, r - wide * 2.5) + up], [
            soft,
            faint(c, c[3] * 0.4),
            faint(c, c[3] * 0.4),
            soft,
        ]);
    }
    // A small arrow shows where it looks: from above that is not always plain.
    if !m.worker {
        let (ahead, side) = (Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()), Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin()));
        let foot = m.at + up + ahead * (r + wide * 0.5);
        let big = 0.6 + 0.4 * thin;
        fan(s, [foot + side * 0.08 * big, foot + ahead * 0.12 * big, foot - side * 0.08 * big], [c; 3]);
    }
}

/// A triangle and a square with a colour for each corner, without the arithmetic of `Shape` for normals nobody looks at.
fn fan(s: &mut Shape, p: [Vec3; 3], c: [Ink; 3]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        push(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2]);
}
pub fn band(s: &mut Shape, p: [Vec3; 4], c: [Ink; 4]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        push(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}
pub fn push(s: &mut Shape, p: Vec3, c: Ink) {
    s.places.push(p.into());
    s.normals.push([0.0, 1.0, 0.0]);
    s.colours.push(c);
}
