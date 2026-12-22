//! The larger shapes of light: rings, blades, rays, circles on the floor.

use crate::{draw::*, pool::*, solids};
use bevy::math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};
use ug_shape::{Ink, shade};

/// A little over the floor, so that it never flickers with it.
const FLOOR: f32 = 0.06;

pub fn mark(m: &Mark, now: f32, to: &mut Brush) {
    if m.age < 0.0 {
        return;
    }
    let t = if m.life > 0.0 { (m.age / m.life).clamp(0.0, 1.0) } else { 0.0 };
    let eye = to.eye;
    // The camera may stand in the middle of a fight: what is about to touch it fades.
    let near = ((m.at.distance(eye) - m.size.min(4.0) * 0.8) * 0.45).clamp(0.0, 1.0);
    let faded = Mark { ink: thin(m.ink, m.ink[3] * near), ..*m };
    let m = if matches!(m.sign, Sign::Number { .. }) || near >= 1.0 { m } else { &faded };
    if m.ink[3] < 0.004 {
        return;
    }
    let c = thin(m.ink, m.ink[3] * (1.0 - t * t));
    let floor = Vec3::new(m.at.x, m.at.y.max(FLOOR), m.at.z);
    let sides = if to.fine { 56 } else { 30 } + if m.size > 3.0 { 18 } else { 0 };
    match m.sign {
        Sign::Ring(thick) => {
            let c = thin(m.ink, m.ink[3] * (1.0 - t).powf(1.3));
            hoop(to, m.add, floor, m.size * ease(t), thick * (1.0 - 0.5 * t), sides, c);
        }
        Sign::Close => {
            let c = thin(m.ink, m.ink[3] * (t * 1.6).min(1.0) * ((1.0 - t) * 6.0).min(1.0));
            let r = m.size * (1.0 + 0.3 * (1.0 - ease(t)));
            hoop(to, m.add, floor, r, 0.07, sides, c);
            // Four marks run in from outside.
            for i in 0..4 {
                let (out, across) = (ahead(m.turn + i as f32 * PI / 2.0 + 0.8), ahead(m.turn + i as f32 * PI / 2.0 + 0.8 + PI / 2.0));
                let tip = floor + out * r * 0.93;
                let foot = floor + out * (r + 0.28);
                tri(to.on(m.add), [foot - across * 0.1, foot + across * 0.1, tip], [clear(c), clear(c), c]);
            }
        }
        Sign::Disc => {
            let r = m.size * (0.7 + 0.3 * ease(t));
            let c = if m.add { thin(c, c[3] * 0.75) } else { c };
            glow(to.on(m.add), floor, Vec3::X * r, Vec3::Z * r, 20, c);
        }
        Sign::Bubble => bubble(m, c, now, to),
        Sign::Column(high) => column(m, high, t, now, to),
        Sign::Arc { from, sweep, tilt } => arc(m, [from, sweep, tilt], t, c, to),
        Sign::Thrust => {
            let way = ahead(m.turn);
            let head = m.at + way * m.size * ease(t * 1.8);
            let tail = m.at + way * m.size * (t * 1.3 - 0.35).max(0.0);
            let points = [tail, tail.lerp(head, 0.4), tail.lerp(head, 0.8), head];
            ribbon(to.on(m.add), &points, eye, |u| 0.075 * u.sqrt() * (1.0 - u * 0.6), |u| thin(pale(c, 0.2 + u * 0.6), c[3] * u * u));
            let s = 0.2 * (1.0 - t);
            let (right, up) = (to.right * s, to.up * s);
            star(to.on(m.add), head, right, up, pale(c, 0.6));
        }
        Sign::Bolt { to: end } => bolt(m, end, now, c, to),
        Sign::Beam { to: end, wave } => beam(m, end, wave, now, to),
        Sign::Spell { to: end } => {
            // Rings that swim down the line and turn: they look at the end, not at the camera.
            let along = end - m.at;
            let q = Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y));
            for i in 0..7 {
                let u = (i as f32 / 7.0 + now * 0.35).fract();
                let r = m.size * (0.25 + 0.75 * u) * (1.0 + 0.15 * (now * 6.0 + i as f32).sin());
                let c = thin(m.ink, m.ink[3] * (u * PI).sin());
                circle(to, m.add, m.at + along * u, q * Vec3::X * r, q * Vec3::Z * r, 0.18, c);
            }
        }
        Sign::Sun => sun(m, floor, t, now, to),
        Sign::Cracks => cracks(m, floor, t, to),
        Sign::Web => web(m, floor, t, to),
        Sign::Waves(wide) => {
            for i in 0..3 {
                let u = t * 1.5 - i as f32 * 0.22;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let (r, c) = (m.size * (0.15 + 0.85 * u), thin(m.ink, m.ink[3] * (1.0 - u)));
                let half = if wide > 1.5 { 24 } else { 7 };
                let rows = (0..=half * 2).map(|k| {
                    let side = k as f32 / half as f32 - 1.0;
                    let a = m.turn + wide * side;
                    // All the way round there is no end to fade towards.
                    let edge = if wide > 3.0 { 1.0 } else { 1.0 - side.powi(4) };
                    let p = m.at + ahead(a) * r;
                    [(p - ahead(a) * 0.15, clear(c)), (p, thin(c, c[3] * edge)), (p + ahead(a) * 0.02 + Vec3::Y * 0.05 * u, clear(c))]
                });
                band(to.on(m.add), rows);
            }
        }
        Sign::Grow(crop) => solids::grow(m, crop, t, to),
        Sign::Jaws => solids::jaws(m, t, to),
        Sign::Sword => solids::sword(m, t, to),
        Sign::Face => solids::face_of_dread(m, t, now, to),
        Sign::Dizzy => {
            for i in 0..4 {
                let a = now * 3.4 + i as f32 * TAU / 4.0;
                let p = m.at + Vec3::new(a.sin() * m.size, (a * 2.0).sin() * 0.05, a.cos() * m.size);
                let (right, up) = (to.right * 0.17, to.up * 0.17);
                star(to.on(true), p, right, up, m.ink);
                blob(to.on(false), p, right * 0.32, up * 0.32, 5, thin(pale(m.ink, 0.5), 1.0), thin(m.ink, 0.8));
            }
        }
        Sign::Number { value, plus } => crate::paper::number(m, value, plus, t, to),
    }
}

/// A ring on the floor that never gets thinner than the picture can show: from far away it would break into dots.
fn hoop(to: &mut Brush, add: bool, at: Vec3, r: f32, thick: f32, sides: u32, c: Ink) {
    let least = to.eye.distance(at) * 0.0075 / r.max(0.05);
    ring(to.on(add), at, r, thick.max(least).min(0.9), sides, c);
}

/// A ring that stands anywhere in space, by its two half axes.
fn circle(to: &mut Brush, add: bool, at: Vec3, a: Vec3, b: Vec3, thick: f32, c: Ink) {
    let rows = (0..=26).map(|i| {
        let (sin, cos) = (i as f32 / 26.0 * TAU).sin_cos();
        let out = a * cos + b * sin;
        [(at + out * (1.0 - thick), clear(c)), (at + out, c), (at + out * (1.0 + thick), clear(c))]
    });
    band(to.on(add), rows);
}

/// Almost nothing in the middle, bright at the rim, with a glint that wanders.
fn bubble(m: &Mark, c: Ink, now: f32, to: &mut Brush) {
    // One that lasts for a moment runs outwards, one that is held stands still.
    let size = m.size * if m.life > 0.0 { 0.72 + 0.33 * ease(m.age / m.life) } else { 1.0 };
    let (x, y) = (to.right * size, to.up * size);
    let breath = 1.0 + 0.03 * (now * 3.0 + m.seed as f32).sin();
    let rows = (0..=26).map(|i| {
        let a = i as f32 / 26.0 * TAU;
        let out = (x * a.cos() + y * a.sin()) * breath * (1.0 + 0.012 * (a * 5.0 + now * 4.0).sin());
        let glint = 1.0 + 1.6 * (a - now * 1.3).cos().max(0.0).powi(6);
        let c = thin(shade(c, glint), c[3]);
        [
            (m.at + out * 0.55, clear(c)),
            (m.at + out * 0.9, thin(c, c[3] * 0.08)),
            (m.at + out * 0.985, thin(c, c[3] * 0.55)),
            (m.at + out * 1.015, clear(c)),
        ]
    });
    band(to.on(m.add), rows);
    let spot = m.at + x * -0.42 + y * 0.5;
    blob(to.on(true), spot, x * 0.13 + y * 0.08, y * 0.045, 7, thin(pale(c, 0.8), c[3] * 0.7), clear(c));
}

fn column(m: &Mark, high: f32, t: f32, now: f32, to: &mut Brush) {
    let grown = high * ease(t * 2.5);
    let c = thin(m.ink, m.ink[3] * (1.0 - t).powf(0.7));
    let side = Vec3::new(to.right.x, 0.0, to.right.z).normalize_or(Vec3::X) * m.size * (1.0 - 0.45 * t);
    let rows = (0..=8).map(|i| {
        // Soft at the foot too, or the floor would cut it off in a straight line.
        let u = (i as f32 / 8.0).powi(2);
        let (p, a) = (m.at + Vec3::Y * grown * u, c[3] * (1.0 - u).powf(1.3) * (i as f32 / 3.0).min(1.0));
        [
            (p - side, clear(c)),
            (p - side * 0.35, thin(c, a * 0.35)),
            (p, thin(pale(c, 0.3), a * 0.8)),
            (p + side * 0.35, thin(c, a * 0.35)),
            (p + side, clear(c)),
        ]
    });
    band(to.on(m.add), rows);
    // Two bands wind round it.
    let eye = to.eye;
    for arm in 0..2 {
        let mut points = [Vec3::ZERO; 30];
        for (i, p) in points.iter_mut().enumerate() {
            let u = i as f32 / 29.0;
            let a = u * 7.0 + now * 5.0 + arm as f32 * PI;
            *p = m.at + Vec3::new(a.sin(), 0.0, a.cos()) * m.size * (0.85 - 0.3 * u) + Vec3::Y * grown * u * 0.85;
        }
        ribbon(to.on(m.add), &points, eye, |_| 0.035, |u| thin(pale(c, 0.3), c[3] * (u * PI).sin()));
    }
}

/// The bright edge runs ahead, the light behind it dies.
fn arc(m: &Mark, [from, sweep, tilt]: [f32; 3], t: f32, c: Ink, to: &mut Brush) {
    let lead = ease(t * 1.7);
    let tail = (t * 1.5 - 0.35).clamp(0.0, 1.0);
    if tail >= lead {
        return;
    }
    let q = Quat::from_rotation_y(m.turn) * Quat::from_rotation_z(tilt);
    let steps = (sweep.abs() * if to.fine { 11.0 } else { 8.0 }) as usize + 8;
    let rows = (0..=steps).map(|i| {
        let u = i as f32 / steps as f32;
        let a = from + sweep * (tail + (lead - tail) * u);
        let out = q * Vec3::new(a.sin(), 0.0, a.cos()) * m.size;
        // A thin crescent: nothing at the tail, widest shortly before the edge, sharp at the edge itself.
        // A long blade is not a broader one.
        let wide = (0.05 + 0.2 * u).min((0.05 + 0.25 * u) / m.size) * ((1.0 - u) * 3.5 + 0.04).min(1.0);
        let bright = thin(pale(c, 0.25 + 0.5 * u), c[3] * u * u);
        [
            (m.at + out * (1.0 - wide), clear(c)),
            (m.at + out * (1.0 - wide * 0.45), thin(c, c[3] * u * u * 0.3)),
            (m.at + out * (1.0 - wide * 0.1), bright),
            (m.at + out * 1.012, clear(c)),
        ]
    });
    band(to.on(m.add), rows);
}

fn bolt(m: &Mark, end: Vec3, now: f32, c: Ink, to: &mut Brush) {
    // Another way every twentieth of a second.
    let mut rand = Rand(m.seed.wrapping_mul(7919).wrapping_add(((now * 20.0) as u32).wrapping_mul(104_729)) | 1);
    rand.one();
    let mut points = [m.at; 14];
    let far = (end - m.at).length();
    for (i, p) in points.iter_mut().enumerate() {
        let u = i as f32 / 13.0;
        *p = m.at.lerp(end, u) + rand.dir() * far * 0.07 * (u * PI).sin().sqrt().max(0.0);
    }
    let eye = to.eye;
    ribbon(to.on(true), &points, eye, |_| m.size * 3.2, |_| thin(c, c[3] * 0.28));
    ribbon(to.on(true), &points, eye, |u| m.size * (1.2 - 0.5 * u), |_| pale(c, 0.8));
    for _ in 0..3 {
        let from = points[3 + (rand.one() * 9.0) as usize];
        let way = ((end - m.at).normalize_or(Vec3::NEG_Y) + rand.dir()) * far * 0.12;
        let twig = [from, from + way * 0.5 + rand.dir() * far * 0.03, from + way];
        ribbon(to.on(true), &twig, eye, |u| m.size * (0.8 - 0.7 * u), |u| thin(c, c[3] * (1.0 - u)));
    }
}

fn beam(m: &Mark, end: Vec3, wave: f32, now: f32, to: &mut Brush) {
    let way = end - m.at;
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let eye = to.eye;
    let beat = 0.85 + 0.15 * (now * 31.0).sin();
    for strand in 0..3 {
        let phase = strand as f32 * TAU / 3.0;
        let mut points = [Vec3::ZERO; 20];
        for (i, p) in points.iter_mut().enumerate() {
            let u = i as f32 / 19.0;
            let (sin, cos) = (u * 9.0 - now * 9.0 + phase).sin_cos();
            *p = m.at + way * u + (side * sin + Vec3::Y * cos) * wave * (u * PI).sin();
        }
        let width = m.size * if strand == 0 { 1.0 } else { 0.55 };
        ribbon(to.on(m.add), &points, eye, |_| width, |u| thin(pale(m.ink, 0.2), m.ink[3] * (0.75 + 0.25 * (u * 20.0 - now * 16.0).sin())));
    }
    ribbon(to.on(true), &[m.at, m.at + way * 0.5, end], eye, |_| m.size * 3.0 * beat, |_| thin(m.ink, m.ink[3] * 0.3));
    let (right, up) = (to.right * m.size * 4.0 * beat, to.up * m.size * 4.0 * beat);
    blob(to.on(true), end, right, up, 9, thin(pale(m.ink, 0.4), 0.8), clear(m.ink));
    blob(to.on(true), m.at, right * 0.7, up * 0.7, 9, thin(pale(m.ink, 0.6), 0.9), clear(m.ink));
}

fn sun(m: &Mark, floor: Vec3, t: f32, now: f32, to: &mut Brush) {
    let c = thin(m.ink, m.ink[3] * (t * 8.0).min(1.0) * (1.0 - t * t));
    let r = m.size * ease(t * 3.0);
    let sides = if to.fine { 48 } else { 28 };
    hoop(to, m.add, floor, r, 0.08, sides, c);
    hoop(to, m.add, floor, r * 0.62, 0.1, sides, c);
    let s = to.on(m.add);
    glow(s, floor, Vec3::X * r, Vec3::Z * r, 20, thin(c, c[3] * 0.3));
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + now * 0.5;
        let (out, across) = (ahead(a), ahead(a + PI / 2.0));
        let far = if i % 2 == 0 { 0.95 } else { 0.8 };
        let foot = floor + out * r * 0.64;
        tri(s, [foot - across * r * 0.07, foot + across * r * 0.07, floor + out * r * far], [thin(c, c[3] * 0.6), thin(c, c[3] * 0.6), clear(c)]);
    }
}

fn cracks(m: &Mark, floor: Vec3, t: f32, to: &mut Brush) {
    let mut rand = Rand(m.seed | 1);
    let fade = (1.0 - t).sqrt();
    let grown = m.size * ease(t * 6.0);
    for i in 0..9 {
        let mut a = i as f32 / 9.0 * TAU + rand.both() * 0.25;
        let far = rand.within(0.55, 1.0);
        let mut points = [floor; 6];
        for k in 1..6 {
            a += rand.both() * 0.45;
            points[k] = points[k - 1] + ahead(a) * grown * far / 5.0;
        }
        for (add, wide, c) in [(false, 0.1, [0.01, 0.008, 0.012, 0.8 * fade]), (true, 0.035f32.max(to.eye.distance(floor) * 0.0022), thin(m.ink, m.ink[3] * fade * fade * fade))] {
            let rows = (0..6).map(|k| {
                let side = (points[k.max(1)] - points[k.max(1) - 1]).cross(Vec3::Y).normalize_or_zero() * wide * (1.0 - k as f32 / 5.5);
                let up = Vec3::Y * if add { 0.012 } else { 0.0 };
                [(points[k] - side + up, clear(c)), (points[k] + up, c), (points[k] + side + up, clear(c))]
            });
            band(to.on(add), rows);
        }
    }
}

fn web(m: &Mark, floor: Vec3, t: f32, to: &mut Brush) {
    let grown = m.size * ease(t * 5.0 + if m.life > 0.0 { 0.0 } else { 1.0 });
    let c = thin(m.ink, m.ink[3] * (1.0 - t * t));
    let mut rand = Rand(m.seed | 1);
    let far: [f32; 10] = std::array::from_fn(|_| rand.within(0.8, 1.05));
    let spoke = |i: usize, u: f32| floor + ahead(i as f32 / 10.0 * TAU + m.turn) * grown * far[i % 10] * u;
    let s = to.on(m.add);
    let mut line = |a: Vec3, b: Vec3, w: f32| {
        let side = (b - a).cross(Vec3::Y).normalize_or_zero() * w;
        face(s, [a - side, a + side, b + side, b - side], [c; 4]);
    };
    for i in 0..10 {
        line(floor, spoke(i, 1.0), 0.025);
        for u in [0.28, 0.5, 0.72, 0.92] {
            // Threads hang through towards the middle.
            let (a, b) = (spoke(i, u), spoke(i + 1, u));
            let mid = a.lerp(b, 0.5).lerp(floor, 0.1);
            line(a, mid, 0.018);
            line(mid, b, 0.018);
        }
    }
}
