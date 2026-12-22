//! The eleven spells of the keeper: large, because the player pays for them.

use crate::{areas::*, basics::*, pool::*};
use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::{CreatureId, SpellKind};
use ug_shape::Ink;

const VIOLET: Ink = [0.55, 0.14, 1.0, 1.0];

/// `at` on the floor, `r` metres for those that fall on an area, `tall` of the creature it falls on.
pub fn cast(p: &mut Pool, spell: SpellKind, at: Vec3, who: Option<CreatureId>, r: f32, tall: f32) {
    let middle = at + Vec3::Y * tall * 0.5;
    let floor = Mark { at, size: r, ..Mark::default() };
    match spell {
        SpellKind::Spark => {
            let c = hex(0xA8CCFF);
            for i in 0..5 {
                let a = i as f32 * 2.3;
                let sky = at + Vec3::new(a.sin() * 1.8, 11.0, a.cos() * 1.8 - 1.0);
                let foot = if i < 3 { middle } else { at + ahead(a) * 1.4 };
                let (size, age) = (if i == 0 { 0.13 } else { 0.07 }, -0.07 * i as f32);
                p.mark(Mark { sign: Sign::Bolt { to: foot }, at: sky, size, ink: hot(c, 2.6), age, life: 0.32, ..floor });
            }
            // Small ones run over the floor.
            for i in 0..6 {
                let to = at + ahead(i as f32 / 6.0 * TAU + 0.3) * 1.9 + Vec3::Y * 0.1;
                p.mark(Mark { sign: Sign::Bolt { to }, at: middle, size: 0.035, ink: hot(c, 2.2), age: -0.08, life: 0.5, ..floor });
            }
            flash(p, middle, c, 2.4);
            sparks(p, middle, Vec3::Y, c, 40.0, 7.5);
            shock(p, at, 2.4, c);
            p.mark(Mark { sign: Sign::Cracks, size: 1.5, ink: hot(c, 1.6), life: 2.4, ..floor });
            smoke(p, middle, 0.4, 8.0, 0.35);
            p.lamp(at + Vec3::Y * 2.0, c, 5.0, 16.0, 0.4);
            p.shake(at, 0.22);
        }
        SpellKind::Firestorm => {
            let c = hex(0xFF7A1C);
            disc(p, at, r * 1.25, thin(hot(c, 0.9), 0.6), 3.0);
            p.mark(Mark { sign: Sign::Ring(0.12), size: r * 1.1, ink: hot(c, 1.6), life: 0.8, ..floor });
            for i in 0..16 {
                let (foot, wait) = (at + p.rand.disc(r), 0.09 * i as f32);
                meteor(p, foot, wait);
            }
            p.burst(60.0, |k| Bit {
                ink: hot(GOLD, 2.2),
                end: EMBER,
                size: 0.06,
                age: -2.4 * k.one(),
                ..rising(k, at, r, Form::Streak, GOLD)
            });
            smoke(p, at + Vec3::Y * 2.0, r * 0.7, 14.0, 0.8);
            p.lamp(at + Vec3::Y * 2.0, c, 4.5, r * 2.0 + 9.0, 2.2);
            p.shake(at, 0.3);
        }
        SpellKind::Frost => {
            let c = hex(0x8FE0FF);
            frost(p, at, r, c);
            p.mark(Mark {
                sign: Sign::Grow(Crop::Ice),
                size: r * 0.72,
                ink: [0.3, 0.6, 0.9, 1.0],
                add: false,
                age: -0.12,
                life: 3.2,
                ..floor
            });
            // Snow for as long as they are cold.
            p.burst(110.0, |k| Bit {
                form: if k.one() < 0.35 { Form::Star } else { Form::Soft },
                at: at + k.disc(r * 1.05) + Vec3::Y * k.within(2.5, 4.5),
                go: Vec3::new(k.both() * 0.6, -1.5, k.both() * 0.6),
                age: -2.2 * k.one(),
                life: 1.9,
                size: k.within(0.05, 0.1),
                grow: 0.05,
                ink: [0.8, 1.2, 1.6, 0.9],
                end: [0.5, 0.9, 1.4, 0.7],
                spin: k.both() * 3.0,
                ..Bit::default()
            });
            column(p, at, r * 0.7, 5.0, c, 0.8);
            p.lamp(at + Vec3::Y * 1.5, c, 3.0, r * 2.0 + 7.0, 1.2);
            p.shake(at, 0.08);
        }
        SpellKind::Ward => {
            let c = hex(0x74B8FF);
            for i in 0..3 {
                let (size, age) = (tall * (0.75 + 0.25 * i as f32), -0.12 * i as f32);
                p.mark(Mark { sign: Sign::Bubble, at: middle, size, ink: thin(hot(c, 1.5), 0.8), on: who, age, life: 1.1, ..floor });
            }
            p.mark(Mark { sign: Sign::Grow(Crop::Shields), size: tall * 0.6 + 0.4, ink: hot(c, 1.2), add: false, life: 1.3, ..floor });
            shock(p, at, 1.8, c);
            glitter(p, middle, tall * 0.7, 26.0, c);
            p.lamp(middle, c, 2.4, 8.0, 0.8);
        }
        SpellKind::Mend => {
            let c = hex(0x8CFF7A);
            column(p, at, 1.0, 5.0, c, 1.2);
            p.mark(Mark { sign: Sign::Sun, size: 1.7, ink: thin(hot(c, 1.2), 0.8), life: 1.6, ..floor });
            // They wind up around it.
            p.burst(34.0, |k| {
                let (a, wait) = (k.one() * TAU, k.one() * 0.8);
                Bit {
                    form: if k.one() < 0.5 { Form::Plus } else { Form::Star },
                    at: at + ahead(a) * k.within(0.5, 1.1),
                    go: ahead(a + 1.7) * 1.1 + Vec3::Y * k.within(1.6, 2.8),
                    drag: 0.5,
                    age: -wait,
                    life: k.within(0.8, 1.3),
                    size: k.within(0.1, 0.17),
                    grow: 0.05,
                    ink: hot(c, 1.7),
                    end: hot(GOLD, 1.4),
                    ..Bit::default()
                }
            });
            p.lamp(middle + Vec3::Y, c, 2.2, 8.0, 1.0);
        }
        SpellKind::Reveal => {
            let c = hex(0xFFF0B8);
            for i in 0..4 {
                p.mark(Mark {
                    sign: Sign::Ring(0.1),
                    size: r * (0.7 + 0.12 * i as f32),
                    ink: thin(hot(c, 1.6), 0.8),
                    age: -0.18 * i as f32,
                    life: 1.3,
                    ..floor
                });
            }
            p.mark(Mark { sign: Sign::Sun, size: r * 0.55, ink: thin(hot(c, 1.2), 0.7), life: 2.4, ..floor });
            column(p, at, 1.4, 10.0, c, 1.6);
            // Mist that is blown away to all sides.
            p.burst(46.0, |k| {
                let way = k.flat();
                Bit {
                    at: at + way * k.within(0.3, 1.5) + Vec3::Y * k.within(0.3, 2.4),
                    go: way * r * k.within(0.8, 1.7),
                    drag: 1.3,
                    life: k.within(0.9, 1.7),
                    size: 0.5,
                    grow: 1.5,
                    ink: [0.1, 0.12, 0.2, 0.42],
                    end: [0.1, 0.12, 0.2, 0.0],
                    add: false,
                    ..Bit::default()
                }
            });
            glitter(p, at + Vec3::Y, r * 0.6, 40.0, c);
            p.lamp(at + Vec3::Y * 3.0, c, 4.0, r * 2.0, 1.8);
        }
        SpellKind::CaveIn => {
            for i in 0..26 {
                let k = &mut p.rand;
                let (foot, wait) = (at + k.disc(r.max(1.5)), 0.03 * i as f32);
                let (size, turn, spin) = (k.within(0.12, 0.42), k.one() * 6.0, k.both() * 8.0);
                p.put(Bit {
                    form: Form::Chunk,
                    at: foot + Vec3::Y * 6.5,
                    go: Vec3::Y * -5.0,
                    pull: 16.0,
                    age: -wait,
                    life: 1.5,
                    size,
                    grow: size,
                    ink: if i % 3 == 0 { STONE } else { EARTH },
                    end: EARTH,
                    add: false,
                    turn,
                    spin,
                    lands: true,
                    ..Bit::default()
                });
            }
            for i in 0..3 {
                p.burst(16.0, |k| {
                    let way = k.flat();
                    Bit {
                        at: at + way * k.within(0.2, r.max(1.0)) + Vec3::Y * 0.3,
                        go: way * k.within(1.0, 3.6) + Vec3::Y * k.within(0.3, 1.5),
                        drag: 1.8,
                        age: -0.5 - 0.22 * i as f32,
                        life: k.within(1.2, 2.6),
                        size: 0.4,
                        grow: k.within(1.0, 1.7),
                        ink: thin(DUST, 0.62),
                        end: clear(DUST),
                        add: false,
                        spin: k.both() * 0.6,
                        ..Bit::default()
                    }
                });
            }
            p.mark(Mark { sign: Sign::Cracks, size: r.max(1.5) * 1.4, ink: thin(DUST, 0.3), life: 2.6, ..floor });
            p.shake(at, 0.42);
        }
        SpellKind::Dread => {
            p.mark(Mark { sign: Sign::Face, size: r.clamp(1.6, 3.0) * 0.8, ink: hot(hex(0xFF5A2A), 1.7), add: false, life: 2.6, ..floor });
            for i in 0..3 {
                p.mark(Mark { sign: Sign::Ring(0.4), size: r * 1.2, ink: hot(VIOLET, 1.2), age: -0.3 * i as f32, life: 0.9, ..floor });
            }
            p.mark(Mark { size: r * 1.2, ink: [0.015, 0.0, 0.035, 0.85], add: false, life: 2.8, ..floor });
            p.burst(56.0, |k| {
                let way = k.flat();
                Bit {
                    at: at + way * k.within(0.2, 1.0) + Vec3::Y * 0.3,
                    go: way * r * k.within(0.6, 1.5) + Vec3::Y * 0.3,
                    drag: 1.4,
                    age: -0.7 * k.one(),
                    life: k.within(1.2, 2.2),
                    size: 0.35,
                    grow: 1.1,
                    ink: [0.06, 0.012, 0.13, 0.7],
                    end: [0.03, 0.0, 0.08, 0.0],
                    add: false,
                    spin: k.both(),
                    ..Bit::default()
                }
            });
            p.lamp(at + Vec3::Y * 2.0, VIOLET, 3.2, r * 2.0 + 6.0, 2.0);
            p.shake(at, 0.12);
        }
        SpellKind::Hurry => {
            let c = hex(0xFFB03A);
            // Lines that run round the feet faster and faster.
            for i in 0..4 {
                let sign = Sign::Arc { from: 0.0, sweep: 5.6, tilt: 0.1 * (i as f32 - 1.5) };
                let (up, age) = (Vec3::Y * (0.2 + tall * 0.27 * i as f32), -0.1 * i as f32);
                p.mark(Mark {
                    sign,
                    at: at + up,
                    turn: i as f32 * 1.8,
                    size: 1.05,
                    ink: thin(hot(c, 1.6), 0.9),
                    on: who,
                    age,
                    life: 0.55,
                    ..floor
                });
            }
            p.burst(34.0, |k| {
                let a = k.one() * TAU;
                Bit {
                    form: Form::Streak,
                    at: at + ahead(a) * 0.9 + Vec3::Y * k.one() * tall,
                    go: ahead(a + 1.5) * 6.0 + Vec3::Y,
                    drag: 1.0,
                    age: -0.5 * k.one(),
                    life: 0.4,
                    size: 0.06,
                    ink: hot(c, 2.2),
                    end: c,
                    ..Bit::default()
                }
            });
            dust(p, at, 1.0, 8.0, DUST);
            p.lamp(middle, c, 2.0, 7.0, 0.6);
        }
        SpellKind::CallWorker => {
            let c = hex(0xFFD07A);
            crumbs(p, at, 24.0, EARTH, 4.2, 0.11);
            dust(p, at, 1.1, 14.0, DUST);
            p.mark(Mark { sign: Sign::Cracks, size: 1.2, ink: thin(c, 0.7), life: 1.8, ..floor });
            shock(p, at, 1.6, c);
            flash(p, at + Vec3::Y * 0.6, c, 1.4);
            glitter(p, at + Vec3::Y * 0.7, 0.8, 16.0, c);
            throw(p, Form::Star, at + Vec3::Y * 0.4, 7.0, &[hot(c, 1.2)], 2.2, 0.15);
            p.lamp(at + Vec3::Y, c, 2.2, 7.0, 0.5);
        }
        SpellKind::Possess => {
            let head = at + Vec3::Y * tall * 0.85;
            gather(p, head, 50.0, VIOLET, 3.2);
            column(p, at, 0.8, 7.0, VIOLET, 0.9);
            p.mark(Mark {
                sign: Sign::Spell { to: head },
                at: head + Vec3::Y * 5.0,
                size: 0.9,
                ink: thin(hot(VIOLET, 1.8), 0.9),
                life: 0.8,
                ..floor
            });
            flash(p, head, VIOLET, 1.2);
            p.lamp(head, VIOLET, 2.4, 8.0, 0.7);
        }
    }
}

/// Comes down with a tail, bursts, leaves a fire. All its parts are made at once and wait for their moment.
fn meteor(p: &mut Pool, foot: Vec3, wait: f32) {
    const FALL: f32 = 0.42;
    let way = Vec3::new(4.0, -17.0, 3.0);
    let start = foot - way * FALL;
    for i in 0..7 {
        let late = i as f32 * 0.022;
        p.put(Bit {
            form: if i == 0 { Form::Soft } else { Form::Flame },
            at: start,
            go: way,
            age: -wait - late,
            life: FALL,
            size: 0.34 - 0.036 * i as f32,
            grow: 0.3 - 0.036 * i as f32,
            ink: if i == 0 { [3.0, 2.0, 0.9, 1.0] } else { FIRE },
            end: if i == 0 { [3.0, 1.6, 0.6, 1.5] } else { EMBER },
            ..Bit::default()
        });
    }
    let hit = -wait - FALL;
    p.burst(9.0, |k| Bit {
        form: Form::Flame,
        at: foot + k.dir() * 0.2 + Vec3::Y * 0.2,
        go: (k.dir() + Vec3::Y) * 1.6,
        drag: 2.0,
        pull: -2.0,
        age: hit,
        life: k.within(0.4, 0.8),
        size: 0.2,
        grow: 0.45,
        ink: FIRE,
        end: [0.8, 0.06, 0.01, 0.1],
        spin: k.both() * 3.0,
        ..Bit::default()
    });
    p.burst(5.0, |k| Bit {
        form: Form::Streak,
        at: foot + Vec3::Y * 0.15,
        go: (k.flat() + Vec3::Y * 1.2) * k.within(2.0, 4.0),
        pull: 9.0,
        age: hit,
        life: 0.7,
        size: 0.05,
        ink: hot(GOLD, 2.6),
        end: EMBER,
        lands: true,
        ..Bit::default()
    });
    p.mark(Mark { sign: Sign::Ring(0.3), at: foot, size: 1.1, ink: FIRE, age: hit, life: 0.4, ..Mark::default() });
}
