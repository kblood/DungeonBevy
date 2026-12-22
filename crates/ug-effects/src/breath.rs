//! What flows for a while: cones, beams, whirls. Fed every frame while the blow lasts.

use crate::{areas::spores, basics::*, hits::Blow, looks::*, pool::*};
use bevy::math::Vec3;
use ug_shape::Ink;

/// How far the ones of a cone fly from its middle line: half its width at the end over its length.
fn cone(r: &mut Rand, l: &Look, b: &Blow) -> Vec3 {
    let long = l.reach.max(1.0);
    let wide = (l.radius.max(long * 0.35) / long).min(0.9);
    let side = ahead(b.turn + std::f32::consts::FRAC_PI_2);
    (ahead(b.turn) + side * r.both() * wide + Vec3::Y * r.within(-0.12, 0.12)).normalize_or(Vec3::Z)
}

/// One frame of a cone or a whirl.
pub fn flow(p: &mut Pool, l: &Look, b: &Blow) {
    let (long, at, c) = (l.reach.max(1.5), b.from, l.ink);
    match l.way {
        Way::Fire => {
            p.rate(120.0, |r| {
                let speed = long * r.within(2.0, 2.9);
                Bit {
                    at,
                    go: cone(r, l, b) * speed - Vec3::Y * at.y * 0.7,
                    drag: 1.6,
                    pull: -2.6,
                    form: Form::Flame,
                    life: r.within(0.28, 0.5),
                    size: 0.09,
                    grow: r.within(0.28, 0.55),
                    ink: pale(FIRE, 0.25),
                    end: [0.85, 0.06, 0.01, 0.1],
                    spin: r.both() * 5.0,
                    ..Bit::default()
                }
            });
            p.rate(26.0, |r| Bit {
                form: Form::Streak,
                at,
                go: cone(r, l, b) * long * r.within(1.8, 3.0) + Vec3::Y * r.one(),
                pull: 3.0,
                drag: 1.0,
                life: r.within(0.5, 1.0),
                size: 0.04,
                ink: hot(GOLD, 2.6),
                end: EMBER,
                ..Bit::default()
            });
            p.rate(9.0, |r| Bit {
                at: at + ahead(b.turn) * long * 0.7,
                go: cone(r, l, b) + Vec3::Y,
                life: 1.2,
                size: 0.3,
                grow: 0.9,
                ink: SMOKE,
                end: clear(SMOKE),
                add: false,
                ..Bit::default()
            });
            let beat = 1.6 + 0.4 * (p.now * 37.0).sin();
            once(p, at + ahead(b.turn) * long * 0.45, hex(0xFF8A30), beat, 7.5);
        }
        Way::Spores => {
            p.rate(16.0, |r| Bit {
                at,
                go: cone(r, l, b) * long * r.within(1.6, 2.4),
                drag: 2.2,
                life: r.within(1.0, 1.9),
                size: 0.15,
                grow: r.within(0.5, 0.9),
                ink: thin(hot(c, 0.5), 0.5),
                end: thin(hot(c, 0.25), 0.0),
                add: false,
                spin: r.both(),
                ..Bit::default()
            });
            let (way, n) = (ahead(b.turn) * long * 1.4, 60.0 * p.dt);
            spores(p, at, way, 0.3, n, c);
        }
        Way::Coins => {
            p.rate(60.0, |r| Bit {
                form: Form::Coin,
                at,
                go: cone(r, l, b) * long * r.within(1.7, 2.7) + Vec3::Y * r.within(0.5, 2.2),
                pull: 9.0,
                life: r.within(0.9, 1.7),
                size: r.within(0.07, 0.11),
                grow: 0.08,
                ink: GOLD,
                end: GOLD,
                add: false,
                turn: r.one() * 6.0,
                spin: 8.0 + r.one() * 14.0,
                lands: true,
                ..Bit::default()
            });
            p.rate(18.0, |r| Bit {
                form: Form::Star,
                at: at + cone(r, l, b) * long * r.one(),
                life: 0.3,
                size: 0.18,
                ink: hot(GOLD, 2.4),
                end: GOLD,
                ..Bit::default()
            });
        }
        Way::Feathers => p.rate(110.0, |r| {
            let ink = r.pick(&[hot(c, 0.55), hot(c, 0.9), [0.05, 0.03, 0.09, 1.0]]);
            Bit {
                form: Form::Feather,
                at,
                go: cone(r, l, b) * long * r.within(1.9, 3.0),
                drag: 1.8,
                pull: 1.0,
                life: r.within(0.7, 1.4),
                size: r.within(0.11, 0.18),
                grow: 0.12,
                ink,
                end: ink,
                add: false,
                turn: r.one() * 6.0,
                spin: r.both() * 9.0,
                ..Bit::default()
            }
        }),
        Way::Whirl => {
            let turn = p.now * 13.0;
            for i in 0..2 {
                let a = turn + i as f32 * std::f32::consts::PI;
                let edge = b.feet + ahead(a) * l.radius.max(1.2) + Vec3::Y * 0.9;
                p.rate(50.0, |r| Bit {
                    form: Form::Streak,
                    at: edge + r.dir() * 0.15,
                    go: ahead(a + 1.4) * 7.0,
                    life: 0.3,
                    size: 0.06,
                    ink: thin(hot(c, 1.6), 0.8),
                    end: c,
                    ..Bit::default()
                });
            }
        }
        // Air: wings and horns.
        _ => p.rate(70.0, |r| Bit {
            form: if r.one() < 0.7 { Form::Streak } else { Form::Soft },
            at: at + r.dir() * 0.25,
            go: cone(r, l, b) * long * r.within(2.2, 3.4),
            drag: 1.5,
            life: r.within(0.3, 0.6),
            size: r.within(0.05, 0.1),
            grow: 0.16,
            ink: thin(pale(c, 0.4), 0.45),
            end: thin(c, 0.1),
            ..Bit::default()
        }),
    }
}
/// Each of the hits of a cone.
pub fn puff(p: &mut Pool, l: &Look, b: &Blow) {
    let waves = |size: f32, ink: Ink| Mark { sign: Sign::Waves(0.45), at: b.from, turn: b.turn, size, ink, life: 0.55, ..Mark::default() };
    match l.way {
        Way::Fire => flash(p, b.from, FIRE, 0.6),
        Way::Spores | Way::Coins => dust(p, b.feet, 0.6, 3.0, DUST),
        Way::Horn => {
            p.mark(waves(l.reach + 0.6, thin(hot(l.ink, 1.4), 0.9)));
            throw(p, Form::Note, b.from, 2.0, &[hot(l.ink, 1.3)], 1.6, 0.1);
        }
        _ => {
            p.mark(waves(l.reach + 0.4, thin(l.ink, 0.6)));
            dust(p, b.feet + ahead(b.turn), l.reach * 0.35, 9.0, DUST);
        }
    }
}

/// One frame of a beam, from the bone to a place on the foe.
pub fn beam(p: &mut Pool, l: &Look, from: Vec3, to: Vec3) {
    let c = l.ink;
    let (sign, size) = match l.way {
        Way::Lure => (Sign::Spell { to }, 0.55),
        Way::Drain => (Sign::Beam { to, wave: 0.28 }, 0.1),
        _ => (Sign::Beam { to, wave: 0.07 }, 0.16),
    };
    p.mark(Mark { sign, at: from, size, ink: thin(hot(c, 1.7), 0.9), life: 0.0, seed: 7, ..Mark::default() });
    let way = to - from;
    match l.way {
        // Life runs back to the one who drinks it.
        Way::Drain => p.rate(46.0, |r| {
            let life = r.within(0.35, 0.6);
            Bit {
                at: to + r.dir() * 0.3,
                go: -way / life + r.dir() * 0.4,
                life,
                size: 0.13,
                grow: 0.05,
                ink: hot(c, 2.0),
                end: pale(hot(c, 2.0), 0.5),
                ..Bit::default()
            }
        }),
        Way::Lure => p.rate(16.0, |r| Bit {
            form: Form::Star,
            at: to + r.dir() * 0.6,
            go: Vec3::Y * 0.5,
            life: 0.7,
            size: 0.13,
            ink: hot(c, 1.7),
            end: c,
            ..Bit::default()
        }),
        _ => {
            p.rate(40.0, |r| Bit {
                form: Form::Streak,
                at: to,
                go: (r.dir() - way.normalize_or_zero() * 0.6) * 3.5,
                pull: 5.0,
                life: 0.35,
                size: 0.05,
                ink: hot(c, 2.2),
                end: c,
                ..Bit::default()
            });
            p.rate(30.0, |r| Bit {
                at: from + way * r.one() + r.dir() * 0.12,
                go: Vec3::Y * 0.4,
                life: 0.5,
                size: 0.09,
                ink: thin(hot(c, 1.4), 0.6),
                end: c,
                ..Bit::default()
            });
        }
    }
    once(p, to, c, 1.4, 6.0);
}

/// A light for this frame only.
pub fn once(p: &mut Pool, at: Vec3, c: Ink, power: f32, reach: f32) {
    p.lamp(at, c, power, reach, 0.0);
}
