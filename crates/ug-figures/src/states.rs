//! Small solid shapes round a creature that say what ails or helps it: fire, ice, poison and so on. They go into the same mesh as the
//! signs, so that a hundred burning ones cost one draw. No engine.

use crate::marks::{band, faint, push};
use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::Status;
use ug_shape::{Ink, Shape, ink};

pub struct Ailing {
    /// At the feet, relative to the middle of the mesh.
    pub at: Vec3,
    pub r: f32,
    pub tall: f32,
    /// Seconds, another start for each creature.
    pub t: f32,
}
/// 0 to 1, evenly spread over small numbers.
fn spread(i: u32) -> f32 {
    (i as f32 * 0.618_034).fract()
}

pub fn draw(s: &mut Shape, a: &Ailing, status: Status) {
    let round = |i: f32, n: f32, r: f32, y: f32, turn: f32| {
        let w = i / n * TAU + turn;
        a.at + Vec3::new(w.sin() * r, y, w.cos() * r)
    };
    match status {
        Status::Burn => {
            for i in 0..7u32 {
                let life = (a.t * 1.5 + spread(i)).fract();
                let foot = round(i as f32, 7.0, a.r * (0.95 - 0.45 * life), a.tall * (0.08 + 0.75 * life), a.t * 0.7);
                let big = (0.13 + 0.05 * spread(i + 3)) * (1.0 - life * 0.75) * (0.6 + a.r);
                let c = [2.2, 0.35 + 1.0 * (1.0 - life), 0.06, 0.9 * (1.0 - life * life)];
                spike(s, foot, Vec3::new(0.0, big * 2.8, 0.0), big, c);
            }
        }
        Status::Slow => {
            // Ice has grown round its feet.
            for i in 0..8u32 {
                let foot = round(i as f32 + 0.4 * spread(i), 8.0, a.r * (0.75 + 0.35 * spread(i + 5)), 0.0, 0.0);
                let out = (foot - a.at) * 0.35;
                let high = (0.22 + 0.3 * spread(i + 1)) * (0.6 + a.r);
                spike(s, foot, out + Vec3::Y * high, 0.1 * (0.7 + a.r), [0.45, 0.85, 1.35, 0.72]);
            }
        }
        Status::Poison => {
            for i in 0..6u32 {
                let life = (a.t * 0.55 + spread(i)).fract();
                let at = round(i as f32, 6.0, a.r * 0.8, a.tall * (0.25 + 0.9 * life), a.t * 0.4);
                gem(s, at, (0.05 + 0.05 * spread(i + 2)) * (1.0 - (life * 2.0 - 1.0).powi(4)), [0.32, 1.0, 0.16, 0.8]);
            }
        }
        Status::Stun => {
            for i in 0..4u32 {
                star(
                    s,
                    round(i as f32, 4.0, 0.2 + a.r * 0.6, a.tall + 0.12 + 0.04 * (a.t * 4.0 + i as f32).sin(), a.t * 3.4),
                    0.11,
                    ink(0xFFE066),
                );
            }
        }
        Status::Blind => {
            for i in 0..6u32 {
                let turn = a.t * if i % 2 == 0 { 1.6 } else { -1.2 };
                gem(s, round(i as f32, 6.0, 0.15 + a.r * 0.45, a.tall * 0.88 + 0.06 * spread(i), turn), 0.08, [0.05, 0.03, 0.09, 0.8]);
            }
        }
        Status::Root => {
            for i in 0..7u32 {
                let foot = round(i as f32, 7.0, a.r * 1.15, 0.0, 0.2);
                spike(s, foot, (a.at - foot) * 0.75 + Vec3::Y * (0.3 + 0.25 * spread(i)) * (0.6 + a.r), 0.06, faint(ink(0xD9DCC8), 0.85));
            }
        }
        Status::Shield => {
            for i in 0..6u32 {
                let at = round(i as f32, 6.0, a.r * 1.25 + 0.1, a.tall * 0.5, a.t * 1.1);
                plate(s, at, a.at + Vec3::Y * a.tall * 0.5, 0.17, a.tall * 0.2, [0.55, 0.85, 1.25, 0.42]);
            }
        }
        Status::Haste => {
            for i in 0..4u32 {
                let life = (a.t * 1.8 + spread(i)).fract();
                let at = round(i as f32, 4.0, a.r * 1.05, a.tall * 0.1 + life * 0.5, a.t * 5.0);
                gem(s, at, 0.06 * (1.0 - life), [1.3, 1.2, 0.5, 0.8]);
            }
        }
        Status::Rally | Status::Heal => {
            let c = if status == Status::Heal { [0.5, 1.3, 0.6, 0.8] } else { [1.4, 0.75, 0.25, 0.8] };
            for i in 0..4u32 {
                let life = (a.t * 0.8 + spread(i)).fract();
                let at = round(i as f32, 4.0, a.r, a.tall * life, 0.5);
                spike(s, at, Vec3::Y * 0.2, 0.07 * (1.0 - life), c);
            }
        }
        // Fear is a bubble; the rest is over at once or seen on the body itself.
        _ => {}
    }
}

/// A pointed thing with four sides, darker at its foot.
fn spike(s: &mut Shape, foot: Vec3, way: Vec3, r: f32, c: Ink) {
    let axis = way.normalize_or(Vec3::Y);
    let side = axis.any_orthonormal_vector();
    let other = axis.cross(side);
    let low = [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, c[3]];
    let rim = [side, other, -side, -other].map(|d| foot + d * r);
    for i in 0..4 {
        corners(s, [rim[i], rim[(i + 1) % 4], foot + way], [low, low, c]);
    }
}
/// Eight sides.
fn gem(s: &mut Shape, at: Vec3, r: f32, c: Ink) {
    let low = [c[0] * 0.5, c[1] * 0.5, c[2] * 0.5, c[3]];
    let rim = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|d| at + d * r);
    for i in 0..4 {
        corners(s, [rim[i], rim[(i + 1) % 4], at + Vec3::Y * r], [c; 3]);
        corners(s, [rim[i], rim[(i + 1) % 4], at - Vec3::Y * r], [low; 3]);
    }
}
fn star(s: &mut Shape, at: Vec3, r: f32, c: Ink) {
    gem(s, at, r * 0.45, c);
    for d in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        spike(s, at, d * r, r * 0.25, c);
    }
}
/// A square that looks away from `middle`.
fn plate(s: &mut Shape, at: Vec3, middle: Vec3, wide: f32, high: f32, c: Ink) {
    let out = (at - middle).normalize_or(Vec3::Z);
    let side = Vec3::Y.cross(out).normalize_or(Vec3::X) * wide;
    let up = Vec3::Y * high;
    let edge = [c[0], c[1], c[2], c[3] * 0.25];
    band(s, [at - side - up, at + side - up, at + side + up, at - side + up], [edge, edge, c, c]);
}
fn corners(s: &mut Shape, p: [Vec3; 3], c: [Ink; 3]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        push(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2]);
}
