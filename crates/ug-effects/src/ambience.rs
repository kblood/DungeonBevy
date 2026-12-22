//! The air of the dungeon: dust in the light of lamps, drops from the dark above, steam, spores, glints. Always there, never loud.

use crate::{Lent, basics::*, pool::*, stage::*};
use bevy::prelude::*;
use ug_contract::{Ground, RoomKind};
use ug_view::{Game, Glow, Mode, Rig, TILE, middle};

pub fn breathe(
    game: Res<Game>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    glows: Query<(&Glow, &GlobalTransform), Without<Lent>>,
    mut fx: ResMut<Effects>,
) {
    let p = &mut fx.pool;
    // Fights come first.
    if *mode == Mode::Title || p.bits.len() * 10 > p.most * 6 {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let near = rig.far + 8.0;
    for (glow, at) in &glows {
        let at = at.translation();
        if glow.power < 0.05 || (at.x - rig.focus.x).abs() + (at.z - rig.focus.z).abs() > near * 1.4 || !stage.shows(at) {
            continue;
        }
        let c = glow.colour.to_linear().to_f32_array();
        let most = c[0].max(c[1]).max(c[2]).max(0.05);
        let c = [c[0] / most, c[1] / most, c[2] / most, 0.5];
        let far = (glow.reach * 0.4).clamp(0.8, 2.6);
        p.rate(2.4, |r| {
            let place = at + r.dir() * far * r.within(0.3, 1.0);
            Bit {
                at: Vec3::new(place.x, place.y.max(0.25), place.z),
                go: r.dir() * 0.12 + Vec3::Y * 0.04,
                life: r.within(2.5, 5.0),
                size: r.within(0.012, 0.028),
                grow: 0.014,
                ink: hot(c, 0.9),
                end: hot(c, 0.4),
                ..Bit::default()
            }
        });
        if c[0] > c[2] * 1.9 && glow.flicker > 0.05 {
            p.rate(1.3, |r| Bit {
                form: Form::Streak,
                at: at + r.dir() * 0.1,
                go: Vec3::new(r.both() * 0.3, r.within(0.7, 1.5), r.both() * 0.3),
                life: r.within(0.6, 1.3),
                size: 0.018,
                ink: hot(GOLD, 2.4),
                end: EMBER,
                ..Bit::default()
            });
        }
    }

    // A few tiles by chance each frame; so many a second, however fast the frames come.
    let tries = (110.0 * p.dt * p.rich + p.rand.one()) as usize;
    for _ in 0..tries {
        let at = rig.focus + p.rand.disc(near);
        let Some(t) = game.inside(at).filter(|t| game.sees(*t)) else { continue };
        let cell = &game.map()[t];
        let at = middle(t) + Vec3::new(p.rand.both(), 0.0, p.rand.both()) * TILE * 0.45;
        let chance = p.rand.one();
        match cell.ground {
            Ground::Lava => lava(p, at, chance),
            Ground::Water => water(p, at, chance, 0.0),
            Ground::Path | Ground::Land => {
                let kind = cell.room.and_then(|r| game.sim.rooms.get(r)).map(|r| r.kind);
                match kind {
                    Some(kind) => room(p, kind, at, chance),
                    None if chance < 0.045 => drip(p, at),
                    None if chance < 0.09 => dust(p, at, 0.4, 1.0, thin(DUST, 0.16)),
                    None => {}
                }
            }
            Ground::Gold | Ground::Gems if chance < 0.16 => {
                // Ore winks, on the top of its block.
                let ink = if cell.ground == Ground::Gold { GOLD } else { hex(0x8FF0FF) };
                p.put(Bit {
                    form: Form::Star,
                    at: at + Vec3::Y * (ug_view::WALL + 0.05),
                    life: 0.6,
                    size: 0.05,
                    grow: 0.22,
                    ink: hot(ink, 2.0),
                    end: ink,
                    spin: 1.5,
                    ..Bit::default()
                });
            }
            _ => {}
        }
    }
}

fn lava(p: &mut Pool, at: Vec3, chance: f32) {
    if chance < 0.5 {
        p.burst(1.5, |r| Bit {
            form: Form::Streak,
            at,
            go: Vec3::new(r.both() * 0.6, r.within(1.2, 3.0), r.both() * 0.6),
            pull: 1.4,
            life: r.within(0.7, 1.8),
            size: 0.035,
            ink: hot(GOLD, 2.6),
            end: EMBER,
            ..Bit::default()
        });
    } else if chance < 0.6 {
        flames(p, at, Vec3::Y * 0.8, 0.3, 3.0, 0.2);
        sparks(p, at, Vec3::Y, FIRE, 3.0, 2.2);
    } else if chance < 0.68 {
        smoke(p, at + Vec3::Y * 0.2, 0.3, 1.0, 0.45);
    }
}
fn water(p: &mut Pool, at: Vec3, chance: f32, high: f32) {
    let at = at + Vec3::Y * high;
    if chance < 0.22 {
        p.put(Bit {
            form: Form::Star,
            at,
            life: 0.7,
            size: 0.03,
            grow: 0.16,
            ink: [0.6, 1.0, 1.3, 0.7],
            end: [0.4, 0.8, 1.2, 0.4],
            ..Bit::default()
        });
    } else if chance < 0.26 {
        ripple(p, at, 0.0);
    } else if chance < 0.29 {
        mist(p, at, 0.6, 1.0, [0.4, 0.5, 0.6, 0.09], 0.8);
    }
}
fn ripple(p: &mut Pool, at: Vec3, wait: f32) {
    let ink = [0.45, 0.75, 1.0, 0.45];
    for i in 0..2 {
        p.put(Bit {
            form: Form::Ripple,
            at: at + Vec3::Y * 0.05,
            age: -wait - 0.16 * i as f32,
            life: 0.8,
            size: 0.03,
            grow: 0.42,
            ink,
            end: ink,
            ..Bit::default()
        });
    }
}
/// Falls from the dark, and its ring runs out over the floor.
fn drip(p: &mut Pool, at: Vec3) {
    let ink = [0.5, 0.75, 1.0, 0.7];
    let (high, pull) = (4.6f32, 9.0f32);
    let falls = (2.0 * high / pull).sqrt();
    p.put(Bit {
        form: Form::Streak,
        at: at + Vec3::Y * high,
        go: Vec3::Y * -0.05,
        pull,
        life: falls,
        size: 0.022,
        grow: 0.022,
        ink,
        end: thin(ink, 2.0),
        ..Bit::default()
    });
    ripple(p, at, falls);
    p.burst(3.0, |r| Bit {
        form: Form::Streak,
        at: at + Vec3::Y * 0.05,
        go: r.flat() * 0.6 + Vec3::Y * 1.2,
        pull: 8.0,
        age: -falls,
        life: 0.25,
        size: 0.015,
        ink,
        end: ink,
        ..Bit::default()
    });
}

/// Each room has its own air.
fn room(p: &mut Pool, kind: RoomKind, at: Vec3, chance: f32) {
    let rises = |p: &mut Pool, form: Form, c: ug_shape::Ink, high: f32, size: f32| {
        p.burst(1.0, |r| Bit {
            form,
            at: at + Vec3::Y * high,
            go: Vec3::new(r.both() * 0.15, r.within(0.2, 0.7), r.both() * 0.15),
            life: r.within(1.4, 3.0),
            size,
            grow: size * 0.5,
            ink: c,
            end: c,
            ..Bit::default()
        });
    };
    match kind {
        RoomKind::Vault if chance < 0.4 => {
            p.put(Bit {
                form: Form::Star,
                at: at + Vec3::Y * 0.45,
                life: 0.5,
                size: 0.04,
                grow: 0.2,
                ink: hot(GOLD, 2.2),
                end: GOLD,
                spin: 2.0,
                ..Bit::default()
            });
        }
        RoomKind::Larder if chance < 0.3 => rises(p, Form::Soft, hot(hex(0xC8F07A), 0.9), 0.4, 0.03),
        RoomKind::Forge if chance < 0.4 => rises(p, Form::Streak, hot(GOLD, 2.2), 0.8, 0.025),
        RoomKind::Study if chance < 0.3 => rises(p, Form::Star, hot(hex(0x8FB8FF), 1.2), 1.0, 0.07),
        RoomKind::Shrine if chance < 0.5 => rises(p, Form::Soft, hot(hex(0xA57CFF), 1.4), 0.2, 0.05),
        RoomKind::Gate if chance < 0.7 => rises(p, Form::Streak, hot(hex(0x7FB4FF), 1.4), 0.1, 0.04),
        RoomKind::Pool => water(p, at, chance, 0.05),
        RoomKind::Den | RoomKind::DrillYard | RoomKind::GuardPost if chance < 0.06 => dust(p, at, 0.4, 1.0, thin(DUST, 0.18)),
        RoomKind::WebNest if chance < 0.1 => glitter(p, at + Vec3::Y * 0.8, 0.4, 1.0, [0.7, 0.7, 0.75, 1.0]),
        _ if chance < 0.1 && at_rest(kind) => mist(p, at, 0.6, 1.0, [0.12, 0.3, 0.2, 0.16], 0.8),
        _ => {}
    }
}
/// Where the dead lie there is always a little mist.
fn at_rest(kind: RoomKind) -> bool {
    matches!(kind, RoomKind::Crypt | RoomKind::Cells)
}
