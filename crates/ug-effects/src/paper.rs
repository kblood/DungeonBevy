//! The map that a hero takes home, and small numbers. The paper is the hook of the game: it flies past the player's eyes with
//! everything on it that the town knows now, and is gone.

use crate::{draw::*, pool::*};
use bevy::math::Vec3;
use std::f32::consts::{PI, TAU};
use ug_shape::{Ink, shade};

const SECONDS: f32 = 6.2;
/// Times at which it has risen, is unrolled before the eye, and rolls up again.
const UP: f32 = 1.3;
const OPEN: f32 = 2.2;
const SHUT: f32 = 4.9;

/// What is drawn on the paper, in the squares of a small sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Floor,
    Room,
    Danger,
    Ember,
}
#[derive(Clone, Debug)]
pub struct Paper {
    pub from: Vec3,
    pub age: f32,
    /// Column and row from -1 to 1 (up), and what is there.
    pub spots: Vec<(f32, f32, Spot)>,
    pub square: f32,
    pub tiles: u32,
    pub calm: bool,
}
impl Paper {
    pub fn is_over(&self) -> bool {
        self.age > SECONDS
    }
    /// Where it is, its half height, and how far it is unrolled. `eye` is the place before the camera where it can be read.
    fn pose(&self, before: Vec3, up: Vec3, half: f32) -> (Vec3, f32, f32) {
        let t = self.age;
        let rise = ease(t / UP);
        let sky = self.from + Vec3::Y * (0.5 + 3.2 * rise) + ahead(t * 5.0) * 0.5 * (1.0 - rise);
        if t < UP {
            return (sky, 0.55 * rise.max(0.2), 0.16 + 0.1 * rise);
        }
        let near = smooth((t - UP) / (OPEN - UP));
        let away = ((t - SHUT) / (SECONDS - SHUT)).clamp(0.0, 1.0);
        let sway = up * (0.05 * (t * 2.1).sin() * half);
        let at = sky.lerp(before, near) + sway + up * half * 9.0 * away * away;
        (at, 0.55 + (half - 0.55) * near, (0.26 + 0.74 * near) * (1.0 - 0.8 * smooth(away * 2.5)))
    }
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

const SHEET: Ink = [0.56, 0.38, 0.19, 1.0];
const BROWN: Ink = [0.07, 0.027, 0.01, 1.0];
const RED: Ink = [0.55, 0.018, 0.012, 1.0];

/// `before`: the place before the camera, `half`: half the height of the paper there.
pub fn paper(p: &Paper, before: Vec3, half: f32, pool: &mut Pool, to: &mut Brush) {
    let (at, tall, open) = p.pose(before, to.up, half);
    let near = (to.eye - at).normalize_or(Vec3::Y);
    let roll = 0.07 * (p.age * 1.7).sin() + if p.age < UP { (1.0 - p.age / UP) * 7.0 } else { 0.0 };
    let (sin, cos) = roll.sin_cos();
    let (x, y) = ((to.right * cos + to.up * sin) * tall * 1.35, (to.up * cos - to.right * sin) * tall);
    let wide = open.max(0.1);
    // The sheet bends like a sail; the far edges are rolled.
    let place =
        |u: f32, v: f32| at + x * u * wide + y * v + near * tall * 0.16 * (1.0 - u * u) * (0.6 + 0.4 * (u * 3.0 + p.age * 2.4).sin());
    let s = &mut to.ghost;
    let shadow = [0.0, 0.0, 0.0, 0.35];
    blob(s, at - y * 0.12 - near * 0.05, x * wide * 1.35, y * 1.5, 16, shadow, clear(shadow));
    let rows = (0..=26).map(|i| {
        let u = i as f32 / 13.0 - 1.0;
        // Torn a little at the top and the bottom, stained towards the edges.
        let torn = |k: f32| 0.97 + 0.03 * (k * 2.3).sin() + 0.012 * (k * 7.1).sin();
        let light = shade(SHEET, (0.86 + 0.22 * (u * 3.0 + p.age * 2.4).cos()) * (1.0 - 0.3 * u.powi(6)));
        let (low, high) = (torn(i as f32), torn(i as f32 + 40.0));
        [(-low, shade(light, 0.45)), (-0.9, shade(light, 0.8)), (-0.72, light), (0.72, light), (0.9, shade(light, 0.8)), (high, shade(light, 0.45))]
            .map(|(v, c)| (place(u, v), c))
    });
    band(s, rows);
    let drawn = ((p.age - UP - 0.5) / 1.9).clamp(0.0, 1.0);
    let many = (p.spots.len() as f32 * drawn) as usize;
    let lift = near * tall * 0.015;
    let half_square = p.square * 0.5;
    for &(u, v, what) in p.spots.iter().take(many) {
        let c = match what {
            Spot::Floor => [0.25, 0.125, 0.045, 1.0],
            Spot::Room => BROWN,
            Spot::Danger | Spot::Ember => RED,
        };
        let (w, h) = (half_square * 0.92 / 1.35, half_square * 0.92);
        let q = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(a, b)| place(u + a, v + b) + lift);
        face(s, q, [c; 4]);
    }
    // A red cross where the Ember burns, drawn last with a flourish.
    let cross = ((p.age - 3.5) / 0.5).clamp(0.0, 1.0);
    if let Some(&(u, v, _)) = p.spots.iter().find(|s| s.2 == Spot::Ember).filter(|_| cross > 0.0) {
        for (a, b, part) in [(-1.0, 1.0, cross * 2.0), (1.0, 1.0, cross * 2.0 - 1.0)] {
            let part = part.clamp(0.0, 1.0);
            let end = (a - 2.0 * a * part, b - 2.0 * b * part);
            let (f, g) = (place(u + a * 0.12, v + b * 0.16) + lift * 2.0, place(u + end.0 * 0.12, v + end.1 * 0.16) + lift * 2.0);
            let side = (x * b - y * a).normalize_or_zero() * tall * 0.035;
            face(s, [f - side, f + side, g + side, g - side], [RED; 4]);
        }
    }
    // So many tiles does he know: written under it like a price.
    if drawn >= 1.0 {
        let mut rest = p.tiles.min(9999);
        let mut nr = 0.0;
        while rest > 0 {
            let sign = DIGITS[(rest % 10) as usize];
            for i in (0..15i32).filter(|i| (sign >> *i) & 1 == 1) {
                let (u, v) = (0.76 - (nr * 4.0 + (i % 3) as f32) * 0.027, -0.95 + (i / 3) as f32 * 0.036);
                let q = [(0.0, 0.0), (0.025, 0.0), (0.025, 0.034), (0.0, 0.034)].map(|(a, b)| place(u + a, v + b) + lift);
                face(s, q, [BROWN; 4]);
            }
            rest /= 10;
            nr += 1.0;
        }
    }
    // The two rolls.
    for end in [-1.0, 1.0f32] {
        let (low, high) = (place(end, -1.05), place(end, 1.05));
        let r = x.normalize_or(Vec3::X) * tall * (0.07 + 0.1 * (1.0 - open));
        for (a, b, c) in [(-1.0, -0.3, 0.55), (-0.3, 0.35, 1.05), (0.35, 1.0, 0.7)] {
            face(s, [low + r * a, low + r * b, high + r * b, high + r * a], [shade(SHEET, c); 4]);
        }
    }
    let gold = [2.4, 1.5, 0.45, 0.9];
    let spread = x.length() * wide;
    pool.rate(if p.calm { 12.0 } else { 45.0 }, |r| Bit {
        form: if r.one() < 0.3 { Form::Star } else { Form::Soft },
        at: at + x.normalize_or_zero() * r.both() * spread + y * r.both(),
        go: r.dir() * tall * 0.4 - Vec3::Y * tall * 0.5,
        life: r.within(0.5, 1.1),
        size: tall * r.within(0.03, 0.08),
        ink: gold,
        end: [1.6, 0.5, 0.1, 0.0],
        ..Bit::default()
    });
    blob(&mut to.spark, at, x * wide * 1.5, y * 1.7, 24, [0.9, 0.55, 0.18, 0.05], [0.9, 0.55, 0.18, 0.0]);
}

/// Rows of three dots, from the top.
const DIGITS: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_010_010_010,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];
const PLUS: u16 = 0b000_010_111_010_000;

pub fn number(m: &Mark, value: u32, plus: bool, t: f32, to: &mut Brush) {
    let mut signs = [0u16; 7];
    let mut many = 0;
    let mut rest = value.min(99_999);
    while many == 0 || (rest > 0 && many < 5) {
        signs[many] = DIGITS[(rest % 10) as usize];
        rest /= 10;
        many += 1;
    }
    if plus {
        signs[many] = PLUS;
        many += 1;
    }
    // Pops up large and settles. Near the camera it must not cover a figure: there it keeps its size on the screen.
    let near = (to.eye.distance(m.at) / 20.0).clamp(0.02, 1.3);
    let dot = m.size * near * (1.0 + 0.5 * (1.0 - ease(t * 6.0)));
    let (x, y) = (to.right * dot, to.up * dot);
    let alpha = ((1.0 - t) * 3.0).min(1.0) * m.ink[3];
    let start = m.at + (Vec3::Y * 0.5 + to.right * 0.35) * ease(t) + x * (many as f32 * 2.0 - 0.5);
    let s = &mut to.ghost;
    for (grow, down, c) in [(0.32, 0.25, [0.0, 0.0, 0.0, 0.75 * alpha]), (0.0, 0.0, thin(m.ink, alpha))] {
        for (k, sign) in signs.iter().take(many).enumerate() {
            for i in (0..15i32).filter(|i| (*sign >> *i) & 1 == 1) {
                // The lowest bit is the dot at the bottom right.
                let p = start - x * (k as f32 * 4.0 + (i % 3) as f32) + y * ((i / 3) as f32 - 2.0) - y * down;
                let (a, b) = (x * (0.52 + grow), y * (0.52 + grow));
                face(s, [p - a - b, p + a - b, p + a + b, p - a + b], [c; 4]);
            }
        }
    }
}

/// Rises when a creature falls: a small soul that wavers.
pub fn soul(at: Vec3, ink: Ink, pool: &mut Pool) {
    for i in 0..18 {
        let u = i as f32 / 18.0;
        pool.put(Bit {
            at: at + Vec3::new((u * TAU).sin() * 0.12, u * 0.25, (u * PI).cos() * 0.1),
            go: Vec3::Y * (1.5 - 0.6 * u),
            age: -u * 0.5,
            life: 1.5,
            size: 0.2 * (1.0 - u * 0.7),
            grow: 0.03,
            ink: thin(shade(ink, 1.6), 0.7),
            end: clear(ink),
            ..Bit::default()
        });
    }
}
