//! What makes everybody look up: horns, traps, broken doors, and blows at the Ember.

use crate::{areas::*, basics::*, pool::*};
use bevy::math::Vec3;
use ug_contract::TrapKind;
use ug_shape::shade;

pub fn broke_out(p: &mut Pool, at: Vec3) {
    throw(p, Form::Splinter, at + Vec3::Y, 16.0, &[IRON, shade(IRON, 1.5)], 4.4, 0.075);
    crumbs(p, at, 12.0, STONE, 3.4, 0.1);
    dust(p, at, 1.5, 18.0, DUST);
    flash(p, at + Vec3::Y, GOLD, 1.5);
    sparks(p, at + Vec3::Y, Vec3::Y, GOLD, 22.0, 5.5);
    shock(p, at, 2.2, GOLD);
    p.shake(at, 0.12);
}
pub fn door_broken(p: &mut Pool, at: Vec3) {
    let up = at + Vec3::Y * 1.1;
    throw(p, Form::Splinter, up, 34.0, &[WOOD, shade(WOOD, 1.6), shade(WOOD, 0.6)], 4.2, 0.085);
    throw(p, Form::Card, up, 7.0, &[shade(WOOD, 1.2), IRON], 3.2, 0.2);
    throw(p, Form::Chunk, up, 6.0, &[IRON], 3.0, 0.07);
    dust(p, at, 1.6, 20.0, DUST);
    sparks(p, up, Vec3::Y, GOLD, 12.0, 4.5);
    p.shake(at, 0.16);
}

pub fn core_hit(p: &mut Pool, at: Vec3, shake: f32) {
    let c = hex(0xFF5A1C);
    for i in 0..2 {
        p.mark(Mark { sign: Sign::Ring(0.05), at, size: 3.4 + 1.2 * i as f32, ink: hot(c, 1.6), age: -0.1 * i as f32, life: 0.5, ..Mark::default() });
    }
    p.mark(Mark { sign: Sign::Bubble, at: at + Vec3::Y * 1.7, size: 2.3, ink: thin(hot(c, 1.6), 0.7), life: 0.35, ..Mark::default() });
    sparks(p, at + Vec3::Y * 2.0, Vec3::Y, c, 30.0, 6.0);
    p.lamp(at + Vec3::Y * 2.6, c, 4.0, 13.0, 0.4);
    p.shake(at, shake);
}
/// The Ember goes out: all its light at once, and then the dark.
pub fn core_lost(p: &mut Pool, at: Vec3) {
    let c = hex(0xFF8A30);
    let heart = at + Vec3::Y * 2.0;
    gather(p, heart, 80.0, c, 6.0);
    for i in 0..5 {
        p.mark(Mark {
            sign: Sign::Ring(0.18),
            at,
            size: 5.0 + 3.0 * i as f32,
            ink: hot(c, 2.0),
            age: -0.3 - 0.22 * i as f32,
            life: 1.3,
            ..Mark::default()
        });
    }
    column(p, at, 2.6, 16.0, c, 2.6);
    p.mark(Mark { sign: Sign::Cracks, at, size: 5.0, ink: hot(EMBER, 1.3), life: 6.0, ..Mark::default() });
    p.burst(150.0, |r| {
        let way = r.dir();
        Bit {
            form: if r.one() < 0.4 { Form::Streak } else { Form::Soft },
            at: heart + way * 0.4,
            go: Vec3::new(way.x, way.y.abs(), way.z) * r.within(2.0, 9.0),
            drag: 1.1,
            pull: 1.6,
            age: -0.35,
            life: r.within(1.5, 4.0),
            size: r.within(0.03, 0.08),
            grow: 0.02,
            ink: hot(c, 2.0),
            end: EMBER,
            ..Bit::default()
        }
    });
    crumbs(p, heart, 40.0, STONE, 5.5, 0.2);
    smoke(p, heart, 1.6, 36.0, 1.3);
    dust(p, at, 4.0, 30.0, DUST);
    p.lamp(heart + Vec3::Y, c, 7.0, 24.0, 2.2);
    p.shake(at, 0.8);
}

/// Horns at the entrance: they are coming.
pub fn wave(p: &mut Pool, at: Vec3, size: u8) {
    let c = hex(0xFFD47A);
    let up = at + Vec3::Y * 1.6;
    for i in 0..4 {
        p.mark(Mark { sign: Sign::Waves(3.1), at: up, size: 5.5, ink: hot(c, 1.5), age: -0.45 * i as f32, life: 1.1, ..Mark::default() });
        p.mark(Mark {
            sign: Sign::Ring(0.1),
            at,
            size: 4.5 + i as f32,
            ink: hot(c, 1.3),
            age: -0.45 * i as f32,
            life: 1.0,
            ..Mark::default()
        });
    }
    column(p, at, 1.6, 12.0, c, 2.4);
    throw(p, Form::Note, up, 6.0 + f32::from(size), &[hot(c, 1.2), hot(c, 0.8)], 2.4, 0.14);
    dust(p, at, 2.0, 22.0, DUST);
    glitter(p, up, 1.6, 30.0, c);
    p.lamp(up + Vec3::Y * 1.5, c, 4.5, 16.0, 2.0);
}

pub fn trap(p: &mut Pool, kind: TrapKind, at: Vec3, aim: Vec3) {
    let up = at + Vec3::Y;
    match kind {
        TrapKind::Gong => {
            let c = hex(0xFFC24A);
            for i in 0..5 {
                p.mark(Mark {
                    sign: Sign::Ring(0.08),
                    at,
                    size: 7.0,
                    ink: thin(hot(c, 1.5), 0.8),
                    age: -0.2 * i as f32,
                    life: 1.3,
                    ..Mark::default()
                });
                p.mark(Mark {
                    sign: Sign::Bubble,
                    at: up,
                    size: 0.8 + 0.5 * i as f32,
                    ink: thin(c, 0.4),
                    age: -0.09 * i as f32,
                    life: 0.35,
                    ..Mark::default()
                });
            }
            flash(p, up, c, 1.2);
            throw(p, Form::Note, up, 6.0, &[hot(c, 1.3)], 1.8, 0.11);
            p.lamp(up, c, 2.4, 9.0, 0.6);
        }
        TrapKind::Gas => {
            let c = hex(0x9DFF3C);
            spores(p, at + Vec3::Y * 0.4, Vec3::Y * 1.3, 1.6, 50.0, c);
            mist(p, at, 2.2, 22.0, [0.16, 0.34, 0.05, 0.42], 0.8);
        }
        TrapKind::Frost => frost(p, at, 2.6, hex(0x8FE0FF)),
        TrapKind::Snap => {
            let teeth =
                Mark { sign: Sign::Grow(Crop::Teeth), at, size: 0.75, ink: hot(IRON, 1.5), add: false, life: 1.6, ..Mark::default() };
            p.mark(teeth);
            sparks(p, at + Vec3::Y * 0.4, Vec3::Y, GOLD, 14.0, 4.0);
            dust(p, at, 0.9, 7.0, DUST);
            p.shake(at, 0.03);
        }
        TrapKind::Boulder => {
            // It ends at a wall.
            crumbs(p, aim + Vec3::Y * 0.8, 34.0, STONE, 4.4, 0.17);
            dust(p, aim, 1.8, 24.0, DUST);
            shock(p, aim, 2.0, DUST);
            p.shake(aim, 0.25);
        }
        TrapKind::Dart => {
            sparks(p, aim + Vec3::Y * 0.9, Vec3::Y, GOLD, 8.0, 3.4);
        }
    }
}
