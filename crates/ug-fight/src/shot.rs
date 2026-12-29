//! What flies (arrows, bolts, bombs, the rolling boulder of a trap) and what lies about on the floor (spores, fire, webs).

use crate::field::{Field, Fighter, clear, door_at, see_through, split};
use crate::settle;
use ug_contract::*;

const ARROW: i32 = speed(1150);
const BOLT: i32 = speed(750);
const BOMB: i32 = speed(650);
/// An arrow that has missed flies on so far.
const BEYOND: i32 = 3 * ONE / 2;
/// Half the width of a shot.
const THICK: i32 = ONE / 8;
const BOULDER: i32 = 2 * ONE / 5;
const LONGEST: u32 = secs(10);
/// Hundredths of the harm for those who only stand in the burst.
const BURST: i32 = 60;
const CLOUD: u32 = secs(4);
const CLOUD_WORKS: u32 = 10;

/// What a hit carries, wherever it comes from.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    /// Before armour. Below 0 heals.
    pub harm: i32,
    pub element: Element,
    /// Status, ticks, power.
    pub status: Option<(Status, u32, i32)>,
    pub radius: i32,
}
pub fn load(rules: &Rules, from: Source, level: u8) -> Load {
    match from {
        Source::Attack(kind, slot) => {
            let row = rules.kind(kind).attack(slot);
            let full = rules.grown(kind, rules.kind(kind).harm, level);
            let harm = full * row.power / 100;
            let status = row.status.map(|s| {
                let light = slot == Slot::A;
                (s, row.lasts, settle::power_of(s, full, harm, light))
            });
            Load { harm, element: row.element, status, radius: row.radius }
        }
        Source::Trap(kind) => {
            let row = rules.device(Device::Trap(kind));
            Load { harm: row.power, element: Element::Physical, status: None, radius: 0 }
        }
        Source::Spell(kind) => {
            let row = rules.spell(kind);
            let (element, status) = match kind {
                SpellKind::Firestorm => (Element::Fire, Some((Status::Burn, row.lasts.max(20), row.power / 10))),
                SpellKind::Frost => (Element::Cold, Some((Status::Slow, row.lasts, row.power))),
                SpellKind::Spark => (Element::Magic, Some((Status::Stun, 8, 0))),
                _ => (Element::Magic, None),
            };
            Load { harm: row.power, element, status, radius: i32::from(row.radius) * ONE }
        }
    }
}
/// Harm and effect for one, as asks that are answered at the end of the step.
pub fn strike_one(w: &mut World, by: Option<CreatureId>, keeper: Keeper, whom: Foe, load: &Load, share: i32, from: Source) {
    if load.harm != 0 {
        w.asks.hurt.push(Hurt { whom, harm: load.harm * share / 100, element: load.element, by, from: Some(from), keeper });
    }
    if let (Some((status, ticks, power)), Foe::Creature(whom)) = (load.status, whom) {
        // The power of these is the speed that is left: half of it would be twice the effect.
        let power = if matches!(status, Status::Slow | Status::Haste) { power } else { power * share / 100 };
        w.asks.afflict.push(Afflict { whom, status, ticks, power, by });
    }
}

/// Sent off with a little of bad aim and ahead of who walks.
pub fn send(w: &mut World, me: &Fighter, blow: &Blow, load: &Load, target: Pos, went: Pos, out: &mut Vec<Event>) {
    let homing = homes(load.element);
    let speed = match () {
        _ if homing => BOLT,
        _ if load.radius > 0 => BOMB,
        _ => ARROW,
    };
    let far = me.at.dist(target);
    let ticks = (far / speed).min(12);
    // Whoever aims at what stands still hits it, and does not shoot over it.
    let still = matches!(blow.foe, Some(Foe::Thing(_)));
    let stray = if still { 0 } else { far / 13 };
    let mut dice = w.dice(Stream::Fight, me.id.0);
    let mut to =
        Pos { x: target.x + went.x * ticks + dice.between(-stray, stray), y: target.y + went.y * ticks + dice.between(-stray, stray) };
    if !homing && !still && load.radius == 0 && far > 0 {
        let (dx, dy) = (to.x - me.at.x, to.y - me.at.y);
        to = Pos { x: to.x + dx * (BEYOND / 8) / (far / 8 + 1), y: to.y + dy * (BEYOND / 8) / (far / 8 + 1) };
    }
    let edge = |v: i32, n: u8| v.clamp(1, i32::from(n) * ONE - 1);
    to = Pos { x: edge(to.x, w.map.w), y: edge(to.y, w.map.h) };
    let at = me.at.toward(to, me.radius.min(far));
    let from = Source::Attack(me.kind, blow.slot);
    let id = w.add_thing(ThingKind::Shot { from, by: Some(me.id), to, target: blow.foe, speed }, at, me.keeper);
    out.push(Event::Shot(id));
}
/// Bolts of magic follow their target, arrows don't.
fn homes(element: Element) -> bool {
    matches!(element, Element::Magic | Element::Shadow | Element::Holy)
}

pub fn fly(w: &mut World, rules: &Rules, field: &Field, out: &mut Vec<Event>) {
    let flying: Vec<ThingId> = w.things.iter().filter(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Shot { .. })).map(|t| t.0).collect();
    for id in flying {
        one(w, rules, field, id, out);
    }
}
fn one(w: &mut World, rules: &Rules, field: &Field, id: ThingId, out: &mut Vec<Event>) {
    let Some(t) = w.things.get(id) else { return };
    let ThingKind::Shot { from, by, mut to, target, speed } = t.kind else { return };
    let (at, owner, age) = (t.at, t.owner, w.tick - t.since);
    let shooter = by.and_then(|b| w.creatures.get(b));
    let mut load = load(rules, from, shooter.map_or(1, |c| c.level));
    if shooter.is_some_and(|c| c.body.has(Status::Rally)) {
        load.harm = load.harm * 125 / 100;
    }
    let rolls = from == Source::Trap(TrapKind::Boulder);
    let homing = homes(load.element);
    let prey = match target {
        Some(Foe::Creature(c)) => field.get(c),
        _ => None,
    };
    if homing && let Some(f) = prey.filter(|f| !f.away) {
        to = f.at;
    }
    let step = speed.max(ONE / 16);
    let mut next = at.toward(to, step);
    if rolls {
        // It rolls until a wall, wherever it was sent.
        to = Pos { x: to.x + next.x - at.x, y: to.y + next.y - at.y };
    }
    let mut blocked = None;
    let n = at.dist(next) / (ONE / 4) + 1;
    for i in 1..=n {
        let p = Pos { x: at.x + (next.x - at.x) * i / n, y: at.y + (next.y - at.y) * i / n };
        if p.x < 0 || p.y < 0 || !see_through(&w.map, p.tile()) && p.tile() != at.tile() {
            next = Pos { x: at.x + (next.x - at.x) * (i - 1) / n, y: at.y + (next.y - at.y) * (i - 1) / n };
            blocked = Some(p);
            break;
        }
    }
    // Lobbed ones go over the heads of those before the aim.
    let lobbed = load.radius > 0 && !homing && !rolls;
    let ends = next == to && !rolls || blocked.is_some() || age > LONGEST;
    let mut hits: Vec<(i64, Foe)> = Vec::new();
    if !lobbed {
        let thick = if rolls { BOULDER } else { THICK };
        let reach = i64::from(at.dist(next));
        for (whom, _) in w.crowd.near(at, step + 2 * ONE) {
            let Some(f) = field.get(whom) else { continue };
            let spared = if rolls { w.company.friends(owner, f.keeper) && f.keeper != owner } else { !w.foes(owner, f.keeper) };
            if f.away || Some(whom) == by || spared {
                continue;
            }
            let (along, beside) = split(at, next, f.at);
            // A rolling stone passes everybody once: in the tick in which it goes by the middle.
            let (low, high) = if rolls { (0, reach - 1) } else { (-i64::from(f.radius), reach + i64::from(f.radius + thick)) };
            if at != next && (low..=high).contains(&along) && beside <= i64::from(f.radius + thick) {
                hits.push((along, Foe::Creature(whom)));
            }
        }
        hits.sort_by_key(|h| h.0);
    }
    if rolls {
        for (_, foe) in hits {
            strike_one(w, None, NOBODY, foe, &load, 100, from);
        }
        if blocked.is_some() || age > LONGEST {
            out.push(Event::Strike { from, who: None, at, aim: next });
        }
        return settle_shot(w, id, at, next, ThingKind::Shot { from, by, to, target, speed }, ends);
    }
    let door = blocked.and_then(|p| door_at(w, p.tile())).filter(|d| w.foes(owner, d.1)).map(|d| Foe::Thing(d.0));
    let thing =
        target.filter(|f| ends && matches!(f, Foe::Thing(_)) && field.place(w, *f).is_some_and(|p| p.at.dist(next) <= p.radius + ONE / 2));
    let first = hits.first().map(|h| h.1).or(door).or(thing);
    if first.is_none() && !ends {
        return settle_shot(w, id, at, next, ThingKind::Shot { from, by, to, target, speed }, false);
    }
    let place = first.and_then(|f| if let Foe::Creature(c) = f { field.get(c).map(|f| f.at) } else { None }).unwrap_or(next);
    out.push(Event::Strike { from, who: by, at, aim: place });
    let mut any = false;
    if let Some(foe) = first {
        strike_one(w, by, owner, foe, &load, 100, from);
        any = true;
    }
    if load.radius > 0 {
        let round: Vec<(Foe, i32)> = field
            .foes_at(w, owner, place, load.radius + ONE)
            .filter(|f| f.at.dist(place) <= load.radius + f.radius && Some(Foe::Creature(f.id)) != first && clear(&w.map, place, f.at))
            .map(|f| (Foe::Creature(f.id), if target == Some(Foe::Creature(f.id)) { 100 } else { BURST }))
            .collect();
        any |= !round.is_empty();
        for (foe, share) in round {
            strike_one(w, by, owner, foe, &load, share, from);
        }
        leave_cloud(w, owner, by, from, &load, load.radius, place);
    }
    if !any && let Some(by) = by {
        out.push(Event::Missed(by));
    }
    settle_shot(w, id, at, next, ThingKind::Shot { from, by, to, target, speed }, true);
}
fn settle_shot(w: &mut World, id: ThingId, was: Pos, at: Pos, kind: ThingKind, gone: bool) {
    if let Some(t) = w.things.get_mut(id) {
        (t.was, t.at, t.kind, t.gone) = (was, at, kind, gone);
    }
}

/// Poison, fire and webs stay on the floor for a while.
pub fn leave_cloud(w: &mut World, owner: Keeper, by: Option<CreatureId>, from: Source, load: &Load, radius: i32, at: Pos) {
    if radius < ONE / 5 || !matches!(from, Source::Attack(..)) || !see_through(&w.map, at.tile()) {
        return;
    }
    let (status, power) = match (load.element, load.status) {
        (Element::Poison, _) => (Status::Poison, (load.harm / 4).max(1)),
        (Element::Fire, Some((Status::Burn, ..))) => (Status::Burn, (load.harm / 4).max(1)),
        (Element::Physical, Some((Status::Root, ..))) => (Status::Slow, 55),
        _ => return,
    };
    let until = w.tick + CLOUD;
    w.add_thing(ThingKind::Cloud { from, status, power, radius: radius.max(ONE / 2), until, by }, at, owner);
}
pub fn clouds(w: &mut World, field: &Field) {
    let all: Vec<(ThingId, Thing)> =
        w.things.iter().filter(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Cloud { .. })).map(|(id, t)| (id, t.clone())).collect();
    for (id, t) in all {
        let ThingKind::Cloud { status, power, radius, until, by, .. } = t.kind else { continue };
        if until <= w.tick {
            if let Some(t) = w.things.get_mut(id) {
                t.gone = true;
            }
        } else if w.turn_of(id.0, CLOUD_WORKS) {
            let inside: Vec<CreatureId> =
                field.foes_at(w, t.owner, t.at, radius + ONE).filter(|f| f.at.dist(t.at) <= radius + f.radius).map(|f| f.id).collect();
            for whom in inside {
                w.asks.afflict.push(Afflict { whom, status, ticks: 25, power, by });
            }
        }
    }
}
