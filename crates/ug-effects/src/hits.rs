//! Blows by hand, leaps, and what they do to the floor.

use crate::{basics::*, looks::*, pool::*};
use bevy::math::Vec3;
use std::f32::consts::{PI, TAU};
use ug_contract::Element;
use ug_shape::{Ink, shade};

/// Where a blow is struck, in metres.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub feet: Vec3,
    /// Round y, 0 looks along +z.
    pub turn: f32,
    pub tall: f32,
    /// The bone, or what stands in for it.
    pub from: Vec3,
    /// On the floor.
    pub aim: Vec3,
    /// Which of the hits.
    pub nr: usize,
}
impl Blow {
    fn chest(&self) -> Vec3 {
        self.feet + Vec3::Y * (self.tall * 0.55).clamp(0.4, 1.5)
    }
    /// Where the weapon meets the foe.
    fn touch(&self, l: &Look) -> Vec3 {
        let way = Vec3::new(self.aim.x - self.feet.x, 0.0, self.aim.z - self.feet.z);
        let far = way.length().min(l.reach + 0.5).max(0.5);
        self.chest() + way.normalize_or(ahead(self.turn)) * far * 0.85
    }
    /// The middle of what hits an area.
    pub fn middle(&self, l: &Look) -> Vec3 {
        if l.reach <= 0.05 {
            return self.feet;
        }
        let way = self.aim - self.feet;
        if way.length() <= l.reach + l.radius + 1.0 { self.aim } else { self.feet + way.normalize_or(ahead(self.turn)) * l.reach }
    }
}

/// A tenth of a second before the hit, so that both meet.
pub fn swing(p: &mut Pool, l: &Look, b: &Blow) {
    let base = Mark { at: b.chest(), turn: b.turn, ink: thin(hot(l.ink, 1.6), 0.9), life: 0.2, ..Mark::default() };
    let other = if b.nr.is_multiple_of(2) { 1.0 } else { -1.0 };
    // The blade goes through whom it meets, not past him.
    let far = Vec3::new(b.aim.x - b.feet.x, 0.0, b.aim.z - b.feet.z).length();
    let size = (far + 0.3).clamp(0.9, l.reach.max(0.4) + 0.55);
    match l.way {
        Way::Smash => p.mark(Mark { sign: Sign::Arc { from: 2.3, sweep: -2.5, tilt: PI / 2.0 }, size, life: 0.22, ..base }),
        Way::Stab => p.mark(Mark { sign: Sign::Thrust, size, ..base }),
        Way::Punch | Way::Touch => p.mark(Mark { sign: Sign::Thrust, size: size * 0.9, life: 0.16, ..base }),
        Way::Bite => {
            let at = b.touch(l);
            p.mark(Mark {
                sign: Sign::Jaws,
                at,
                size: 0.3 + b.tall * 0.14,
                ink: thin(pale(l.ink, 0.75), 0.95),
                add: false,
                life: 0.24,
                ..base
            });
        }
        Way::Whip => {
            let at = b.feet + Vec3::Y * b.tall * 0.4;
            p.mark(Mark { sign: Sign::Arc { from: 1.9 * other, sweep: -3.8 * other, tilt: 0.1 }, at, size, life: 0.26, ..base });
        }
        Way::Engulf => gather(p, b.touch(l), 8.0, l.ink, 0.9),
        _ => {
            let wide = if l.radius > 1.2 { 3.4 } else { 2.5 };
            let tilt = 0.45 * other;
            p.mark(Mark { sign: Sign::Arc { from: wide * 0.5 * other, sweep: -wide * other, tilt }, size, ..base });
        }
    }
}

pub fn melee(p: &mut Pool, l: &Look, b: &Blow) {
    let at = b.touch(l);
    let way = (at - b.chest()).normalize_or(ahead(b.turn));
    let floor = Vec3::new(at.x, 0.0, at.z);
    match l.way {
        Way::Smash => {
            impact(p, at.lerp(floor, 0.4), way * 0.4 + Vec3::NEG_Y * 0.5, l.ink, 1.4);
            dust(p, floor, 0.7, 4.0, DUST);
            crumbs(p, floor, 4.0, STONE, 2.4, 0.055);
            p.mark(Mark { sign: Sign::Ring(0.25), at: floor, size: 0.6 + l.radius * 0.5, ink: thin(hot(l.ink, 1.3), 0.6), life: 0.26, ..Mark::default() });
            p.shake(floor, 0.03);
        }
        Way::Punch => {
            impact(p, at, way, l.ink, 1.2);
            p.mark(Mark { sign: Sign::Waves(0.6), at, turn: b.turn, size: 0.9, ink: thin(l.ink, 0.5), life: 0.2, ..Mark::default() });
        }
        Way::Engulf => {
            splash(p, at, l.ink, 16.0, 2.8);
            flash(p, at, l.ink, 0.45);
            p.mark(Mark { sign: Sign::Bubble, at, size: 0.8, ink: thin(l.ink, 0.6), life: 0.5, add: false, ..Mark::default() });
        }
        Way::Bite => impact(p, at, way, pale(l.ink, 0.5), 0.9),
        Way::Touch => {
            mist(p, at - Vec3::Y * 0.5, 0.3, 5.0, thin(l.ink, 0.35), 0.25);
            glitter(p, at, 0.3, 6.0, l.ink);
        }
        _ => {
            // The streaks go the way of the blade.
            let across = ahead(b.turn + PI / 2.0) * if b.nr.is_multiple_of(2) { -1.0 } else { 1.0 };
            let way = if matches!(l.way, Way::Stab) { way } else { way * 0.5 + across };
            impact(p, at, way.normalize_or(Vec3::Y), l.ink, 1.0);
        }
    }
    touch_of(p, at, l.element, 0.6);
}

/// The kind of harm, seen on whoever it meets.
pub fn touch_of(p: &mut Pool, at: Vec3, e: Element, how: f32) {
    let c = of_element(e);
    match e {
        Element::Fire => flames(p, at, Vec3::Y * 1.6, 0.25, 7.0 * how, 0.24),
        Element::Cold => {
            throw(p, Form::Splinter, at, 3.0 * how, &[thin(pale(c, 0.4), 0.9)], 1.8, 0.035);
            glitter(p, at, 0.35, 5.0 * how, c);
        }
        Element::Poison => splash(p, at, c, 6.0 * how, 1.8),
        Element::Magic | Element::Holy => glitter(p, at, 0.35, 8.0 * how, c),
        Element::Shadow => mist(p, at - Vec3::Y * 0.4, 0.3, 5.0 * how, [0.05, 0.01, 0.09, 0.6], 0.3),
        Element::Physical | Element::None => {}
    }
}
/// Drops of something wet, never red.
pub fn splash(p: &mut Pool, at: Vec3, c: Ink, n: f32, speed: f32) {
    p.burst(n, |r| Bit {
        form: if r.one() < 0.5 { Form::Streak } else { Form::Soft },
        at,
        go: (r.dir() + Vec3::Y * 0.8) * speed * r.within(0.4, 1.0),
        pull: 9.0,
        life: r.within(0.3, 0.6),
        size: r.within(0.03, 0.075),
        grow: 0.025,
        ink: thin(shade(c, 0.9), 0.95),
        end: thin(shade(c, 0.5), 0.8),
        add: false,
        lands: true,
        ..Bit::default()
    });
}

/// Feet leave the floor.
pub fn jump(p: &mut Pool, l: &Look, b: &Blow) {
    dust(p, b.feet, 0.9, 8.0, DUST);
    crumbs(p, b.feet, 3.0, EARTH, 2.0, 0.05);
    let way = b.aim - b.feet;
    let c = l.ink;
    p.burst(12.0, |r| {
        let u = r.one();
        Bit {
            form: Form::Streak,
            at: b.feet + way * u * 0.7 + Vec3::Y * (0.6 + 1.6 * (u * PI).sin()) + r.dir() * 0.35,
            go: way.normalize_or(Vec3::Y) * 5.0,
            drag: 3.0,
            age: -u * 0.22,
            life: 0.3,
            size: 0.03,
            ink: thin(hot(c, 1.5), 0.8),
            end: c,
            ..Bit::default()
        }
    });
}
pub fn land(p: &mut Pool, l: &Look, b: &Blow) {
    let at = b.aim;
    let up = at + Vec3::Y * 0.5;
    match l.way {
        Way::Thunder => {
            for i in 0..3 {
                let sky = at + Vec3::new((i as f32 * 2.1).sin() * 1.2, 7.0, (i as f32 * 2.1).cos() * 1.2);
                p.mark(Mark {
                    sign: Sign::Bolt { to: at },
                    at: sky,
                    size: 0.07,
                    ink: hot(l.ink, 2.2),
                    age: -0.05 * i as f32,
                    ..Mark::default()
                });
            }
            sparks(p, up, Vec3::Y, l.ink, 18.0, 6.0);
            p.lamp(up, l.ink, 3.0, 9.0, 0.35);
        }
        Way::Pounce => {
            for i in 0..14 {
                let way = ahead(i as f32 / 14.0 * TAU);
                flames(p, at + way * 0.5 + Vec3::Y * 0.15, way * (l.radius * 2.6) + Vec3::Y, 0.1, 2.0, 0.3);
            }
            p.lamp(up, l.ink, 2.2, 7.0, 0.4);
        }
        Way::Kick => {
            impact(p, up + Vec3::Y * 0.4, ahead(b.turn), l.ink, 1.7);
        }
        _ => {}
    }
    if l.way != Way::Kick {
        p.mark(Mark { sign: Sign::Cracks, at, size: l.radius.max(0.7), ink: thin(hot(l.ink, 1.5), 0.9), life: 0.8, ..Mark::default() });
        crumbs(p, at, 7.0, STONE, 3.0, 0.07);
    }
    dust(p, at, l.radius.max(0.8), 8.0, DUST);
    shock(p, at, l.radius.max(0.8) * 1.1, l.ink);
    p.shake(at, 0.09);
}

/// What a creature does to itself.
pub fn own(p: &mut Pool, l: &Look, b: &Blow, id: Option<ug_contract::CreatureId>) {
    let middle = b.feet + Vec3::Y * b.tall * 0.5;
    match l.way {
        Way::Bones => {
            throw(p, Form::Bone, middle, 9.0, &[BONES], 1.6, 0.12);
            dust(p, b.feet, 0.7, 6.0, DUST);
            // The soul light pulls them together again.
            p.burst(22.0, |r| {
                let from = r.flat() * r.within(0.6, 1.1);
                Bit {
                    at: b.feet + from + Vec3::Y * 0.1,
                    go: -from + Vec3::Y * r.within(0.6, 1.4),
                    age: -1.0 - 0.3 * r.one(),
                    life: 0.8,
                    size: 0.1,
                    grow: 0.05,
                    ink: hot(l.ink, 1.8),
                    end: l.ink,
                    ..Bit::default()
                }
            });
            p.mark(Mark {
                sign: Sign::Column(2.6),
                at: b.feet,
                size: 0.55,
                ink: thin(l.ink, 0.6),
                age: -1.0,
                life: 0.7,
                ..Mark::default()
            });
        }
        Way::Burrow => {
            crumbs(p, b.feet, 16.0, EARTH, 2.6, 0.08);
            dust(p, b.feet, 0.8, 10.0, DUST);
        }
        Way::Shields => {
            p.mark(Mark {
                sign: Sign::Grow(Crop::Shields),
                at: b.feet,
                turn: b.turn,
                size: 1.15,
                ink: hot(l.ink, 1.3),
                life: 1.1,
                add: false,
                ..Mark::default()
            });
            shock(p, b.feet, 1.8, l.ink);
            glitter(p, middle + ahead(b.turn), 0.8, 12.0, l.ink);
        }
        Way::Blink => {
            glitter(p, middle, 0.7, 26.0, l.ink);
            flash(p, middle, l.ink, 1.3);
            shock(p, b.feet, 1.2, hex(0x9A7CFF));
            column(p, b.feet, 0.5, 3.0, l.ink, 0.5);
            p.lamp(middle, l.ink, 1.6, 6.0, 0.3);
        }
        _ => {
            let mouth = b.feet + Vec3::Y * b.tall * 0.8;
            p.mark(Mark {
                sign: Sign::Waves(0.8),
                at: mouth,
                turn: b.turn,
                size: 1.8,
                ink: thin(l.ink, 0.8),
                life: 0.6,
                ..Mark::default()
            });
            p.mark(Mark {
                sign: Sign::Bubble,
                at: middle,
                size: b.tall * 0.62,
                ink: thin(l.ink, 0.4),
                on: id,
                life: 0.45,
                ..Mark::default()
            });
            throw(p, Form::Note, mouth, 3.0, &[hot(l.ink, 1.2)], 0.9, 0.08);
        }
    }
}
