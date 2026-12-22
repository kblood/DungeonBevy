//! Things that grow, bite and fall: bright toy shapes that only the picture knows.

use crate::{draw::*, pool::*};
use bevy::math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};
use ug_shape::{Ink, Shape, shade};

/// A spike from `foot` to `tip`, only the sides towards the eye.
fn spike(s: &mut Shape, foot: Vec3, tip: Vec3, r: f32, sides: u32, c: Ink, point: Ink, eye: Vec3) {
    let q = Quat::from_rotation_arc(Vec3::Y, (tip - foot).normalize_or(Vec3::Y));
    let rim = |i: u32| q * ahead(i as f32 / sides as f32 * TAU + 0.4);
    for i in 0..sides {
        let (a, b) = (rim(i), rim(i + 1));
        let n = (a + b).normalize_or(Vec3::Y);
        if n.dot(eye - foot.lerp(tip, 0.5)) > 0.0 {
            let by = light((n + Vec3::Y * 0.3).normalize_or(Vec3::Y));
            let c = thin(shade(c, by), c[3]);
            tri(s, [foot + a * r, foot + b * r, tip], [c, c, thin(shade(point, by), point[3])]);
        }
    }
}

/// A ring of ice, stones, roots, hands, mushrooms, teeth or shields that comes up and sinks again.
pub fn grow(m: &Mark, crop: Crop, t: f32, to: &mut Brush) {
    let mut rand = Rand(m.seed | 1);
    let eye = to.eye;
    let up = ease(t * 6.0) * ((1.0 - t) * 5.0).min(1.0);
    let many = match crop {
        Crop::Teeth => 12,
        Crop::Shields => 5,
        Crop::Hands | Crop::Mushrooms => (m.size * 4.0) as usize,
        _ => (m.size * 6.0) as usize,
    }
    .clamp(5, 16);
    let mut spots = [(0.0, Vec3::ZERO, 0.0, 0.0); 16];
    for (i, spot) in spots.iter_mut().enumerate().take(many) {
        let (a, near, tall) = match crop {
            Crop::Teeth => (i as f32 / many as f32 * TAU, 1.0, 1.0),
            Crop::Shields => (m.turn + (i as f32 - 2.0) * 0.42, 1.0, 1.0),
            _ => ((i as f32 + rand.both() * 0.3) / many as f32 * TAU, rand.within(0.6, 1.0), rand.within(0.65, 1.25)),
        };
        let p = Vec3::new(m.at.x, 0.0, m.at.z) + ahead(a) * m.size * near;
        *spot = ((p - eye).length_squared(), p, a, tall);
    }
    // The nearest last: nothing hides anything else in this mesh.
    let spots = &mut spots[..many];
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (side, look) = (Vec3::new(to.right.x, 0.0, to.right.z).normalize_or(Vec3::X), Vec3::Y);
    let c = m.ink;
    let s = &mut to.ghost;
    for &mut (_, p, a, tall) in spots {
        let out = ahead(a);
        match crop {
            Crop::Ice => {
                let c = thin(c, 0.8);
                spike(s, p, p + (Vec3::Y + out * 0.35) * 0.85 * tall * up, 0.13, 5, shade(c, 0.45), thin(pale(c, 0.85), 0.95), eye);
                spike(s, p + out * 0.12, p + (Vec3::Y * 0.5 + out * 0.6) * tall * up, 0.07, 4, shade(c, 0.45), pale(c, 0.7), eye);
            }
            Crop::Stone => {
                // Splinters of the floor that are pushed up and outwards, light at their broken ends.
                let lean = out * 0.5 + ahead(a + 1.6) * (tall - 0.9);
                let tip = p + (Vec3::Y * 0.75 + lean) * tall * up;
                spike(s, p - out * 0.05, tip, 0.17 * tall, 4, shade(c, 0.45), shade(c, 1.35), eye);
                let small = p + ahead(a + 1.6) * 0.26;
                spike(s, small, small + (Vec3::Y * 0.36 + out * 0.3) * tall * up, 0.09, 3, shade(c, 0.4), shade(c, 1.3), eye);
            }
            Crop::Roots => {
                let mut foot = p;
                for k in 0..4 {
                    let bend = (k as f32 * 0.9 + t * 9.0 + a).sin() * 0.25;
                    let next = foot + (Vec3::Y * (0.42 - 0.05 * k as f32) - out * 0.12 * k as f32 + ahead(a + PI / 2.0) * bend) * tall * up;
                    let r = 0.13 - 0.03 * k as f32;
                    spike(s, foot, next + (next - foot) * 0.25, r, 4, shade(c, 0.5 + 0.2 * k as f32), c, eye);
                    foot = next;
                }
            }
            Crop::Hands => {
                let palm = p + Vec3::Y * 0.55 * tall * up;
                let grip = (t * 14.0 + a * 3.0).sin() * 0.1;
                spike(s, p, palm + Vec3::Y * 0.2, 0.09, 4, shade(c, 0.4), shade(c, 0.7), eye);
                for k in 0..4 {
                    let f = (k as f32 - 1.5) * 0.5 + grip;
                    let tip = palm + (side * f.sin() + look * f.cos()) * (0.3 * up);
                    let w = (tip - palm).cross(eye - palm).normalize_or(side) * 0.035;
                    face(s, [palm - w, palm + w, tip + w, tip - w], [shade(c, 0.7), shade(c, 0.7), c, c]);
                }
                blob(s, palm, side * 0.11, look * 0.12, 6, c, shade(c, 0.6));
            }
            Crop::Mushrooms => {
                let top = p + Vec3::Y * 0.42 * tall * up;
                spike(s, p, top + Vec3::Y * 0.3, 0.07, 5, [0.55, 0.5, 0.36, 1.0], [0.7, 0.65, 0.5, 1.0], eye);
                spike(s, top, top + Vec3::Y * 0.2 * up, 0.25 * tall * up, 8, shade(c, 0.3), pale(shade(c, 1.2), 0.25), eye);
            }
            Crop::Teeth => {
                // Two halves that shut over the middle.
                let shut = ease(t * 5.0) * 1.15;
                let tip = p + (Vec3::Y * (0.45 + 0.1 * shut) - out * 0.62 * m.size * shut) * ((1.0 - t) * 5.0).min(1.0);
                spike(s, p, tip, 0.07, 4, shade(c, 0.4), pale(shade(c, 1.3), 0.4), eye);
            }
            Crop::Shields => {
                // Only the rim of each shield can be seen well: who stands behind it must not vanish.
                let across = ahead(a + PI / 2.0) * 0.29;
                let (low, high) = (p + Vec3::Y * (0.35 - 0.25 * up), Vec3::Y * 1.0);
                let edge = thin(pale(c, 0.3), 0.85 * up);
                let shape = [(0.0, 0.0), (0.75, 0.32), (0.95, 0.95), (0.0, 1.08), (-0.95, 0.95), (-0.75, 0.32), (0.0, 0.0)];
                let middle = low + high * 0.6;
                let rows = shape.map(|(x, y)| {
                    let rim = low + across * x + high * y;
                    [(rim, clear(c)), (rim.lerp(middle, 0.06), edge), (rim.lerp(middle, 0.17), thin(c, 0.2 * up)), (middle, thin(c, 0.05 * up))]
                });
                band(s, rows);
            }
        }
    }
}

/// Two rows of teeth before the mouth.
pub fn jaws(m: &Mark, t: f32, to: &mut Brush) {
    let open = (1.0 - ease(t * 2.4)) * 0.75 + 0.03;
    let way = ahead(m.turn);
    let across = way.cross(Vec3::Y);
    let c = thin(m.ink, (1.0 - t * t) * m.ink[3]);
    let gum = thin(shade(c, 0.6), 0.0);
    let s = &mut to.ghost;
    for half in [-1.0, 1.0f32] {
        for i in 0..6 {
            let x = (i as f32 - 2.5) / 2.5;
            let root = m.at + across * x * m.size * 0.62 + way * (1.0 - x * x) * m.size * 0.5 + Vec3::Y * half * (open + 0.22) * m.size;
            let long = Vec3::Y * -half * m.size * if i == 1 || i == 4 { 0.42 } else { 0.28 };
            let w = across * m.size * 0.11;
            tri(s, [root - w, root + w, root + long], [c; 3]);
            face(s, [root - w, root + w, root + w - long * 0.5, root - w - long * 0.5], [c, c, gum, gum]);
        }
    }
}

/// Falls for the first third of its life, then stands in the floor and fades.
pub fn sword(m: &Mark, t: f32, to: &mut Brush) {
    let fall = 1.0 - (t * 3.0).min(1.0).powi(2);
    let c = thin(m.ink, m.ink[3] * ((1.0 - t) * 2.5).min(1.0));
    let tip = m.at + Vec3::Y * (fall * 11.0 - 0.3);
    let side = Vec3::new(to.right.x, 0.0, to.right.z).normalize_or(Vec3::X) * m.size;
    let (white, up) = (pale(c, 0.8), Vec3::Y * m.size);
    let s = &mut to.spark;
    let blade = [(0.0, 0.0), (0.7, 0.2), (4.2, 0.26)];
    band(
        s,
        blade.map(|(y, w)| {
            [(tip + up * y - side * w, thin(c, c[3] * 0.7)), (tip + up * y, white), (tip + up * y + side * w, thin(c, c[3] * 0.7))]
        }),
    );
    let glow = [(-0.2, 0.1), (0.7, 0.75), (4.2, 0.9), (6.0, 0.2)];
    let halo = thin(c, c[3] * 0.4);
    band(s, glow.map(|(y, w)| [(tip + up * y - side * w, clear(c)), (tip + up * y, halo), (tip + up * y + side * w, clear(c))]));
    for (low, high, w) in [(4.2, 4.5, 1.0), (4.5, 5.6, 0.12), (5.6, 5.95, 0.25)] {
        face(s, [tip + up * low - side * w, tip + up * low + side * w, tip + up * high + side * w, tip + up * high - side * w], [c; 4]);
    }
}

/// Looms up out of the floor and looks at the player.
pub fn face_of_dread(m: &Mark, t: f32, now: f32, to: &mut Brush) {
    let size = m.size * (0.5 + 0.5 * ease(t * 2.0));
    let at = m.at + Vec3::Y * (0.6 + 2.2 * ease(t));
    let fade = (t * 6.0).min(1.0) * ((1.0 - t) * 2.5).min(1.0);
    let (x, y) = (to.right * size, to.up * size);
    let near = (to.eye - at).normalize_or(Vec3::Y);
    let sway = x * (now * 2.3).sin() * 0.06;
    let dark = [0.02, 0.0, 0.04, 0.82 * fade];
    blob(&mut to.ghost, at + sway, x * 1.05, y * 1.2, 18, dark, clear(dark));
    blob(&mut to.ghost, at + sway - y * 0.75, x * 0.6, y * 0.6, 14, dark, clear(dark));
    let c = thin(m.ink, fade);
    let front = at + sway + near * 0.2;
    for half in [-1.0, 1.0f32] {
        let eye = front + x * half * 0.34 + y * 0.12;
        blob(&mut to.spark, eye, x * 0.24 + y * half * 0.1, y * 0.17, 10, pale(c, 0.5), clear(c));
        blob(&mut to.spark, eye, x * 0.4, y * 0.35, 10, thin(c, fade * 0.4), clear(c));
    }
    // The mouth: a wide jagged grin that opens.
    let open = 0.16 + 0.26 * ease(t * 1.5);
    let mouth = front - y * 0.5;
    for i in 0..8 {
        let (u, v) = (i as f32 / 4.0 - 1.0, (i as f32 + 1.0) / 4.0 - 1.0);
        let lift = |u: f32| y * 0.22 * u * u;
        let (a, b) = (mouth + x * u * 0.55 + lift(u), mouth + x * v * 0.55 + lift(v));
        let low = (a + b) * 0.5 - y * open * (1.0 - (u + v).abs() * 0.4);
        tri(&mut to.spark, [a, b, low], [c, c, thin(shade(c, 0.4), fade * 0.6)]);
    }
}
