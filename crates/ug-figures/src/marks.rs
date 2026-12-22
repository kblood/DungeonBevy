//! Flat marks on the floor under a creature: a soft shadow and a ring in the colour of its keeper. No engine.

use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::Keeper;
use ug_shape::{Ink, Shape, ink};

/// The same colours as the banners and trims of `ug-terrain`, a little brighter: they lie in the dark.
pub fn owner(k: Keeper) -> Ink {
    ink(match k.0 {
        0 => 0x2FE0CC,
        1 => 0xF0523F,
        2 => 0xB377F5,
        3 => 0xCBE04A,
        4 => 0x6FA2FF,
        _ => 0x8A8078,
    })
}
pub fn faint(c: Ink, alpha: f32) -> Ink {
    [c[0], c[1], c[2], alpha]
}

const SIDES: u32 = 14;

pub struct Ring {
    /// Relative to the middle of the mesh.
    pub at: Vec3,
    pub r: f32,
    pub yaw: f32,
    /// Metres over the floor: the shadow fades with it.
    pub high: f32,
    pub ink: Ink,
    pub worker: bool,
    pub hover: bool,
}

pub fn ring(s: &mut Shape, m: &Ring) {
    let rim = |i: u32, r: f32| {
        let a = i as f32 / SIDES as f32 * TAU + m.yaw;
        m.at + Vec3::new(a.sin() * r, 0.0, a.cos() * r)
    };
    let shadow = m.r * 1.25;
    let dark = [0.0, 0.0, 0.004, 0.5 / (1.0 + m.high * 1.5)];
    let none = [0.0, 0.0, 0.004, 0.0];
    for i in 0..SIDES {
        fan(s, [m.at, rim(i, shadow), rim(i + 1, shadow)], [dark, none, none]);
    }
    // `ug-control` lays its own turning ring round the one under the mouse; here it only gets brighter.
    let (r, wide, strength) = if m.worker && !m.hover { (m.r * 1.05, 0.045, 0.45) } else { (m.r * 1.1, 0.06, 0.72) };
    let up = Vec3::Y * 0.012;
    let c = if m.hover { [m.ink[0] + 0.3, m.ink[1] + 0.3, m.ink[2] + 0.3, 0.95] } else { faint(m.ink, strength) };
    for i in 0..SIDES {
        band(s, [rim(i, r) + up, rim(i, r + wide) + up, rim(i + 1, r + wide) + up, rim(i + 1, r) + up], [c; 4]);
    }
    // A small arrow shows where it looks: from above that is not always plain.
    if !m.worker {
        let (ahead, side) = (Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()), Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin()));
        let foot = m.at + up + ahead * (r + wide * 0.5);
        fan(s, [foot + side * 0.1, foot + ahead * 0.15, foot - side * 0.1], [c; 3]);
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
