//! What happens in a dungeon besides fighting: digging, gold, arrivals, bars and farewells.

use crate::{areas::*, basics::*, paper::soul, pool::*};
use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::{Act, CreatureId, Status};
use ug_shape::{Ink, shade};

pub use crate::alarms::*;

const GREEN: Ink = [0.16, 1.0, 0.48, 1.0];

/// Gold that jumps up and falls back.
pub fn coins(p: &mut Pool, at: Vec3, n: f32) {
    throw(p, Form::Coin, at, n, &[GOLD, [0.85, 0.45, 0.08, 1.0]], 2.1, 0.085);
    glitter(p, at, 0.35, n * 0.8, GOLD);
}

/// One stroke of a worker at a tile.
pub fn stroke(p: &mut Pool, from: Vec3, tile: Vec3, act: Act, gold: bool, own: Ink) {
    let way = (tile - from).normalize_or(Vec3::Z);
    let at = from + way * 0.75 + Vec3::Y * 0.7;
    match act {
        Act::Dig | Act::Mine => {
            let gold = gold || act == Act::Mine;
            let c = if gold { hex(0xB08A3A) } else { EARTH };
            p.burst(6.0, |r| {
                let size = r.within(0.035, 0.1);
                let ink = shade(c, r.within(0.8, 1.5));
                Bit {
                    form: Form::Chunk,
                    at: at + r.dir() * 0.15,
                    go: -way * r.within(0.4, 2.0) + r.dir() * 0.9 + Vec3::Y * r.within(0.8, 2.4),
                    pull: 10.0,
                    life: r.within(0.6, 1.2),
                    size,
                    grow: size * 0.8,
                    ink,
                    end: ink,
                    add: false,
                    turn: r.one() * 6.0,
                    spin: r.both() * 14.0,
                    lands: true,
                    ..Bit::default()
                }
            });
            p.burst(2.5, |r| Bit {
                at: at + r.dir() * 0.2,
                go: -way * 0.6 + Vec3::Y * 0.4 + r.dir() * 0.3,
                drag: 1.5,
                life: r.within(0.6, 1.2),
                size: 0.15,
                grow: 0.45,
                ink: DUST,
                end: clear(DUST),
                add: false,
                spin: r.both(),
                ..Bit::default()
            });
            if gold {
                sparks(p, at, -way, GOLD, 5.0, 2.6);
                glitter(p, at, 0.35, 2.5, GOLD);
            } else {
                sparks(p, at, -way, GOLD, 1.2, 2.4);
            }
        }
        Act::Claim => {
            p.burst(3.0, |r| rising(r, tile, 0.8, Form::Star, hot(own, 1.7)));
            disc(p, tile, 0.95, thin(own, 0.22), 0.4);
        }
        Act::Fortify => {
            sparks(p, at + Vec3::Y * 0.3, -way, GOLD, 5.0, 2.8);
            crumbs(p, at, 1.5, STONE, 1.4, 0.05);
        }
        Act::Install | Act::Craft => sparks(p, at, Vec3::Y, GOLD, 9.0, 3.0),
        _ => sparks(p, at, -way, GOLD, 2.0, 2.0),
    }
}
/// The earth is out: the whole block comes down.
pub fn dug(p: &mut Pool, at: Vec3) {
    p.burst(26.0, |r| {
        let size = r.within(0.04, 0.16);
        let ink = shade(EARTH, r.within(0.7, 1.7));
        Bit {
            form: Form::Chunk,
            at: at + Vec3::new(r.both() * 0.8, r.within(0.3, 2.1), r.both() * 0.8),
            go: r.dir() * 1.4 + Vec3::Y * 0.8,
            pull: 10.0,
            life: r.within(0.9, 1.9),
            size,
            grow: size * 0.8,
            ink,
            end: ink,
            add: false,
            turn: r.one() * 6.0,
            spin: r.both() * 8.0,
            lands: true,
            ..Bit::default()
        }
    });
    dust(p, at, 1.1, 13.0, DUST);
    dust(p, at + Vec3::Y * 0.9, 0.7, 6.0, DUST);
}
pub fn claimed(p: &mut Pool, at: Vec3, c: Ink) {
    disc(p, at, 1.35, thin(hot(c, 0.9), 0.6), 0.9);
    p.mark(Mark { sign: Sign::Ring(0.14), at, size: 1.25, ink: thin(hot(c, 1.6), 0.8), life: 0.6, ..Mark::default() });
    p.burst(8.0, |r| rising(r, at, 0.9, Form::Star, hot(c, 1.8)));
}
pub fn built(p: &mut Pool, at: Vec3, nr: usize) {
    let wait = -0.035 * nr as f32;
    dust(p, at, 0.9, 3.0, DUST);
    p.mark(Mark { sign: Sign::Ring(0.2), at, size: 1.2, ink: thin(hot(GOLD, 1.2), 0.6), age: wait, life: 0.5, ..Mark::default() });
    p.burst(4.0, |r| {
        let b = rising(r, at, 0.9, Form::Star, hot(GOLD, 1.7));
        Bit { age: b.age + wait, ..b }
    });
}
pub fn learned(p: &mut Pool, at: Vec3) {
    let c = hex(0x9FD0FF);
    column(p, at, 0.6, 4.0, c, 1.0);
    glitter(p, at + Vec3::Y * 1.2, 0.8, 18.0, c);
    throw(p, Form::Card, at + Vec3::Y, 6.0, &[[0.8, 0.74, 0.58, 1.0]], 1.7, 0.13);
}

/// Out of the Hollow Way: light turns, somebody steps out of it.
pub fn came(p: &mut Pool, at: Vec3, own: Ink) {
    let c = hex(0x7FB4FF);
    column(p, at, 1.1, 5.5, c, 1.1);
    for i in 0..3 {
        p.mark(Mark {
            sign: Sign::Arc { from: 0.0, sweep: 5.4, tilt: 0.0 },
            at: at + Vec3::Y * (0.15 + 0.5 * i as f32),
            turn: i as f32 * 2.1,
            size: 1.7 - 0.3 * i as f32,
            ink: thin(hot(c, 1.5), 0.8),
            age: -0.1 * i as f32,
            life: 0.8,
            ..Mark::default()
        });
    }
    shock(p, at, 1.7, own);
    glitter(p, at + Vec3::Y, 0.9, 22.0, c);
    p.lamp(at + Vec3::Y * 1.5, c, 2.2, 8.0, 0.9);
}
pub fn left(p: &mut Pool, at: Vec3) {
    let c = hex(0x7FB4FF);
    gather(p, at + Vec3::Y, 26.0, c, 1.8);
    column(p, at, 0.8, 4.0, c, 0.9);
    dust(p, at, 0.8, 5.0, DUST);
}
pub fn picked(p: &mut Pool, at: Vec3) {
    p.burst(14.0, |r| Bit {
        form: Form::Streak,
        at: at + r.disc(0.5) + Vec3::Y * r.one(),
        go: Vec3::Y * r.within(3.0, 7.0),
        drag: 2.0,
        life: r.within(0.25, 0.5),
        size: 0.05,
        ink: hot(GOLD, 2.0),
        end: GOLD,
        ..Bit::default()
    });
    disc(p, at, 0.9, thin(GOLD, 0.45), 0.4);
}
/// The lantern shakes.
pub fn scolded(p: &mut Pool, head: Vec3) {
    let c = hex(0xFFC34A);
    let at = head + Vec3::Y * 0.4;
    for i in 0..8 {
        let way = ahead(i as f32 / 8.0 * TAU) + Vec3::Y * 0.3;
        p.put(Bit {
            form: Form::Streak,
            at: at + way * 0.3,
            go: way * 4.0,
            drag: 4.0,
            life: 0.3,
            size: 0.09,
            ink: hot(c, 2.2),
            end: c,
            ..Bit::default()
        });
    }
    flash(p, at, c, 0.9);
    p.lamp(at, c, 1.8, 6.0, 0.25);
}
pub fn level_up(p: &mut Pool, at: Vec3, tall: f32, who: CreatureId) {
    let c = hex(0xFFD45A);
    column(p, at, 0.75 + tall * 0.15, 6.0, c, 1.5);
    p.mark(Mark { sign: Sign::Sun, at, size: 1.6, ink: thin(hot(c, 1.3), 0.85), life: 1.7, on: Some(who), ..Mark::default() });
    shock(p, at, 2.1, c);
    p.burst(24.0, |r| rising(r, at, 0.9, Form::Star, hot(c, 2.0)));
    throw(p, Form::Star, at + Vec3::Y * tall, 6.0, &[hot(c, 1.3)], 2.4, 0.16);
    p.lamp(at + Vec3::Y * 1.6, c, 2.6, 9.0, 1.1);
}

pub fn afflicted(p: &mut Pool, at: Vec3, tall: f32, status: Status) {
    let up = at + Vec3::Y * tall * 0.6;
    match status {
        Status::Burn => flames(p, up, Vec3::Y * 1.5, 0.3, 6.0, 0.25),
        Status::Poison => mist(p, at, 0.4, 4.0, [0.13, 0.32, 0.04, 0.4], 0.3),
        Status::Stun => glitter(p, up + Vec3::Y * tall * 0.5, 0.4, 7.0, GOLD),
        Status::Slow | Status::Root => dust(p, at, 0.5, 3.0, DUST),
        Status::Blind => mist(p, up, 0.3, 5.0, SMOKE, 0.3),
        Status::Fear => mist(p, up, 0.3, 5.0, [0.07, 0.015, 0.14, 0.5], 0.3),
        Status::Shield => glitter(p, up, 0.6, 9.0, hex(0x9CC8FF)),
        Status::Rally | Status::Haste => {
            p.mark(Mark { sign: Sign::Ring(0.25), at, size: 1.0, ink: hot(hex(0xFFB84A), 1.5), life: 0.5, ..Mark::default() });
            p.burst(8.0, |r| rising(r, at, 0.5, Form::Streak, hot(hex(0xFFB84A), 1.8)));
        }
        Status::Drain => glitter(p, up, 0.4, 7.0, GREEN),
        _ => {}
    }
}

pub fn downed(p: &mut Pool, at: Vec3, tall: f32) {
    dust(p, at, 0.6 + tall * 0.3, 12.0, DUST);
    shock(p, at, 1.1, thin(DUST, 0.5));
    p.mark(Mark { sign: Sign::Dizzy, at: at + Vec3::Y * 0.8, size: 0.45, ink: hot(GOLD, 1.7), life: 3.5, ..Mark::default() });
    throw(p, Form::Star, at + Vec3::Y * 0.6, 5.0, &[hot(GOLD, 1.2)], 1.7, 0.13);
}
/// No blood: a puff, and a small light that goes up.
pub fn died(p: &mut Pool, at: Vec3, c: Ink) {
    p.burst(20.0, |r| {
        let out = r.dir();
        Bit {
            at: at + out * 0.3 + Vec3::Y * 0.4,
            go: out * 1.6 + Vec3::Y * 0.5,
            drag: 2.6,
            life: r.within(0.7, 1.5),
            size: 0.25,
            grow: 0.75,
            ink: [0.42, 0.4, 0.42, 0.55],
            end: [0.3, 0.3, 0.33, 0.0],
            add: false,
            spin: r.both(),
            ..Bit::default()
        }
    });
    soul(at + Vec3::Y * 0.5, c, p);
    p.lamp(at + Vec3::Y, c, 1.0, 5.0, 1.2);
}
/// Falls to grey dust and bones.
pub fn withers(p: &mut Pool, at: Vec3) {
    let ash = [0.24, 0.23, 0.23, 0.62];
    p.burst(30.0, |r| {
        let out = r.flat() * r.within(0.0, 0.5);
        Bit {
            at: at + out + Vec3::Y * r.within(0.2, 1.7),
            go: out * 0.9 - Vec3::Y * r.within(0.3, 1.2),
            drag: 0.8,
            life: r.within(0.8, 2.0),
            size: 0.16,
            grow: 0.6,
            ink: ash,
            end: clear(ash),
            add: false,
            spin: r.both(),
            ..Bit::default()
        }
    });
    p.burst(13.0, |r| Bit {
        form: Form::Bone,
        at: at + r.disc(0.35) + Vec3::Y * r.within(0.4, 1.6),
        go: r.flat() * 0.7 + Vec3::Y * 0.6,
        pull: 9.0,
        life: r.within(2.2, 3.2),
        size: r.within(0.13, 0.22),
        grow: 0.16,
        ink: BONES,
        end: BONES,
        add: false,
        turn: r.one() * 6.0,
        spin: r.both() * 6.0,
        lands: true,
        ..Bit::default()
    });
    dust(p, at, 0.9, 8.0, ash);
}
/// Green light calls the bones together.
pub fn rises(p: &mut Pool, at: Vec3) {
    column(p, at, 0.95, 4.6, GREEN, 1.9);
    p.mark(Mark { sign: Sign::Sun, at, size: 1.5, ink: thin(hot(GREEN, 1.1), 0.8), life: 2.0, ..Mark::default() });
    for i in 0..3 {
        p.mark(Mark { sign: Sign::Ring(0.2), at, size: 1.9, ink: hot(GREEN, 1.3), age: -0.28 * i as f32, life: 0.8, ..Mark::default() });
    }
    p.mark(Mark {
        sign: Sign::Grow(Crop::Hands),
        at,
        size: 1.0,
        ink: thin(hot(GREEN, 0.8), 1.0),
        add: false,
        life: 1.4,
        ..Mark::default()
    });
    p.burst(46.0, |r| {
        let (from, wait) = (r.flat() * r.within(0.8, 1.7), r.one());
        Bit {
            at: at + from,
            go: -from * 0.8 + Vec3::Y * r.within(0.9, 2.4),
            age: -wait,
            life: 1.0,
            size: r.within(0.06, 0.16),
            grow: 0.03,
            ink: hot(GREEN, 1.8),
            end: hot(GREEN, 1.2),
            ..Bit::default()
        }
    });
    p.lamp(at + Vec3::Y * 1.2, GREEN, 3.0, 9.0, 1.8);
}
/// A feast for somebody who has signed.
pub fn turned(p: &mut Pool, at: Vec3, tall: f32, own: Ink) {
    let up = at + Vec3::Y * (tall + 0.3);
    throw(p, Form::Card, up, 60.0, &FEAST, 3.0, 0.07);
    // The forms, signed three times.
    throw(p, Form::Card, up, 9.0, &[[0.86, 0.8, 0.66, 1.0]], 2.4, 0.2);
    throw(p, Form::Star, up, 9.0, &[hot(GOLD, 1.4), hot(own, 1.5)], 2.8, 0.17);
    shock(p, at, 2.0, own);
    column(p, at, 0.9, 5.0, own, 1.0);
    flash(p, up, own, 1.3);
    p.lamp(up, GOLD, 2.4, 8.0, 0.9);
}
pub fn jailed(p: &mut Pool, at: Vec3) {
    dust(p, at, 1.3, 14.0, DUST);
    shock(p, at, 1.5, IRON);
    // The clang runs along the bars.
    for i in 0..10 {
        let way = ahead(i as f32 / 10.0 * TAU);
        sparks(p, at + way * 0.9 + Vec3::Y * 1.3, way, hex(0xFFE0A0), 1.6, 2.4);
        let bar = Bit {
            form: Form::Splinter,
            at: at + way * 0.95 + Vec3::Y * 2.6,
            go: Vec3::Y * -7.0,
            pull: 12.0,
            life: 0.5,
            size: 0.13,
            grow: 0.13,
            ink: IRON,
            end: IRON,
            add: false,
            lands: true,
            ..Bit::default()
        };
        p.put(bar);
    }
    p.mark(Mark { sign: Sign::Waves(3.1), at: at + Vec3::Y * 1.2, size: 2.2, ink: [0.8, 0.85, 1.0, 0.5], life: 0.5, ..Mark::default() });
    p.shake(at, 0.04);
}
