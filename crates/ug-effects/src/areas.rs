//! Attacks that hit a circle of floor, each with its own picture.

use crate::{
    basics::*,
    hits::{Blow, splash},
    looks::*,
    pool::*,
};
use bevy::math::Vec3;
use std::f32::consts::TAU;

pub fn area(p: &mut Pool, l: &Look, b: &Blow) {
    let at = b.middle(l);
    let r = l.radius.clamp(0.8, 5.0);
    let c = l.ink;
    let up = at + Vec3::Y * 0.6;
    let first = b.nr == 0;
    let floor = Mark { at, size: r, turn: b.turn, ink: thin(hot(c, 1.4), 0.7), life: 0.6, ..Mark::default() };
    let grow = |crop: Crop, ink| Mark { sign: Sign::Grow(crop), ink, add: false, life: 0.8, ..floor };
    match l.way {
        Way::Anvil => {
            p.mark(Mark { sign: Sign::Cracks, ink: EMBER, life: 1.0, ..floor });
            p.mark(grow(Crop::Stone, STONE));
            sparks(p, up, Vec3::Y, c, 26.0, 6.5);
            crumbs(p, at, 12.0, STONE, 3.8, 0.075);
            dust(p, at, r * 0.7, 12.0, DUST);
            shock(p, at, r * 1.15, c);
            flash(p, up, c, 1.6);
            p.lamp(up, c, 2.4, 8.0, 0.45);
            p.shake(at, 0.16);
        }
        Way::Bell => {
            let mouth = b.from;
            for i in 0..4 {
                p.mark(Mark { sign: Sign::Ring(0.16), size: r * (1.0 + 0.12 * i as f32), age: -0.13 * i as f32, life: 0.7, ..floor });
                p.mark(Mark {
                    sign: Sign::Bubble,
                    at: mouth,
                    size: 0.6 + 0.55 * i as f32,
                    age: -0.1 * i as f32,
                    life: 0.35,
                    ink: thin(c, 0.4),
                    ..floor
                });
            }
            flash(p, mouth, c, 1.3);
            glitter(p, up, r * 0.7, 22.0, c);
            throw(p, Form::Note, mouth, 4.0, &[hot(c, 1.3)], 1.4, 0.09);
            p.lamp(mouth, c, 2.4, 8.0, 0.6);
            p.shake(at, 0.05);
        }
        Way::Pages => {
            p.burst(16.0, |k| {
                let a = k.one() * TAU;
                let out = ahead(a);
                Bit {
                    form: Form::Card,
                    at: at + out * k.within(0.3, 0.8) + Vec3::Y * k.within(0.3, 1.8),
                    go: ahead(a + 1.2) * r * k.within(1.4, 2.6) + Vec3::Y * k.within(-0.3, 1.2),
                    drag: 1.4,
                    pull: 1.2,
                    life: k.within(0.7, 1.4),
                    size: k.within(0.11, 0.17),
                    grow: 0.12,
                    ink: [0.8, 0.74, 0.58, 1.0],
                    end: [0.8, 0.74, 0.58, 1.0],
                    add: false,
                    turn: a,
                    spin: k.both() * 12.0,
                    ..Bit::default()
                }
            });
            p.mark(Mark {
                sign: Sign::Arc { from: 0.0, sweep: TAU * 0.95, tilt: 0.12 },
                at: up,
                turn: b.nr as f32 * 2.1,
                life: 0.4,
                ..floor
            });
            glitter(p, up, r * 0.6, 6.0, c);
        }
        Way::Erupt => {
            crumbs(p, at, 26.0, EARTH, 4.6, 0.09);
            crumbs(p, at, 9.0, STONE, 4.2, 0.08);
            dust(p, at, r, 12.0, DUST);
            impact(p, up, Vec3::Y, c, 1.5);
            p.mark(grow(Crop::Stone, EARTH));
            p.mark(Mark { sign: Sign::Cracks, ink: thin(c, 0.5), life: 1.0, ..floor });
            p.shake(at, 0.13);
        }
        Way::Heal => {
            p.mark(Mark { sign: Sign::Sun, life: 0.9, ..floor });
            column(p, at, r * 0.6, 4.0, c, 1.3);
            p.burst(26.0, |k| rising(k, at, r, Form::Plus, [0.5, 1.9, 0.45, 1.0]));
            glitter(p, up, r * 0.8, 20.0, c);
            p.lamp(up, c, 2.0, 9.0, 1.2);
        }
        Way::Blind => {
            p.burst(70.0, |k| {
                let way = k.dir();
                Bit {
                    form: if k.one() < 0.4 { Form::Star } else { Form::Soft },
                    at: up + way * 0.3,
                    go: way * r * k.within(1.2, 3.4),
                    drag: 3.4,
                    pull: 0.5,
                    age: -0.2 * k.one(),
                    life: k.within(0.4, 0.9),
                    size: k.within(0.04, 0.09),
                    grow: 0.02,
                    ink: hot(c, 1.7),
                    end: thin(c, 0.6),
                    spin: k.both() * 5.0,
                    ..Bit::default()
                }
            });
            mist(p, at, r * 0.7, 9.0, thin(c, 0.22), 0.7);
            flash(p, up, c, 1.8);
            p.lamp(up, c, 2.4, 8.0, 0.3);
        }
        Way::Whistle | Way::Rally => {
            // Around the one who calls: friends near get the glints of `follow`.
            let mouth = b.feet + Vec3::Y * b.tall * 0.85;
            for i in 0..3 {
                p.mark(Mark {
                    sign: Sign::Ring(0.12),
                    at: b.feet,
                    size: l.radius.max(2.5),
                    age: -0.16 * i as f32,
                    life: 0.8,
                    ink: thin(c, 0.7),
                    ..floor
                });
            }
            throw(p, Form::Note, mouth, 7.0, &[hot(c, 1.3), hot(c, 0.9)], 1.6, 0.1);
            if l.way == Way::Rally {
                p.mark(Mark { sign: Sign::Sun, at: b.feet, size: l.radius.max(2.0), life: 0.9, ink: thin(c, 0.5), ..floor });
                column(p, b.feet, 0.7, 5.0, c, 1.0);
                p.lamp(mouth, c, 1.8, 9.0, 0.8);
            }
        }
        Way::Hands => {
            p.mark(grow(Crop::Hands, thin(hot(c, 1.1), 1.0)));
            p.mark(Mark { sign: Sign::Disc, ink: thin(c, 0.35), life: 0.8, ..floor });
            mist(p, at, r, 16.0, [0.1, 0.32, 0.06, 0.32], 0.5);
            crumbs(p, at, 10.0, EARTH, 2.4, 0.07);
            p.lamp(up, c, 1.6, 8.0, 1.3);
        }
        Way::Quake => {
            for i in 0..3 {
                let part = 0.45 + 0.35 * i as f32;
                p.mark(Mark { size: r * part, age: -0.1 * i as f32, ..grow(Crop::Stone, STONE) });
                p.mark(Mark { sign: Sign::Ring(0.3), size: r * (0.6 + 0.4 * i as f32), age: -0.1 * i as f32, life: 0.5, ..floor });
            }
            p.mark(Mark { sign: Sign::Cracks, size: r * 1.2, life: 1.0, ..floor });
            crumbs(p, at, 18.0, STONE, 4.0, 0.085);
            dust(p, at, r, 18.0, DUST);
            p.shake(at, 0.2);
        }
        Way::Rain => rain(p, at, r, c),
        Way::Roots => {
            p.mark(grow(Crop::Roots, thin(hot(c, 0.7), 1.0)));
            if first {
                p.mark(Mark { sign: Sign::Disc, ink: [0.02, 0.0, 0.05, 0.8], add: false, life: 0.8, ..floor });
                p.mark(Mark { size: r * 0.55, age: -0.1, ..grow(Crop::Roots, thin(hot(c, 0.55), 1.0)) });
            }
            mist(p, at, r, 14.0, [0.06, 0.015, 0.11, 0.5], 0.55);
            crumbs(p, at, 10.0, EARTH, 3.2, 0.09);
            shock(p, at, r * 1.1, c);
            p.lamp(up, c, 1.6, 9.0, 0.8);
            p.shake(at, 0.08);
        }
        Way::Apart => {
            throw(p, Form::Chunk, up, 10.0, &[IRON, hot(IRON, 1.5)], 3.6, 0.13);
            throw(p, Form::Card, up, 6.0, &[IRON], 3.4, 0.2);
            sparks(p, up, Vec3::Y, c, 20.0, 6.0);
            flash(p, up, c, 1.8);
            shock(p, at, r, c);
            p.lamp(up, c, 2.0, 7.0, 0.4);
        }
        Way::Trap => {
            p.mark(Mark { size: r * 0.8, ..grow(Crop::Teeth, hot(IRON, 1.4)) });
            sparks(p, at + Vec3::Y * 0.3, Vec3::Y, c, 12.0, 4.0);
            dust(p, at, r * 0.7, 6.0, DUST);
        }
        Way::SkySword => {
            p.mark(Mark { sign: Sign::Sword, size: 1.0, life: 1.5, ..floor });
            p.mark(Mark { sign: Sign::Sun, size: r * 1.1, life: 0.8, ..floor });
            column(p, at, 1.1, 9.0, c, 0.9);
            // The bursts wait until the point is in the floor.
            for (i, age) in [-0.42, -0.5, -0.6].into_iter().enumerate() {
                p.mark(Mark { sign: Sign::Ring(0.25), size: r * (0.9 + 0.35 * i as f32), age, life: 0.6, ..floor });
            }
            p.burst(40.0, |k| {
                let way = k.dir();
                Bit {
                    form: Form::Streak,
                    at: at + Vec3::Y * 0.2,
                    go: Vec3::new(way.x, way.y.abs() + 0.2, way.z) * k.within(2.0, 7.0),
                    pull: 7.0,
                    age: -0.45,
                    life: k.within(0.4, 0.9),
                    size: 0.07,
                    ink: hot(c, 2.2),
                    end: c,
                    ..Bit::default()
                }
            });
            p.lamp(up + Vec3::Y, c, 3.5, 12.0, 1.0);
            p.shake(at, 0.16);
        }
        Way::Smoke => {
            mist(p, at, r * 0.8, 34.0, [0.07, 0.06, 0.1, 0.75], 0.75);
            flash(p, up, c, 1.0);
            throw(p, Form::Splinter, at, 4.0, &[IRON], 2.4, 0.03);
            glitter(p, up, r * 0.5, 7.0, c);
        }
        Way::Flop => {
            splash(p, at + Vec3::Y * 0.3, hot(c, 0.8), 30.0, 4.6);
            dust(p, at, r, 12.0, DUST);
            shock(p, at, r * 1.1, c);
            p.mark(Mark { sign: Sign::Disc, ink: thin(hot(c, 0.25), 0.7), add: false, life: 0.8, ..floor });
            p.shake(at, 0.1);
        }
        Way::Keg => {
            blast(p, at, r, 1.6);
            throw(p, Form::Splinter, up, 10.0, &[WOOD, IRON], 4.5, 0.07);
        }
        Way::Mushrooms => {
            p.mark(Mark { life: 1.3, ..grow(Crop::Mushrooms, thin(hot(c, 0.75), 1.0)) });
            p.mark(Mark { sign: Sign::Ring(0.3), life: 0.6, ..floor });
            spores(p, up, Vec3::Y * 0.7, r * 0.7, 26.0, c);
        }
        Way::Web => {
            p.mark(Mark { sign: Sign::Web, ink: thin(pale(c, 0.6), 0.85), add: false, life: 1.6, ..floor });
            glitter(p, at + Vec3::Y * 0.2, r * 0.7, 9.0, c);
        }
        Way::Frost => frost(p, at, r, c),
        Way::Whirl => {
            let turn = b.turn + b.nr as f32 * 1.9;
            for i in 0..2 {
                let sign = Sign::Arc { from: 0.0, sweep: TAU * 0.8, tilt: 0.12 - 0.24 * i as f32 };
                let at = b.feet + Vec3::Y * (0.6 + 0.6 * i as f32);
                p.mark(Mark { sign, at, turn: turn + i as f32 * 3.0, size: r + 0.4, life: 0.4, ..floor });
            }
            sparks(p, b.feet + Vec3::Y, Vec3::Y * 0.3, c, 9.0, 5.0);
            dust(p, b.feet, r, 5.0, DUST);
        }
        _ => {
            shock(p, at, r * 1.15, c);
            dust(p, at, r * 0.8, 9.0, DUST);
            crumbs(p, at, 6.0, STONE, 2.6, 0.08);
            p.mark(Mark { sign: Sign::Cracks, ink: thin(c, 0.7), life: 0.8, ..floor });
            p.shake(at, 0.07);
        }
    }
}

/// What the player sees shortly before it hits.
pub fn before(p: &mut Pool, l: &Look, b: &Blow, wait: f32) {
    if l.way != Way::Whirl && l.radius > 0.6 {
        warn(p, b.middle(l), l.radius.min(5.0), l.ink, wait);
    }
}
/// Comes up from the floor of a circle.
pub fn rising(k: &mut Rand, at: Vec3, r: f32, form: Form, c: ug_shape::Ink) -> Bit {
    Bit {
        form,
        at: at + k.disc(r) + Vec3::Y * 0.1,
        go: Vec3::Y * k.within(0.8, 2.0),
        drag: 0.4,
        age: -0.8 * k.one(),
        life: k.within(0.7, 1.4),
        size: k.within(0.08, 0.15),
        grow: 0.05,
        ink: c,
        end: c,
        ..Bit::default()
    }
}
/// Soft balls that sink slowly and swell.
pub fn spores(p: &mut Pool, at: Vec3, go: Vec3, spread: f32, n: f32, c: ug_shape::Ink) {
    p.burst(n, |k| {
        let big = k.one() < 0.4;
        Bit {
            at: at + k.dir() * spread * 0.6,
            go: go * k.within(0.6, 1.1) + k.dir() * 0.4,
            drag: 1.7,
            pull: 0.15,
            life: k.within(0.5, 1.2),
            size: if big { 0.14 } else { 0.035 },
            grow: if big { 0.42 } else { 0.02 },
            ink: if big { thin(hot(c, 0.45), 0.42) } else { hot(c, 1.6) },
            end: if big { thin(hot(c, 0.25), 0.0) } else { c },
            add: !big,
            spin: k.both(),
            ..Bit::default()
        }
    });
}
pub fn frost(p: &mut Pool, at: Vec3, r: f32, c: ug_shape::Ink) {
    let floor = Mark { at, size: r, ink: thin(hot(c, 1.3), 0.8), ..Mark::default() };
    p.mark(Mark { sign: Sign::Grow(Crop::Ice), size: r * 0.95, ink: thin(hot(c, 0.75), 1.0), add: false, life: 0.8, ..floor });
    p.mark(Mark { sign: Sign::Grow(Crop::Ice), size: r * 0.5, ink: thin(hot(c, 0.65), 1.0), add: false, age: -0.07, life: 0.8, ..floor });
    p.mark(Mark { sign: Sign::Disc, ink: [0.3, 0.55, 0.75, 0.55], add: false, life: 1.0, ..floor });
    shock(p, at, r * 1.15, c);
    glitter(p, at + Vec3::Y * 0.6, r * 0.8, 24.0, c);
    mist(p, at, r, 12.0, [0.35, 0.5, 0.62, 0.25], 0.6);
    p.lamp(at + Vec3::Y, c, 1.8, r * 2.0 + 4.0, 0.7);
}
/// One goes up, a hundred come down.
fn rain(p: &mut Pool, at: Vec3, r: f32, c: ug_shape::Ink) {
    p.burst(44.0, |k| {
        let (foot, wait) = (at + k.disc(r), k.one() * 0.8);
        Bit {
            form: Form::Streak,
            at: foot + Vec3::new(-1.2, 8.0, -0.8),
            go: Vec3::new(3.0, -20.0, 2.0),
            age: -wait,
            life: 0.4,
            size: 0.055,
            grow: 0.055,
            ink: hot(c, 2.0),
            end: hot(c, 2.4),
            ..Bit::default()
        }
    });
    p.burst(44.0, |k| Bit {
        form: Form::Star,
        at: at + k.disc(r) + Vec3::Y * 0.1,
        age: -0.4 - 0.8 * k.one(),
        life: 0.25,
        size: 0.3,
        grow: 0.05,
        ink: hot(c, 1.8),
        end: c,
        turn: k.one() * 3.0,
        ..Bit::default()
    });
    p.mark(Mark { sign: Sign::Disc, at, size: r * 1.1, ink: thin(c, 0.35), life: 1.4, ..Mark::default() });
    p.mark(Mark { sign: Sign::Ring(0.1), at, size: r, ink: thin(c, 0.8), life: 1.2, ..Mark::default() });
    dust(p, at, r * 0.7, 7.0, DUST);
    p.lamp(at + Vec3::Y, c, 1.8, 8.0, 1.0);
}
