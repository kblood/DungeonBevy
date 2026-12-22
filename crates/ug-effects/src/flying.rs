//! Shots: the solid bodies, what they trail, and how they end.

use crate::{
    areas,
    basics::*,
    hits::{splash, touch_of},
    looks::*,
    pool::*,
};
use bevy::math::{Quat, Vec3};
use ug_shape::{Shape, shade};

/// Which of the materials a body wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    Solid,
    Metal,
    Glow,
}
/// Those that have a body; the others are light and drops only.
pub const BODIES: [Way; 9] = [Way::Arrow, Way::Bolt, Way::Dagger, Way::Pebble, Way::Slag, Way::Iron, Way::Boulder, Way::Skull, Way::Bomb];

/// A body that flies along +z.
pub fn body(way: Way) -> (Shape, Coat) {
    let mut s = Shape::default();
    let v = Vec3::new;
    let shaft = |s: &mut Shape, long: f32, r: f32, wood, tip, feather| {
        s.taper(v(0.0, 0.0, -long), v(0.0, 0.0, long * 0.8), r, r, 5, wood);
        s.taper(v(0.0, 0.0, long * 0.75), v(0.0, 0.0, long * 1.15), r * 3.2, 0.0, 4, tip);
        for turn in [0.0f32, 2.09, 4.19] {
            let out = v(turn.sin(), turn.cos(), 0.0) * r * 5.0;
            s.quad(
                [v(0.0, 0.0, -long), v(0.0, 0.0, -long * 0.6), out + v(0.0, 0.0, -long * 0.75), out + v(0.0, 0.0, -long * 1.1)],
                feather,
            );
            s.quad(
                [out + v(0.0, 0.0, -long * 1.1), out + v(0.0, 0.0, -long * 0.75), v(0.0, 0.0, -long * 0.6), v(0.0, 0.0, -long)],
                feather,
            );
        }
    };
    let coat = match way {
        Way::Bolt => {
            shaft(&mut s, 0.42, 0.035, hex(0x8A5A30), hex(0xD8DEE6), hex(0xC83A28));
            Coat::Solid
        }
        Way::Dagger => {
            s.taper(v(0.0, 0.0, -0.05), v(0.0, 0.0, 0.34), 0.06, 0.0, 4, hex(0xE4EEF8));
            s.cuboid(v(0.0, 0.0, -0.06), v(0.1, 0.02, 0.02), Quat::IDENTITY, hex(0xC89A3A));
            s.taper(v(0.0, 0.0, -0.24), v(0.0, 0.0, -0.06), 0.03, 0.03, 5, hex(0x6A2A48));
            Coat::Metal
        }
        Way::Pebble => {
            s.ball(Vec3::ZERO, v(0.12, 0.1, 0.13), 6, hex(0x8B868E));
            Coat::Solid
        }
        Way::Slag => {
            s.ball(Vec3::ZERO, Vec3::splat(0.12), 6, hex(0xFF7A20));
            Coat::Glow
        }
        Way::Iron => {
            s.cuboid(Vec3::ZERO, v(0.1, 0.07, 0.28), Quat::from_rotation_z(0.4), hex(0xFF7A1C));
            s.cuboid(v(0.0, 0.0, 0.22), v(0.08, 0.055, 0.12), Quat::from_rotation_z(0.4), hex(0xFFD070));
            Coat::Glow
        }
        Way::Boulder => {
            let (stone, dark, moss) = (hex(0x8A7E7A), hex(0x6B5E5C), hex(0x6F7A4A));
            s.ball(Vec3::ZERO, v(0.42, 0.4, 0.42), 8, stone);
            for (at, r, c) in [
                (v(0.22, 0.12, 0.16), 0.27, dark),
                (v(-0.2, 0.16, -0.12), 0.29, stone),
                (v(0.05, -0.24, 0.17), 0.26, dark),
                (v(-0.1, 0.27, 0.13), 0.2, moss),
                (v(0.14, -0.05, -0.28), 0.24, dark),
            ] {
                s.ball(at, Vec3::splat(r), 7, c);
            }
            Coat::Solid
        }
        Way::Skull => {
            let bone = hex(0xEFE4C4);
            s.ball(v(0.0, 0.05, 0.0), v(0.2, 0.2, 0.22), 9, bone);
            s.cuboid(v(0.0, -0.13, 0.1), v(0.11, 0.07, 0.1), Quat::IDENTITY, shade(bone, 0.85));
            for x in [-0.085, 0.085] {
                s.ball(v(x, 0.05, 0.17), v(0.055, 0.065, 0.06), 6, hex(0x1A1410));
            }
            for x in [-0.06, 0.0, 0.06] {
                s.cuboid(v(x, -0.13, 0.205), v(0.02, 0.05, 0.01), Quat::IDENTITY, hex(0x2A2018));
            }
            s.taper(v(0.0, 0.14, -0.02), v(0.0, 0.3, -0.04), 0.23, 0.17, 9, hex(0x6A7078));
            Coat::Solid
        }
        Way::Bomb => {
            s.ball(Vec3::ZERO, Vec3::splat(0.2), 9, hex(0x2C2A33));
            s.taper(v(0.0, 0.16, 0.0), v(0.0, 0.25, 0.0), 0.07, 0.07, 6, hex(0x8A8A92));
            s.taper(v(0.0, 0.24, 0.0), v(0.05, 0.36, 0.0), 0.02, 0.015, 4, hex(0xD8C090));
            s.ball(v(-0.07, 0.09, 0.14), Vec3::splat(0.05), 5, hex(0x7A7888));
            Coat::Solid
        }
        _ => {
            shaft(&mut s, 0.38, 0.018, hex(0xB08048), hex(0xD0D8DC), hex(0xF4ECD8));
            Coat::Solid
        }
    };
    (s, coat)
}

/// How high it is thrown, for a throw of eight metres.
pub fn lob(way: Way) -> f32 {
    match way {
        Way::Boulder => 1.9,
        Way::Bomb | Way::Bottle => 1.7,
        Way::Skull | Way::Acid | Way::Iron | Way::Wax => 1.2,
        Way::Pebble | Way::Net | Way::Thread => 0.8,
        Way::Slag | Way::Ink => 0.5,
        _ => 0.0,
    }
}
/// Turns a second, over its own front.
pub fn tumble(way: Way) -> f32 {
    match way {
        Way::Skull => 9.0,
        Way::Dagger => 22.0,
        Way::Bomb | Way::Boulder => 7.0,
        Way::Iron | Way::Pebble | Way::Slag => 12.0,
        _ => 0.0,
    }
}

/// One frame of a flight. `go`: metres a second.
pub fn tail(p: &mut Pool, l: &Look, at: Vec3, go: Vec3) {
    let c = l.ink;
    let back = -go.normalize_or_zero();
    let now = p.now;
    // Drawn anew each frame at the place where it is.
    let mut dot = |form: Form, size: f32, ink, add: bool, turn: f32| {
        p.put(Bit { form, at, go, life: 0.0, size, grow: size, ink, end: ink, add, turn, ..Bit::default() })
    };
    let (streaks, wide, tail_ink) = match l.way {
        Way::Arrow | Way::Bolt | Way::Dagger | Way::Pebble => (30.0, 0.045, thin(pale(c, 0.4), 0.5)),
        Way::Boulder => (0.0, 0.0, c),
        Way::Net => {
            dot(Form::Card, 0.34, thin([0.75, 0.72, 0.66, 1.0], 0.8), false, now * 7.0);
            dot(Form::Card, 0.3, thin([0.45, 0.42, 0.38, 1.0], 0.9), false, now * 7.0 + 1.3);
            (12.0, 0.05, thin(c, 0.4))
        }
        Way::Skull => {
            dot(Form::Soft, 0.5, thin(hot(hex(0x6DFFB0), 0.9), 0.5), true, 0.0);
            (30.0, 0.08, hot(hex(0x6DFFB0), 1.2))
        }
        Way::Bomb => (0.0, 0.0, c),
        Way::Void => {
            dot(Form::Soft, 1.05, [0.02, 0.0, 0.05, 1.0], false, 0.0);
            dot(Form::Soft, 0.8, [0.01, 0.0, 0.03, 1.0], false, 0.0);
            dot(Form::Star, 0.85, thin(hot(c, 1.7), 0.9), true, now * 4.0);
            dot(Form::Soft, 1.2, thin(hot(c, 1.2), 0.5), true, 0.0);
            (26.0, 0.18, hot(c, 1.3))
        }
        Way::Star | Way::Light => {
            let size = if l.way == Way::Star { 0.4 } else { 0.55 };
            dot(Form::Star, size * 1.3, hot(c, 2.4), true, now * 6.0);
            dot(Form::Star, size * 0.9, hot(c, 2.4), true, 0.8 - now * 4.0);
            dot(Form::Soft, size, hot(c, 1.6), true, 0.0);
            (50.0, 0.1, hot(c, 1.8))
        }
        Way::Hex => {
            dot(Form::Soft, 0.22, hot(c, 2.6), true, 0.0);
            dot(Form::Star, 0.5, hot(c, 1.7), true, now * 9.0);
            dot(Form::Soft, 0.6, thin(c, 0.35), true, 0.0);
            (55.0, 0.09, hot(c, 1.7))
        }
        Way::Iron | Way::Slag => {
            dot(Form::Soft, 0.45, thin(hot(c, 1.4), 0.55), true, 0.0);
            (45.0, 0.05, hot(c, 2.0))
        }
        // Drops, wax, ink, bottles, balls of thread.
        _ => {
            dot(Form::Soft, 0.34, thin(shade(c, 0.45), 1.0), false, 0.0);
            dot(Form::Soft, 0.24, thin(shade(c, 0.9), 1.0), false, 0.0);
            dot(Form::Soft, 0.42, thin(hot(c, 0.8), 0.4), true, 0.0);
            (26.0, 0.09, thin(hot(c, 0.9), 0.8))
        }
    };
    let wet = matches!(l.way, Way::Acid | Way::Wax | Way::Ink | Way::Bottle);
    p.rate(streaks, |r| Bit {
        form: if wet || r.one() < 0.3 { Form::Soft } else { Form::Streak },
        at: at + back * r.one() * 0.4 + r.dir() * wide * 1.3,
        go: go * 0.12 + r.dir() * 0.4,
        pull: if wet { 7.0 } else { 0.0 },
        life: r.within(0.2, 0.5),
        size: wide,
        grow: 0.015,
        ink: tail_ink,
        end: clear(tail_ink),
        add: !wet,
        ..Bit::default()
    });
    match l.way {
        Way::Bomb => {
            let fuse = at + Vec3::Y * 0.36;
            p.rate(70.0, |r| Bit {
                form: Form::Streak,
                at: fuse,
                go: r.dir() * 2.4,
                pull: 4.0,
                life: 0.22,
                size: 0.035,
                ink: hot(GOLD, 3.0),
                end: EMBER,
                ..Bit::default()
            });
            p.rate(12.0, |r| Bit {
                at: fuse,
                go: Vec3::Y * 0.4,
                life: 0.7,
                size: 0.08,
                grow: 0.25,
                ink: SMOKE,
                end: clear(SMOKE),
                add: false,
                spin: r.both(),
                ..Bit::default()
            });
        }
        Way::Boulder => p.rate(22.0, |r| Bit {
            form: Form::Chunk,
            at: at + r.dir() * 0.35,
            go: go * 0.25,
            pull: 9.0,
            life: 0.7,
            size: r.within(0.03, 0.07),
            grow: 0.03,
            ink: STONE,
            end: STONE,
            add: false,
            spin: 9.0,
            lands: true,
            ..Bit::default()
        }),
        Way::Star | Way::Light | Way::Hex | Way::Void | Way::Iron => crate::breath::once(p, at, c, 1.1, 5.0),
        _ => {}
    }
}

/// It meets somebody, or the floor.
pub fn burst(p: &mut Pool, l: &Look, at: Vec3) {
    let c = l.ink;
    let floor = Vec3::new(at.x, 0.0, at.z);
    let r = l.radius;
    match l.way {
        Way::Bomb => blast(p, floor, r.max(1.0), 1.1),
        Way::Boulder => {
            crumbs(p, at, 18.0, STONE, 3.8, 0.15);
            dust(p, floor, 1.2, 14.0, DUST);
            shock(p, floor, 1.4, DUST);
            p.mark(Mark { sign: Sign::Cracks, at: floor, size: 1.1, ink: thin(c, 0.4), life: 2.0, ..Mark::default() });
            p.shake(at, 0.1);
        }
        Way::Skull => {
            throw(p, Form::Bone, at, 4.0, &[BONES], 1.6, 0.08);
            sparks(p, at, Vec3::Y, c, 8.0, 3.5);
        }
        Way::Bottle => {
            throw(p, Form::Splinter, at, 7.0, &[thin(hot(c, 0.8), 0.8)], 2.6, 0.03);
            splash(p, at, c, 12.0, 3.0);
            areas::spores(p, floor + Vec3::Y * 0.3, Vec3::Y * 0.5, r.max(0.8), 26.0, c);
        }
        Way::Acid | Way::Wax | Way::Ink => {
            splash(p, at, c, 18.0, 3.2);
            let puddle = thin(shade(c, 0.35), 0.8);
            p.mark(Mark { at: floor, size: r.max(0.5) + 0.2, ink: puddle, add: false, life: 2.0, ..Mark::default() });
            if l.way == Way::Ink {
                // Letters fly up out of the blot.
                throw(p, Form::Zed, at, 4.0, &[thin(shade(c, 0.7), 1.0)], 1.0, 0.07);
            }
        }
        Way::Net | Way::Thread => {
            let ink = thin(pale(c, 0.5), 0.9);
            p.mark(Mark { sign: Sign::Web, at: floor, size: r.max(0.9), ink, add: false, life: 2.4, ..Mark::default() });
            glitter(p, at, 0.4, 7.0, c);
        }
        Way::Void => {
            gather(p, at, 26.0, c, r.max(1.2) * 1.3);
            mist(p, floor, r.max(1.0), 16.0, [0.04, 0.01, 0.08, 0.7], 0.5);
            shock(p, floor, r.max(1.0) * 1.2, c);
            flash(p, at, c, 1.3);
            p.lamp(at, c, 2.2, 8.0, 0.4);
            p.shake(at, 0.08);
        }
        Way::Star | Way::Light | Way::Hex => {
            flash(p, at, c, 0.8);
            glitter(p, at, 0.45, 14.0, c);
            sparks(p, at, Vec3::Y, c, 12.0, 4.5);
            shock(p, floor, r.max(0.7), c);
            p.lamp(at, c, 1.7, 6.0, 0.3);
        }
        Way::Iron => {
            flames(p, at, Vec3::Y * 2.0, 0.3, 12.0, 0.3);
            sparks(p, at, Vec3::Y, c, 16.0, 5.0);
            p.lamp(at, c, 1.7, 6.0, 0.4);
        }
        _ => {
            sparks(p, at, Vec3::Y, c, 7.0, 3.4);
            dust(p, at - Vec3::Y * 0.2, 0.3, 2.0, DUST);
        }
    }
    touch_of(p, at, l.element, 0.7);
}
