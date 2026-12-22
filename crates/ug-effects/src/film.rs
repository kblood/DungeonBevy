//! Effects for the film before the start screen, which has no creatures and no events: it says what, where and how large.

use crate::{basics::*, pool::*, stage::Effects};
use bevy::prelude::*;
use ug_shape::Ink;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One frame of a breath of fire along `way`; send it in every frame while it lasts.
    Breath,
    /// Fire that flares up once.
    Flare,
    /// A blade on metal or stone.
    Sparks,
    Dust,
    Bones,
    Slime,
    Smoke,
    Glitter,
    /// The floor gives way under a blow.
    Shock,
    /// Cold green light out of the floor.
    Ghost,
    Straw,
    /// One frame of embers from a flame.
    Embers,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct Puff {
    pub kind: Kind,
    pub at: Vec3,
    pub way: Vec3,
    pub size: f32,
}

pub fn show(mut puffs: MessageReader<Puff>, mut fx: ResMut<Effects>) {
    let p = &mut fx.pool;
    for Puff { kind, at, way, size } in puffs.read().copied() {
        match kind {
            Kind::Breath => breath(p, at, way, size),
            Kind::Flare => {
                flames(p, at, Vec3::Y * 2.6 * size, 0.2 * size, 26.0, 0.3 * size);
                sparks(p, at, Vec3::Y, GOLD, 18.0, 4.0 * size);
            }
            Kind::Sparks => {
                impact(p, at, way, GOLD, 1.4 * size);
                sparks(p, at, way, GOLD, 22.0 * size, 5.0);
            }
            Kind::Dust => dust(p, at, size, 22.0 * size, DUST),
            Kind::Bones => {
                throw(p, Form::Bone, at, 14.0, &[BONES], 3.2 * size, 0.09);
                dust(p, at.with_y(at.y * 0.1), 0.7 * size, 12.0, DUST);
            }
            Kind::Slime => {
                let c = hex(0x3FE0B0);
                p.burst(34.0 * size, |r| Bit {
                    form: Form::Drop,
                    at: at + r.dir() * 0.2,
                    go: (way + r.dir() * 0.8 + Vec3::Y * 0.7) * r.within(1.4, 4.2),
                    pull: 9.0,
                    life: r.within(0.5, 1.1),
                    size: r.within(0.04, 0.12),
                    ink: thin(c, 0.9),
                    end: thin(c, 0.6),
                    add: false,
                    lands: true,
                    ..Bit::default()
                });
            }
            Kind::Smoke => smoke(p, at, 0.06 * size, 7.0, 0.16 * size),
            Kind::Glitter => glitter(p, at, 0.3 * size, 9.0 * size, GOLD),
            Kind::Shock => {
                shock(p, at, 2.4 * size, hex(0xFFD9A0));
                crumbs(p, at + Vec3::Y * 0.1, 26.0 * size, STONE, 4.5, 0.12);
                dust(p, at, 1.6 * size, 30.0 * size, DUST);
            }
            Kind::Ghost => {
                let c: Ink = hex(0x5CFF9A);
                p.burst(3.0, |r| Bit {
                    at: at + r.disc(1.1 * size) + Vec3::Y * 0.1,
                    go: Vec3::Y * r.within(0.4, 1.1),
                    life: r.within(0.8, 1.6),
                    size: 0.05,
                    grow: 0.3,
                    ink: thin(c, 0.16),
                    end: thin(c, 0.0),
                    ..Bit::default()
                });
            }
            Kind::Straw => throw(p, Form::Splinter, at, 26.0 * size, &[hex(0xE8C060), hex(0xB98A34)], 2.6, 0.07),
            Kind::Embers => p.rate(14.0 * size, |r| Bit {
                form: Form::Streak,
                at: at + r.dir() * 0.08,
                go: Vec3::Y * r.within(0.6, 1.6) + r.flat() * 0.4,
                drag: 0.6,
                life: r.within(0.4, 1.0),
                size: 0.012,
                ink: hot(GOLD, 2.4),
                end: EMBER,
                ..Bit::default()
            }),
        }
    }
}

fn breath(p: &mut Pool, at: Vec3, way: Vec3, size: f32) {
    p.rate(95.0, |r| Bit {
        form: Form::Flame,
        at,
        go: (way + r.dir() * 0.2) * size * r.within(1.9, 2.8),
        drag: 1.6,
        pull: -1.8,
        life: r.within(0.28, 0.52),
        size: 0.07,
        grow: r.within(0.25, 0.5),
        ink: pale(FIRE, 0.25),
        end: [0.85, 0.06, 0.01, 0.1],
        spin: r.both() * 5.0,
        ..Bit::default()
    });
    p.rate(24.0, |r| Bit {
        form: Form::Streak,
        at,
        go: (way + r.dir() * 0.3) * size * r.within(1.6, 3.0),
        pull: 2.0,
        drag: 1.0,
        life: r.within(0.5, 1.0),
        size: 0.03,
        ink: hot(GOLD, 2.6),
        end: EMBER,
        ..Bit::default()
    });
}
