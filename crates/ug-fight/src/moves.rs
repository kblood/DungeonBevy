//! Getting to a foe, round it, away from it, and being thrown.

use crate::field::{Field, Fighter, clear, main_shot};
use crate::heart;
use crate::pick::{self, Sees};
use ug_contract::*;

/// Thousandths of the usual speed when it runs; over 1400 the view shows running.
pub const RUN: u16 = 1700;
/// Nearer than this one who shoots takes a step back, but not all the time, or nobody would ever catch him.
const TOO_NEAR: i32 = 3 * ONE / 2;
const STEP_AGAIN: u32 = secs(5);
const STEP_LASTS: u32 = secs(3) / 2;
/// Gives up a foe it could not get at for so long.
pub const PATIENCE: u32 = secs(9);

/// What the face and the legs do while it waits.
pub fn stand(c: &mut Creature, tick: u32, at: Option<Pos>) {
    c.halt();
    c.walk.hurry = 0;
    if let Some(at) = at.filter(|p| *p != c.walk.at) {
        c.walk.look = Pos { x: at.x - c.walk.at.x, y: at.y - c.walk.at.y };
    }
    c.does(Act::Stand, tick);
}
pub fn go(c: &mut Creature, tick: u32, goal: Goal, hurry: u16) {
    // Arrived, but the foe has moved on: the same goal has to be looked for again.
    if c.walk.goal == Some(goal) && c.walk.state == Going::There {
        c.halt();
    }
    c.go(goal);
    c.walk.hurry = hurry;
    c.does(Act::Go, tick);
}

/// The distance from edge to edge a kind likes to fight at.
pub fn likes(kind: &KindRow) -> i32 {
    match main_shot(kind) {
        Some(slot) => kind.attack(slot).reach * 85 / 100,
        None => kind.attack(Slot::A).reach * 85 / 100,
    }
}

/// Closer than that while a blow with a shorter arm is ready, or it would stand where only its first one reaches and never use it.
/// Those who shoot only do so with somebody who has come close anyway.
fn wishes(kind: &KindRow, c: &Creature, me: &Fighter, gap: i32, tick: u32) -> i32 {
    let usual = likes(kind);
    if me.ranged && gap > TOO_NEAR {
        return usual;
    }
    [Slot::B, Slot::Special]
        .into_iter()
        .map(|s| (s, kind.attack(s)))
        .filter(|(s, row)| c.level >= row.level && c.fight.ready[*s as usize] <= tick && !pick::helps(row))
        .filter_map(|(_, row)| match row.kind {
            AttackKind::Area if row.reach == 0 => Some(row.radius * 3 / 4),
            AttackKind::Melee | AttackKind::Area => Some(row.reach),
            AttackKind::Cone => Some(row.reach * 4 / 5),
            _ => None,
        })
        .map(|reach| reach * 85 / 100)
        .fold(usual, i32::min)
}

/// Between two blows: closer, farther, to a free place, or just waiting.
pub fn close_in(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, foe: Foe, s: &Sees, out: &mut Vec<Event>) {
    let tick = w.tick;
    let kind = rules.kind(me.kind);
    let Some(c) = w.creatures.get(me.id) else { return };
    let (busy, may_step) = (c.fight.step_until > tick && c.walk.state == Going::Walking && c.walk.goal.is_some(), c.fight.step_at <= tick);
    let state = c.walk.state;
    let who = c.traveller(rules);
    if busy {
        return;
    }
    let range = wishes(kind, c, me, s.gap, tick);
    let near = s.gap <= likes(kind) && s.clear;
    if !me.ranged && matches!(foe, Foe::Creature(_)) && (s.gap > range || !s.clear) {
        if !c.fight.detour.is_empty() {
            if heart::goes_round(w, me, s.place.at) {
                return;
            }
        } else if heart::detour(w, field, me, who, s.place.at, out) {
            return;
        }
    }
    let step = if me.ranged && may_step && s.clear {
        let pressed = field.foes(w, me, TOO_NEAR + me.radius + ONE / 2).any(|f| !f.ranged && !f.worker);
        // Now and then a step aside, so that shooters don't stand like posts.
        let aside = s.gap <= range && w.turn_of(me.id.0, 40) && w.dice(Stream::Walk, me.id.0).chance(300);
        if pressed || aside { away_tile(w, field, me, who, 3, Some((s.place.at, range + s.place.radius + me.radius))) } else { None }
    } else {
        None
    };
    let seat = if me.ranged || s.gap <= range { None } else { seat(w, field, me, who, foe, s) };
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    if near {
        c.fight.near_at = tick;
    }
    if let Some(t) = step {
        (c.fight.step_until, c.fight.step_at) = (tick + STEP_LASTS, tick + STEP_AGAIN);
        go(c, tick, Goal::To(t), RUN);
        return;
    }
    if s.gap <= range && s.clear {
        stand(c, tick, Some(s.place.at));
        return;
    }
    let hurry = if s.gap > 3 * ONE { RUN } else { 1150 };
    let touch = me.radius + s.place.radius;
    // Seats and long ways are thought over a few times a second only; the legs go on meanwhile.
    let think = c.walk.goal.is_none() || state != Going::Walking || (tick + me.id.0).is_multiple_of(8);
    if !think {
        return;
    }
    let goal = match (seat, foe) {
        // On its seat, but the arm is too short: straight at it.
        (Some(t), Foe::Creature(id)) if t == c.tile() => Goal::Near(id, touch + range * 9 / 10),
        (Some(t), _) if t != c.tile() => Goal::To(t),
        (_, Foe::Creature(id)) => Goal::Near(id, if s.clear { touch + range * 9 / 10 } else { (touch + range / 2).min(2 * ONE) }),
        (_, Foe::Thing(_)) => {
            let t = s.place.at.tile();
            if w.map[t].latch == Latch::None { Goal::To(t) } else { Goal::Beside(t) }
        }
    };
    go(c, tick, goal, hurry);
}

/// A free place round a foe that is near: so they surround it and don't queue. `None` when it is still far or alone with it.
fn seat(w: &World, field: &Field, me: &Fighter, who: Traveller, foe: Foe, s: &Sees) -> Option<Tile> {
    let middle = s.place.at.tile();
    if w.map[middle].latch != Latch::None || s.gap > 5 * ONE {
        return None;
    }
    let others: Vec<&Fighter> = field.others_on(me, foe).filter(|o| !o.ranged).collect();
    if others.is_empty() && matches!(foe, Foe::Creature(_)) {
        return None;
    }
    let free = |t: &Tile| {
        price(&w.map[*t], who, w.map.mates_of(who.keeper)).is_some()
            && w.map[*t].latch == Latch::None
            && !others.iter().any(|o| o.goes.unwrap_or(o.at.tile()) == *t)
            && clear(&w.map, t.middle(), s.place.at)
    };
    // The one it goes to already is a little nearer than it is, or two would change places for ever.
    let far = |t: Tile| me.at.dist(t.middle()) - if me.goes == Some(t) { ONE / 2 } else { 0 };
    w.map.around(middle).filter(free).min_by_key(|t| (far(*t), *t))
}

/// A tile a few steps away that is far from enemies. `keep`: not farther than so much from there.
pub fn away_tile(w: &World, field: &Field, me: &Fighter, who: Traveller, steps: i32, keep: Option<(Pos, i32)>) -> Option<Tile> {
    let here = me.at.tile();
    let foes: Vec<Pos> = field.foes(w, me, 6 * ONE).filter(|f| !f.worker).map(|f| f.at).collect();
    let mut best = None;
    for dy in -steps..=steps {
        for dx in -steps..=steps {
            let Some(t) = w.map.at(i32::from(here.x) + dx, i32::from(here.y) + dy) else { continue };
            let at = t.middle();
            let mates = w.map.mates_of(who.keeper);
            if t == here || w.map[t].latch != Latch::None || price(&w.map[t], who, mates).is_none() || !clear(&w.map, me.at, at) {
                continue;
            }
            if keep.is_some_and(|(p, far)| at.dist(p) > far) {
                continue;
            }
            let danger = foes.iter().map(|f| f.dist(at)).min().unwrap_or(6 * ONE).min(5 * ONE);
            let crowded = field.rows.iter().any(|f| f.id != me.id && (f.goes == Some(t) || f.at.tile() == t));
            let score = 2 * danger - me.at.dist(at) / 2 - if crowded { ONE } else { 0 };
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, t));
            }
        }
    }
    best.map(|b| b.1)
}

/// How far a body slides from `from` towards a direction before something solid stops it.
pub fn slide(map: &Map, who: Traveller, from: Pos, dir: Pos, parts: i32, radius: i32) -> Pos {
    let length = i64::from(dir.x.abs().max(dir.y.abs()).max(1));
    let far = |from: i32, d: i32| from + (i64::from(d) * 32 * i64::from(ONE) / length) as i32;
    let end = Pos { x: far(from.x, dir.x), y: far(from.y, dir.y) };
    let mut at = from;
    let mut left = parts;
    while left > 0 {
        let next = at.toward(end, (ONE / 8).min(left));
        let nose = at.toward(end, ONE / 8 + radius);
        if !stands(map, who, next.tile()) || !stands(map, who, nose.tile()) || next == at {
            break;
        }
        at = next;
        left -= ONE / 8;
    }
    at
}
pub fn stands(map: &Map, who: Traveller, t: Tile) -> bool {
    t.x < map.w && t.y < map.h && map[t].latch == Latch::None && price(&map[t], who, map.mates_of(who.keeper)).is_some()
}

/// Moves everybody who is in the air. The path is forgotten: it began somewhere else.
pub fn throw(w: &mut World) {
    for (_, c) in w.creatures.iter_mut() {
        let Some(t) = &mut c.fight.thrown else { continue };
        if c.gone || matches!(c.driver, Driver::Hand | Driver::Captive) {
            c.fight.thrown = None;
            continue;
        }
        let left = i32::from(t.left.max(1));
        let at = c.walk.at;
        c.walk.was = at;
        c.walk.at = Pos { x: at.x + (t.to.x - at.x) / left, y: at.y + (t.to.y - at.y) / left };
        t.left = t.left.saturating_sub(1);
        c.walk.path.clear();
        c.walk.sought = None;
        if t.left == 0 {
            c.walk.at = t.to;
            c.fight.thrown = None;
        }
    }
}
