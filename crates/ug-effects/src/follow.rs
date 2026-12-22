//! What goes on for a while and is fed each frame: breath and rays, clouds on the floor, the embers of the keepers, creatures at work.

use crate::{areas::spores, basics::*, breath, looks::*, pool::*, stage::*};
use bevy::prelude::*;
use ug_contract::{Act, Creature, CreatureId, HZ, Source, SpellKind, Status, ThingKind, TrapKind};
use ug_view::{Game, Mode, Rig, metres, place};

pub fn follow(game: Res<Game>, mode: Res<Mode>, rig: Res<Rig>, bones: Bones, mut fx: ResMut<Effects>) {
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let Effects { pool: p, looks, flows, .. } = &mut *fx;
    let (looks, dt) = (&*looks, p.dt);
    flows.retain_mut(|f| {
        f.wait -= dt;
        if f.wait > 0.0 {
            return true;
        }
        f.left -= dt;
        let Some(c) = stage.who(f.who).filter(|c| f.left > 0.0 && c.fight.blow.is_some_and(|b| b.slot == f.slot)) else { return false };
        let (Some(look), Some(blow)) = (looks.of(c.kind, f.slot), stage.blow(looks, &bones, f.who, f.slot, None, 0)) else { return false };
        if !stage.shows(blow.feet) {
            return true;
        }
        if look.kind == ug_contract::AttackKind::Beam {
            let foe = c.fight.blow.and_then(|b| b.foe).or(c.fight.foe).and_then(|foe| stage.foe(foe, looks));
            let to = foe.map_or(blow.aim + Vec3::Y, |(at, tall)| at + Vec3::Y * tall * 0.55);
            breath::beam(p, look, blow.from, to);
        } else {
            breath::flow(p, look, &blow);
        }
        true
    });

    for (id, t) in game.sim.things.iter() {
        let at = place(t.at);
        match t.kind {
            ThingKind::Cloud { from, status, radius, until, .. } if !t.gone && stage.shows(at) => {
                let left = until.saturating_sub(game.sim.tick) as f32 / HZ as f32;
                cloud(p, looks, id.0, from, status, at, metres(radius), left.min(1.0));
            }
            ThingKind::Core { .. } if stage.shows(at) => ember(p, at),
            _ => {}
        }
    }
    for (id, c) in game.sim.creatures.iter() {
        let busy = matches!(c.act, Act::Craft | Act::Study | Act::Pray | Act::Eat | Act::Train | Act::Cheer);
        if (busy || !c.body.effects.is_empty()) && !c.gone {
            let at = stage.feet(c);
            if stage.shows(at) {
                let tall = looks.tall.get(usize::from(c.kind.0)).copied().unwrap_or(1.6);
                suffers(p, c, at, tall);
                works(p, id, c, at, tall);
            }
        }
    }
    for m in &mut p.marks {
        if let Some(at) = m.on.and_then(|id| stage.who(id)).map(|c| stage.feet(c)) {
            (m.at.x, m.at.z) = (at.x, at.z);
        }
    }
}

/// `left`: 1, and less in its last second.
fn cloud(p: &mut Pool, looks: &Looks, seed: u32, from: Source, status: Status, at: Vec3, r: f32, left: f32) {
    let look = match from {
        Source::Attack(kind, slot) => looks.of(kind, slot),
        _ => None,
    };
    let wide = r * r * left;
    let floor = Mark { at, size: r, life: 0.0, seed: seed.wrapping_mul(2) + 3, ..Mark::default() };
    let cold = matches!(from, Source::Trap(TrapKind::Frost) | Source::Spell(SpellKind::Frost));
    if status == Status::Burn {
        flames(p, at + Vec3::Y * 0.1, Vec3::Y * 1.3, r * 0.75, (6.0 + 13.0 * wide) * p.dt, 0.26);
        p.rate(3.0 + 3.0 * wide, |r2| {
            let foot = at + r2.disc(r);
            Bit {
                form: Form::Streak,
                at: foot,
                go: Vec3::new(r2.both() * 0.5, r2.within(1.4, 3.2), r2.both() * 0.5),
                life: r2.within(0.5, 1.2),
                size: 0.03,
                ink: hot(GOLD, 2.6),
                end: EMBER,
                ..Bit::default()
            }
        });
        smoke(p, at + Vec3::Y * 0.8, r * 0.5, (1.0 + 1.4 * wide) * p.dt, 0.5);
        let beat = 1.0 + 0.16 * (p.now * 11.0 + seed as f32).sin();
        p.mark(Mark { size: r * 1.35, ink: thin(EMBER, 0.32 * left * beat), ..floor });
        breath::once(p, at + Vec3::Y * 0.8, FIRE, 1.5 * left * beat, r * 2.0 + 4.0);
    } else if status == Status::Poison {
        let c = look.map_or(hex(0x9DFF3C), |l| l.ink);
        spores(p, at + Vec3::Y * 0.35, Vec3::Y * 0.35, r * 1.2, (6.0 + 6.0 * wide) * p.dt, c);
        mist(p, at, r * 0.85, (2.0 + 3.0 * wide) * p.dt, thin(ug_shape::shade(c, 0.32), 0.4), 0.55);
        p.mark(Mark { size: r * 1.1, ink: thin(ug_shape::shade(c, 0.25), 0.4 * left), add: false, ..floor });
    } else if cold {
        mist(p, at, r, (2.0 + 2.0 * wide) * p.dt, [0.4, 0.6, 0.75, 0.28], 0.5);
        glitter(p, at + Vec3::Y * 0.2, r * 0.8, (3.0 + 3.0 * wide) * p.dt, hex(0xBFEFFF));
        p.mark(Mark { ink: [0.34, 0.6, 0.8, 0.45 * left], add: false, ..floor });
    } else if matches!(status, Status::Slow | Status::Root) {
        let c = look.map_or([0.8, 0.8, 0.78, 1.0], |l| pale(l.ink, 0.6));
        p.mark(Mark { sign: Sign::Web, at: at + Vec3::Y * 0.03, ink: thin(c, 0.75 * left), add: false, ..floor });
        glitter(p, at + Vec3::Y * 0.1, r * 0.7, 1.5 * p.dt, c);
    } else {
        mist(p, at, r, (2.0 + 2.0 * wide) * p.dt, look.map_or(DUST, |l| thin(ug_shape::shade(l.ink, 0.4), 0.35)), 0.5);
    }
}

/// The heart of a dungeon never rests.
fn ember(p: &mut Pool, at: Vec3) {
    let c = hex(0xFF7A24);
    p.rate(17.0, |r| {
        let out = r.flat() * r.within(0.3, 1.1);
        Bit {
            form: if r.one() < 0.4 { Form::Soft } else { Form::Streak },
            at: at + out + Vec3::Y * r.within(1.0, 2.4),
            go: Vec3::new(-out.z, r.within(0.7, 1.9), out.x) * r.within(0.6, 1.0),
            pull: -0.4,
            life: r.within(1.0, 2.6),
            size: r.within(0.02, 0.05),
            grow: 0.01,
            ink: hot(c, 2.4),
            end: EMBER,
            ..Bit::default()
        }
    });
    let beat = (p.now * 2.4).sin() * 0.5 + 0.5;
    p.mark(Mark { at, size: 3.6 + 0.5 * beat, ink: thin(EMBER, 0.1 + 0.07 * beat), life: 0.0, seed: 5, ..Mark::default() });
}

/// Small bits only: the body itself shows its state in `ug-figures`.
fn suffers(p: &mut Pool, c: &Creature, at: Vec3, tall: f32) {
    for e in &c.body.effects {
        match e.status {
            Status::Burn => p.rate(9.0, |r| Bit {
                form: Form::Streak,
                at: at + r.disc(0.35) + Vec3::Y * tall * r.within(0.3, 1.0),
                go: Vec3::new(r.both() * 0.4, r.within(1.0, 2.2), r.both() * 0.4),
                life: r.within(0.4, 0.9),
                size: 0.03,
                ink: hot(GOLD, 2.4),
                end: EMBER,
                ..Bit::default()
            }),
            Status::Haste => p.rate(9.0, |r| Bit {
                form: Form::Streak,
                at: at + r.disc(0.35) + Vec3::Y * tall * r.one(),
                go: -ahead((c.walk.look.x as f32).atan2(c.walk.look.y as f32)) * 2.6,
                life: 0.3,
                size: 0.035,
                ink: hot(hex(0x7CF0FF), 1.3),
                end: hex(0x7CF0FF),
                ..Bit::default()
            }),
            Status::Heal => p.rate(3.0, |r| crate::areas::rising(r, at, 0.4, Form::Plus, [0.4, 1.6, 0.4, 1.0])),
            Status::Rally => p.rate(3.0, |r| crate::areas::rising(r, at, 0.4, Form::Streak, hot(GOLD, 1.8))),
            _ => {}
        }
    }
}

fn works(p: &mut Pool, id: CreatureId, c: &Creature, at: Vec3, tall: f32) {
    let way = ahead((c.walk.look.x as f32).atan2(c.walk.look.y as f32));
    let hands = at + way * 0.65 + Vec3::Y * tall * 0.5;
    // A stroke of its own rhythm.
    let beats = |p: &Pool, every: f32| ((p.now / every + id.0 as f32 * 0.37).fract()) * every < p.dt;
    match c.act {
        Act::Craft => {
            if beats(p, 0.75) {
                sparks(p, hands, Vec3::Y * 0.7 - way * 0.4, GOLD, 13.0, 3.6);
                flash(p, hands, FIRE, 0.4);
                p.lamp(hands, FIRE, 0.9, 4.5, 0.15);
            }
        }
        Act::Study => {
            p.rate(1.6, |r| crate::areas::rising(r, hands - Vec3::Y * 0.1, 0.25, Form::Star, hot(hex(0x8FC4FF), 1.4)));
            if beats(p, 4.0) {
                throw(p, Form::Card, hands, 1.0, &[[0.8, 0.74, 0.58, 1.0]], 1.1, 0.1);
            }
        }
        Act::Pray => p.rate(3.0, |r| crate::areas::rising(r, at, 0.5, Form::Soft, hot(hex(0xB48CFF), 1.2))),
        Act::Train => {
            if beats(p, 0.9) {
                dust(p, hands - Vec3::Y * 0.2, 0.25, 2.0, [0.4, 0.32, 0.18, 0.4]);
                throw(p, Form::Splinter, hands, 1.5, &[[0.5, 0.38, 0.14, 1.0]], 1.6, 0.02);
            }
        }
        Act::Eat => {
            if beats(p, 0.6) {
                crumbs(p, hands + Vec3::Y * tall * 0.2, 1.5, [0.5, 0.3, 0.12, 1.0], 0.8, 0.025);
            }
        }
        Act::Cheer => {
            if beats(p, 0.7) {
                throw(p, Form::Card, at + Vec3::Y * tall, 1.5, &FEAST, 1.6, 0.05);
            }
        }
        _ => {}
    }
}
