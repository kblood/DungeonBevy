//! Looking through a creature's eyes: the player's directions move it, step by step, along the walls.

use crate::{for_each_grip, forget};
use ug_contract::*;

/// Half the width with which a steered creature feels for walls, at most: a big one must still get through a door.
const FEELER: i32 = 300;

/// A tap that began and ended in one tick was a wish for that tick only.
pub fn begin(w: &mut World) {
    for_each_grip(w, |w, by| {
        let magic = &mut w.keeper(by).magic;
        if std::mem::take(&mut magic.tapped) {
            magic.steer.strike = None;
        }
    });
}

/// Whoever of this dungeon looks through that creature lets it go.
pub fn let_go_of(w: &mut World, rules: &Rules, by: Keeper, id: CreatureId) {
    // Also while the grips are changed about for an order: it is the one with this creature that is released, wherever it lies.
    if let Some(slot) = w.state(by).magic.looks(id) {
        w.keeper(by).magic.swap(slot);
        release(w, rules, by);
        w.keeper(by).magic.swap(slot);
    }
}

pub fn enter(w: &mut World, rules: &Rules, by: Keeper, id: CreatureId) {
    release(w, rules, by);
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    forget(c, tick);
    c.give(Driver::Player);
    c.does(Act::Stand, tick);
    w.keeper(by).magic.eyes = Some(id);
}

/// Lets the creature go its own way again, if there is one.
pub fn release(w: &mut World, rules: &Rules, by: Keeper) {
    let tick = w.tick;
    let magic = &mut w.keeper(by).magic;
    let eyes = magic.eyes.take();
    magic.steer = Steer::default();
    magic.tapped = false;
    let Some(id) = eyes else { return };
    let Some(c) = w.creatures.get_mut(id).filter(|c| !c.gone && c.driver == Driver::Player) else { return };
    let home = c.home(rules);
    forget(c, tick);
    c.give(home);
    if c.fight.blow.is_none() {
        c.does(Act::Stand, tick);
    }
    w.asks.mood.push((id, Mood::Possessed));
}

pub fn steer(w: &mut World, by: Keeper, mut steer: Steer) {
    let tick = w.tick;
    let magic = &mut w.keeper(by).magic;
    if magic.eyes.is_none() {
        return;
    }
    if steer.strike.is_some() {
        magic.struck_at = tick;
        magic.tapped = false;
    } else if magic.struck_at == tick && magic.steer.strike.is_some() {
        steer.strike = magic.steer.strike;
        magic.tapped = true;
    }
    magic.steer = steer;
}

/// Once a tick, after the orders.
pub fn go(w: &mut World, rules: &Rules) {
    for_each_grip(w, |w, by| walk(w, rules, by));
}
fn walk(w: &mut World, rules: &Rules, by: Keeper) {
    let Some(id) = w.state(by).magic.eyes else { return };
    if !w.creatures.get(id).is_some_and(|c| !c.gone && c.driver == Driver::Player && c.keeper == by) {
        release(w, rules, by);
        return;
    }
    let (steer, tick) = (w.state(by).magic.steer, w.tick);
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.walk.goal = None;
    let step = if c.fight.blow.is_some() { (0, 0) } else { pace(&w.map, rules, c, steer.go) };
    let held = c.body.has(Status::Stun);
    let turn = if steer.look == (0, 0) { steer.go } else { steer.look };
    if turn != (0, 0) && !held {
        c.walk.look = Pos { x: turn.0.into(), y: turn.1.into() };
    }
    let from = c.walk.at;
    c.walk.was = from;
    let who = c.traveller(rules);
    let feeler = rules.kind(c.kind).radius.min(FEELER);
    c.walk.at = slide(&w.map, who, feeler, from, step);
    if c.fight.blow.is_none() {
        c.does(if c.walk.at == from { Act::Stand } else { Act::Go }, tick);
    }
}

/// The step it would take in the open.
fn pace(map: &Map, rules: &Rules, c: &Creature, go: (i16, i16)) -> (i32, i32) {
    if c.body.has(Status::Stun) || c.body.has(Status::Root) {
        return (0, 0);
    }
    let mut speed = i64::from(rules.kind(c.kind).speed);
    for e in c.body.effects.iter().filter(|e| matches!(e.status, Status::Slow | Status::Haste)) {
        speed = speed * i64::from(e.power.clamp(10, 300)) / 100;
    }
    if map[c.tile()].ground == Ground::Water && !rules.kind(c.kind).flies {
        speed = speed * 2 / 3;
    }
    // Never a whole tile at once: nobody steps over a wall.
    let speed = speed.min(i64::from(ONE / 2));
    let (x, y) = (i64::from(go.0), i64::from(go.1));
    let long = (x * x + y * y).isqrt().max(i64::from(ONE));
    ((x * speed / long) as i32, (y * speed / long) as i32)
}

/// Each axis by itself, so that one slides along a wall instead of sticking to it.
fn slide(map: &Map, who: Traveller, feeler: i32, from: Pos, step: (i32, i32)) -> Pos {
    let mut at = from;
    for (dx, dy) in [(step.0, 0), (0, step.1)] {
        for part in [1, 2, 4, 8] {
            let to = Pos { x: at.x + dx / part, y: at.y + dy / part };
            if fits(map, who, feeler, at, to) {
                at = to;
                break;
            }
        }
    }
    at
}

fn fits(map: &Map, who: Traveller, feeler: i32, from: Pos, to: Pos) -> bool {
    let corners = |p: Pos| {
        [(-1, -1), (1, -1), (-1, 1), (1, 1)].map(|(x, y)| {
            let (x, y) = (p.x + x * feeler, p.y + y * feeler);
            map.at(x.div_euclid(ONE), y.div_euclid(ONE))
        })
    };
    let open = |t: Option<Tile>| t.is_some_and(|t| price(&map[t], who, map.mates_of(who.keeper)).is_some());
    let old = corners(from);
    // A wall it already touches (it was pushed there) does not hold it, but the middle never goes in.
    let middle = map.at(to.x.div_euclid(ONE), to.y.div_euclid(ONE));
    let same = middle == map.at(from.x.div_euclid(ONE), from.y.div_euclid(ONE));
    middle.is_some() && (same || open(middle)) && corners(to).into_iter().all(|t| open(t) || (t.is_some() && old.contains(&t)))
}
