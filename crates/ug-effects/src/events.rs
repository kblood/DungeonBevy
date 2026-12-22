//! From what happened to what is seen: the events of the frame, and what was put off until its moment.

use crate::{areas, basics::*, breath, flying, happenings as h, hits, looks::*, pool::*, spells, stage::*};
use bevy::prelude::*;
use ug_contract::{AttackKind, CreatureId, DoorKind, Event, Foe, Ground, Pos, Slot, Source, SpellKind, ThingKind, TrapKind};
use ug_view::{Game, Mode, Options, Rig, TILE, middle, place};

pub fn hear(game: Res<Game>, mode: Res<Mode>, rig: Res<Rig>, options: Res<Options>, bones: Bones, mut fx: ResMut<Effects>) {
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let fx = &mut *fx;
    cues(fx, &stage, &bones);
    for e in &game.events {
        event(fx, &stage, &bones, e, options.calm);
    }
}

/// Things that were put off.
fn cues(fx: &mut Effects, stage: &Stage, bones: &Bones) {
    let dt = fx.pool.dt;
    let mut i = 0;
    while let Some((wait, _)) = fx.later.get_mut(i) {
        *wait -= dt;
        if *wait > 0.0 {
            i += 1;
            continue;
        }
        let (_, cue) = fx.later.swap_remove(i);
        // A blow that was broken off is not shown.
        let still = |id: CreatureId, slot: Slot| stage.who(id).is_some_and(|c| c.fight.blow.is_some_and(|b| b.slot == slot));
        let (id, slot, nr) = match cue {
            Cue::Swing(id, slot, nr) => (id, slot, nr),
            Cue::Gather(id, slot) | Cue::Jump(id, slot) | Cue::Warn(id, slot) => (id, slot, 0),
            Cue::Rise(at) => {
                h::rises(&mut fx.pool, at);
                continue;
            }
            Cue::Paid(id) => {
                if let Some(at) = stage.who(id).map(|c| stage.feet(c)).filter(|at| stage.shows(*at)) {
                    h::coins(&mut fx.pool, at + Vec3::Y * 1.2, 3.0);
                }
                continue;
            }
        };
        let look = stage.who(id).and_then(|c| fx.looks.of(c.kind, slot));
        let blow = stage.blow(&fx.looks, bones, id, slot, None, nr);
        let (Some(look), Some(blow)) = (look, blow) else { continue };
        if !still(id, slot) || !stage.shows(blow.feet) {
            continue;
        }
        match cue {
            Cue::Swing(..) => hits::swing(&mut fx.pool, look, &blow),
            Cue::Jump(..) => hits::jump(&mut fx.pool, look, &blow),
            Cue::Warn(..) if look.kind == AttackKind::Melee => glint(&mut fx.pool, blow.from, look.ink),
            Cue::Warn(..) => areas::before(&mut fx.pool, look, &blow, WARNS),
            _ => gather(&mut fx.pool, blow.from, 12.0, look.ink, 0.8),
        }
    }
}

fn event(fx: &mut Effects, stage: &Stage, bones: &Bones, e: &Event, calm: bool) {
    let game = stage.game;
    let me = game.me;
    let feet = |id: CreatureId| stage.who(id).map(|c| stage.feet(c)).filter(|at| stage.shows(*at));
    let tall = |id: CreatureId| stage.who(id).and_then(|c| fx.looks.tall.get(usize::from(c.kind.0)).copied()).unwrap_or(1.6);
    match *e {
        Event::Swing { who, slot } => {
            if feet(who).is_some() {
                begin(fx, stage, who, slot);
            }
        }
        Event::Strike { from, who, at, aim } => strike(fx, stage, bones, from, who, at, aim),
        Event::Shot(id) => crate::shots::leaves(fx, stage, bones, id),
        Event::Hit { whom, harm, element, at } => {
            let at = place(at);
            if harm <= 0 || !stage.shows(at) {
                return;
            }
            let mut full = 200;
            let mut mine = false;
            match whom {
                Foe::Creature(id) => {
                    if let Some(c) = stage.who(id) {
                        (full, mine) = (c.body.full.max(1), c.keeper == me);
                    }
                    let up = at + Vec3::Y * tall(id) * 0.55;
                    hits::touch_of(&mut fx.pool, up, element, 0.35);
                }
                Foe::Thing(id) => {
                    let kind = game.sim.things.get(id).map(|t| t.kind);
                    let (form, ink) = match kind {
                        Some(ThingKind::Door { kind: DoorKind::Wood, .. }) => (Form::Splinter, WOOD),
                        Some(ThingKind::Core { .. }) => (Form::Chunk, hot(EMBER, 0.8)),
                        _ => (Form::Splinter, IRON),
                    };
                    throw(&mut fx.pool, form, at + Vec3::Y, 2.0, &[ink], 2.0, 0.05);
                    sparks(&mut fx.pool, at + Vec3::Y, Vec3::Y, GOLD, 3.0, 3.0);
                }
            }
            // Only what matters gets a number.
            if harm * 12 >= full || fx.pool.rand.one() < 0.2 {
                let ink = if mine { hex(0xFF6A4A) } else { hex(0xFFF2D8) };
                let high = if let Foe::Creature(id) = whom { tall(id) * 0.75 } else { 1.6 };
                figure(&mut fx.pool, at + Vec3::Y * high, harm, false, ink);
            }
        }
        Event::Healed { whom, by } => {
            if let Some(at) = feet(whom).filter(|_| by > 0) {
                let up = at + Vec3::Y * 0.3;
                fx.pool.burst(5.0, |k| areas::rising(k, up, 0.5, Form::Plus, [0.45, 1.7, 0.4, 1.0]));
                if by >= 10 {
                    figure(&mut fx.pool, at + Vec3::Y * 1.9, by, true, hex(0x86F06A));
                }
            }
        }
        Event::Missed(id) => {
            if let Some(at) = feet(id) {
                dust(&mut fx.pool, at + Vec3::Y * 0.6, 0.4, 1.0, [0.5, 0.5, 0.5, 0.25]);
            }
        }
        Event::Afflicted(id, status) => {
            if let Some(at) = feet(id) {
                h::afflicted(&mut fx.pool, at, tall(id), status);
            }
        }
        Event::Downed(id, at) => {
            let at = place(at);
            if stage.shows(at) {
                h::downed(&mut fx.pool, at, tall(id));
            }
        }
        Event::Died { keeper, at, .. } => {
            let at = place(at);
            if stage.shows(at) {
                h::died(&mut fx.pool, at, of_keeper(keeper));
            }
        }
        Event::Withered { at, rises, .. } => {
            let at = place(at);
            if stage.shows(at) {
                h::withers(&mut fx.pool, at);
                if rises {
                    fx.later.push((0.5, Cue::Rise(at)));
                }
            }
        }
        Event::Turned(id, k) => {
            if let Some(at) = feet(id) {
                h::turned(&mut fx.pool, at, tall(id), of_keeper(k));
            }
        }
        Event::Jailed(id, _) => {
            if let Some(at) = feet(id) {
                h::jailed(&mut fx.pool, at);
            }
        }
        Event::BrokeOut(id, _) => {
            if let Some(at) = feet(id) {
                h::broke_out(&mut fx.pool, at);
            }
        }
        Event::LevelUp(id) => {
            if let Some(at) = feet(id) {
                h::level_up(&mut fx.pool, at, tall(id), id);
            }
        }
        Event::Came(id, k) => {
            if let Some(at) = feet(id) {
                h::came(&mut fx.pool, at, of_keeper(k));
            }
        }
        Event::Left(id, k) => {
            if let Some(at) = feet(id).filter(|_| k != ug_contract::HEROES) {
                h::left(&mut fx.pool, at);
            }
        }
        Event::Picked(_, id) => {
            if let Some(at) = feet(id) {
                h::picked(&mut fx.pool, at);
            }
        }
        Event::Dropped(_, _, at) => {
            let at = place(at);
            if stage.shows(at) {
                dust(&mut fx.pool, at, 0.9, 9.0, DUST);
                shock(&mut fx.pool, at, 0.9, thin(DUST, 0.5));
            }
        }
        Event::Scolded(id) => {
            if let Some(at) = feet(id) {
                h::scolded(&mut fx.pool, at + Vec3::Y * tall(id));
            }
        }
        Event::Stroke { at, act, who } => {
            let Some(from) = feet(who) else { return };
            let gold = matches!(game.map()[at].ground, Ground::Gold | Ground::Gems);
            h::stroke(&mut fx.pool, from, middle(at), act, gold, of_keeper(stage.who(who).map_or(me, |c| c.keeper)));
        }
        Event::Dug(t, _) => {
            if stage.shows(middle(t)) {
                h::dug(&mut fx.pool, middle(t));
            }
        }
        Event::Claimed(t, k) => {
            if stage.shows(middle(t)) {
                h::claimed(&mut fx.pool, middle(t), of_keeper(k));
            }
        }
        Event::Built(room, _) => {
            let Some(room) = game.sim.rooms.get(room) else { return };
            for (i, t) in room.tiles.iter().enumerate().take(40).filter(|(_, t)| stage.shows(middle(**t))) {
                h::built(&mut fx.pool, middle(*t), i);
            }
        }
        Event::Sold(t, _) => {
            if stage.shows(middle(t)) {
                dust(&mut fx.pool, middle(t), 1.0, 8.0, DUST);
                h::coins(&mut fx.pool, middle(t) + Vec3::Y * 0.4, 5.0);
            }
        }
        Event::TrapSprung(_, kind, at) => {
            let at = place(at);
            if stage.shows(at) && matches!(kind, TrapKind::Dart | TrapKind::Boulder) {
                dust(&mut fx.pool, at, 0.7, 5.0, DUST);
                sparks(&mut fx.pool, at + Vec3::Y * 0.5, Vec3::Y, GOLD, 8.0, 3.0);
                fx.pool.shake(at, if kind == TrapKind::Boulder { 0.12 } else { 0.0 });
            }
        }
        Event::DoorBroken(t) => {
            if stage.shows(middle(t)) {
                h::door_broken(&mut fx.pool, middle(t));
            }
        }
        Event::CoreHit(k) => {
            if let Some(at) = game.sim.core(k).map(middle).filter(|at| fx.core_rests <= 0.0 && stage.shows(*at)) {
                fx.core_rests = 0.45;
                h::core_hit(&mut fx.pool, at, if k == me { 0.18 } else { 0.05 });
            }
        }
        Event::CoreLost(k) => {
            // The thing may be gone already; then its room still says where it stood.
            let room =
                || game.sim.rooms_of(k, ug_contract::RoomKind::Core).next().and_then(|(_, r)| r.tiles.get(r.tiles.len() / 2).copied());
            if let Some(at) = game.sim.core(k).or_else(room).map(middle) {
                h::core_lost(&mut fx.pool, at);
            }
        }
        Event::Payday(k, paid, _) => {
            if k == me && paid > 0 {
                let mine = game.sim.creatures.iter().filter(|(_, c)| c.keeper == k && c.about()).take(40);
                fx.later.extend(mine.enumerate().map(|(i, (id, _))| (0.07 * i as f32, Cue::Paid(id))));
            }
        }
        Event::GoldBanked(k, gold, t) => {
            let at = middle(t);
            if stage.shows(at) {
                h::coins(&mut fx.pool, at + Vec3::Y * 0.5, (gold / 25 + 4).min(14).into());
                if k == me {
                    figure(&mut fx.pool, at + Vec3::Y * 1.4, gold.into(), true, hex(0xFFD24A));
                }
            }
        }
        Event::Learned(k, _) => {
            for (_, room) in game.sim.rooms_of(k, ug_contract::RoomKind::Study).take(3) {
                for t in room.fittings.iter().chain(room.tiles.get(room.tiles.len() / 2)).take(4).filter(|t| stage.shows(middle(**t))) {
                    h::learned(&mut fx.pool, middle(*t));
                }
            }
        }
        Event::Escaped(id, tiles) => {
            let at = stage.who(id).map(|c| stage.feet(c)).or(game.sim.town.entrance.map(middle)).unwrap_or(stage.focus);
            // Two at once would lie on top of each other.
            if fx.papers.iter().all(|p| p.age > 1.0) && fx.papers.len() < 2 {
                fx.papers.push(map_of(game, at, tiles.into(), calm));
            }
            column(&mut fx.pool, at, 0.9, 9.0, GOLD, 1.8);
            glitter(&mut fx.pool, at + Vec3::Y, 0.8, 30.0, GOLD);
            fx.pool.lamp(at + Vec3::Y * 2.0, GOLD, 3.0, 11.0, 1.6);
        }
        Event::WaveComes { at, size, .. } => h::wave(&mut fx.pool, middle(at), size),
        _ => {}
    }
}

/// So many seconds before it hits, a circle shows where.
pub const WARNS: f32 = 0.45;

/// Winds up everything that a blow will show.
fn begin(fx: &mut Effects, stage: &Stage, who: CreatureId, slot: Slot) {
    let Some(look) = stage.who(who).and_then(|c| fx.looks.of(c.kind, slot)) else { return };
    let (first, last) = (look.first(), look.last());
    match look.kind {
        AttackKind::Melee => fx.later.push(((first - 0.3).max(0.0), Cue::Warn(who, slot))),
        AttackKind::Area | AttackKind::Leap => fx.later.push(((first - WARNS).max(0.0), Cue::Warn(who, slot))),
        _ => {}
    }
    match look.kind {
        AttackKind::Melee => {
            fx.later.extend(look.times.iter().enumerate().map(|(nr, t)| ((t - 0.1).max(0.0), Cue::Swing(who, slot, nr))));
        }
        AttackKind::Leap => fx.later.push((first * 0.45, Cue::Jump(who, slot))),
        AttackKind::Cone => fx.flows.push(Flow { who, slot, wait: (first - 0.12).max(0.0), left: last - first + 0.3 }),
        AttackKind::Beam => {
            fx.later.push(((first - 0.4).max(0.0), Cue::Gather(who, slot)));
            fx.flows.push(Flow { who, slot, wait: (first - 0.1).max(0.0), left: last - first + 0.45 });
        }
        AttackKind::Area if look.way == Way::Whirl => {
            fx.flows.push(Flow { who, slot, wait: (first - 0.25).max(0.0), left: last - first + 0.4 });
        }
        AttackKind::Projectile | AttackKind::Area if look.element != ug_contract::Element::Physical || look.way == Way::Rain => {
            fx.later.push(((first - 0.4).max(0.0), Cue::Gather(who, slot)));
        }
        _ => {}
    }
}

fn strike(fx: &mut Effects, stage: &Stage, bones: &Bones, from: Source, who: Option<CreatureId>, at: Pos, aim: Pos) {
    let (here, there) = (place(at), place(aim));
    if !stage.shows(there) && !stage.shows(here) {
        return;
    }
    let p = &mut fx.pool;
    match from {
        Source::Spell(spell) => {
            let r = stage.game.rules.spell(spell).radius;
            let creature = who.and_then(|id| stage.who(id));
            let tall = creature.and_then(|c| fx.looks.tall.get(usize::from(c.kind.0)).copied()).unwrap_or(1.6);
            let r = if spell == SpellKind::CaveIn { f32::from(r) * TILE + 0.8 } else { f32::from(r) * TILE + 1.0 };
            spells::cast(p, spell, there, who, r, tall);
        }
        Source::Trap(kind) => h::trap(p, kind, here, there),
        Source::Attack(kind, slot) => {
            let Some(look) = fx.looks.of(kind, slot) else { return };
            // Which of the hits it is: that whose moment has come.
            let c = who.and_then(|id| stage.who(id));
            let nr = c.and_then(|c| c.fight.blow).map_or(0, |b| usize::from(b.next.saturating_sub(1)));
            // A shot says twice where it is: when it leaves the hand, and when it ends.
            let leaves = c.is_some_and(|c| c.walk.at.dist(at) < 150);
            if look.kind == AttackKind::Projectile {
                if !leaves {
                    let lands = flying::lob(look.way) > 1.5;
                    flying::burst(p, look, there + Vec3::Y * if lands { 0.25 } else { 0.9 });
                }
                return;
            }
            let Some(blow) = who.and_then(|id| stage.blow(&fx.looks, bones, id, slot, Some(aim), nr)) else { return };
            match look.kind {
                AttackKind::Melee => hits::melee(p, look, &blow),
                AttackKind::Cone => breath::puff(p, look, &blow),
                AttackKind::Area => areas::area(p, look, &blow),
                AttackKind::Leap => hits::land(p, look, &blow),
                AttackKind::OnSelf => hits::own(p, look, &blow, who),
                AttackKind::Beam | AttackKind::Projectile => flash(p, blow.from, look.ink, 0.5),
            }
        }
    }
}

/// A small number that rises and is gone. Few of them, and none for those who want it calm.
fn figure(p: &mut Pool, at: Vec3, value: i32, plus: bool, ink: ug_shape::Ink) {
    if p.calm || p.marks.iter().filter(|m| matches!(m.sign, Sign::Number { .. })).count() >= 12 {
        return;
    }
    let at = at + Vec3::new(p.rand.both() * 0.4, 0.0, p.rand.both() * 0.2);
    let sign = Sign::Number { value: value.unsigned_abs(), plus };
    p.mark(Mark { sign, at, size: 0.065, ink, life: 1.0, add: false, ..Mark::default() });
}
