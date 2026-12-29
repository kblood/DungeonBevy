//! Captives. Answers [`Order::Judge`] and [`Order::CellRule`]. Writes `Creature::captive`, `KeeperState::jail`; drives [`Driver::Captive`].
//!
//! Owner: lane `cells`. Rules in its brief and docs/PLAN.md. The hand takes a captive with `give(Driver::Hand)`, which empties `spot`;
//! so a captive without a spot, or with any other driver than the hand, has just come down to the ground.

#![forbid(unsafe_code)]

mod fates;
mod places;
#[cfg(test)]
mod tests;

use places::{beside, is_spot, near_post, place_for, ward};
use ug_contract::*;

/// A friend who can fight keeps captives calm from so far: tiles.
const WATCH: i32 = 6;
/// Nerve lost each second while guarded.
const CALM: u16 = 100;
/// Between two of the same news.
const FULL_AGAIN: u32 = secs(60);
const OUT_AGAIN: u32 = secs(30);
/// A captive gets back a twentieth of its health so often.
const HEAL: u32 = secs(4);

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for (by, order) in w.orders() {
        match order {
            Order::Judge { captive, fate } => judge(w, rules, by, captive, fate, out),
            Order::CellRule { fate } => rule(w, by, fate, out),
            _ => {}
        }
    }
    let mut down = Vec::new();
    let mut held = Vec::new();
    for (id, c) in w.creatures.iter().filter(|(_, c)| !c.gone && c.driver != Driver::Hand) {
        if c.captive.is_some() || c.driver == Driver::Captive {
            held.push(id);
        } else if c.driver == Driver::Down {
            down.push(id);
        }
    }
    if !down.is_empty() {
        let dragged: Vec<_> = w.creatures.iter().filter_map(|(_, c)| c.work.drags).collect();
        for id in down.into_iter().filter(|id| !dragged.contains(id)) {
            lock_up(w, rules, id, out);
        }
    }
    for id in held {
        keep(w, rules, id, out);
    }
    if w.turn_of(0, HZ) {
        count(w);
    }
}

fn rule(w: &mut World, by: Keeper, fate: Fate, out: &mut Vec<Event>) {
    if usize::from(by.0) >= w.keepers.len() {
        return;
    }
    if fate == Fate::Persuade && w.rooms_of(by, RoomKind::Parlour).next().is_none() {
        out.push(Event::Refused(by, Why::NotThere));
    } else {
        w.keeper(by).jail.rule = fate;
    }
}

fn judge(w: &mut World, rules: &Rules, by: Keeper, id: CreatureId, fate: Fate, out: &mut Vec<Event>) {
    let parlour = w.rooms_of(by, RoomKind::Parlour).next().is_some();
    let Some(c) = w.creatures.get_mut(id).filter(|c| !c.gone && c.captive.is_some()) else {
        return out.push(Event::Refused(by, Why::NotThere));
    };
    let hollow = rules.kind(c.kind).has(Trick::NeedsNothing);
    let Some(cap) = c.captive.as_mut() else { return };
    if cap.of != by {
        out.push(Event::Refused(by, Why::NotYours));
    } else if fate == Fate::Persuade && !parlour {
        out.push(Event::Refused(by, Why::NotThere));
    } else {
        decide(cap, fate, hollow);
    }
}

/// Another fate begins from nothing. Hollow bones can't starve.
fn decide(cap: &mut Captive, fate: Fate, hollow: bool) {
    let fate = if hollow && fate == Fate::Wither { Fate::Hold } else { fate };
    if cap.fate != fate {
        (cap.fate, cap.done, cap.ticks) = (fate, 0, 0);
    }
}

/// One who lies beaten and whom nobody carries: behind bars when it lies in strange cells.
fn lock_up(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    let (at, side, tick) = (c.tile(), c.keeper, w.tick);
    let of = w.map[at].owner;
    if !w.foes(of, side) || of == HEROES || w.core(of).is_none() {
        return;
    }
    let here = ward(w, at, of) == Some(RoomKind::Cells);
    // Those who lie elsewhere are only looked at for the news, which can wait a second.
    if !here && (!w.turn_of(id.0, HZ) || w.rooms_of(of, RoomKind::Cells).next().is_none()) {
        return;
    }
    let who = Traveller { keeper: of, ..c.traveller(rules) };
    // A closed door elsewhere is no reason to say that the cells are full.
    let spot = place_for(w, RoomKind::Cells, at, who, here);
    let Some(spot) = spot else {
        let jail = &mut w.keeper(of).jail;
        if jail.told_full == 0 || tick >= jail.told_full + FULL_AGAIN {
            jail.told_full = tick;
            out.push(Event::Alarm(of, at, News::CellsFull));
        }
        return;
    };
    if !here {
        return;
    }
    let mut cap = Captive { of, fate: Fate::Hold, since: tick, done: 0, ticks: 0, nerve: 0 };
    let fate = w.state(of).jail.rule;
    let Some(c) = w.creatures.get_mut(id) else { return };
    decide(&mut cap, fate, rules.kind(c.kind).has(Trick::NeedsNothing));
    c.captive = Some(cap);
    c.give(Driver::Captive);
    c.spot = Some(spot);
    c.go(Goal::To(spot));
    // Enough to be alive: also one who gets no food lies there breathing.
    let health = c.body.full / 10 - c.body.health;
    heal(w, id, of, health);
    out.push(Event::Jailed(id, of));
}

fn heal(w: &mut World, id: CreatureId, keeper: Keeper, by: i32) {
    if by > 0 {
        let whom = Foe::Creature(id);
        w.asks.hurt.push(Hurt { whom, harm: -by, element: Element::Physical, by: None, from: None, keeper });
    }
}

/// A tick of one captive.
fn keep(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get_mut(id) else { return };
    let Some(cap) = c.captive else {
        // Somebody let it go without telling anybody who drives it now.
        let home = c.home(rules);
        return c.give(home);
    };
    if w.core(cap.of).is_none() {
        return set_free(w, rules, id, out);
    }
    if !settled(w, rules, id) {
        return set_free(w, rules, id, out);
    }
    if w.turn_of(id.0, HZ) && nerves(w, rules, id, cap.of) {
        return set_free(w, rules, id, out);
    }
    fates::work(w, rules, id, out);
}

/// Sees to it that it has a place and gets there. False when there is no place for it: then nothing holds it.
fn settled(w: &mut World, rules: &Rules, id: CreatureId) -> bool {
    let Some(c) = w.creatures.get(id) else { return true };
    let Some(cap) = c.captive else { return true };
    let (at, spot, state, landed) = (c.tile(), c.spot, c.walk.state, c.driver != Driver::Captive || c.spot.is_none());
    let who = Traveller { keeper: cap.of, breaks: false, ..c.traveller(rules) };
    let here = ward(w, at, cap.of);
    let led = landed && here == Some(RoomKind::Parlour);
    if landed && here.is_none() {
        return false;
    }
    // Carried out of the parlour and put behind bars: enough of the tickling. One who only waits here for a seat has not begun yet.
    let back = landed && here == Some(RoomKind::Cells) && cap.fate == Fate::Persuade && (cap.done > 0 || cap.ticks > 0);
    let wish = if led || cap.fate == Fate::Persuade && !back { RoomKind::Parlour } else { RoomKind::Cells };
    let goes_to = spot.filter(|_| !landed).and_then(|s| ward(w, s, cap.of));
    let stuck = matches!(state, Going::NoWay | Going::Door(_));
    let mut next = spot;
    if landed || goes_to.is_none() {
        next = place_for(w, wish, at, who, true).or_else(|| place_for(w, RoomKind::Cells, at, who, true)).or_else(|| here.and_then(|_| beside(w, at)));
    } else if stuck {
        // Waits where it is, when that is a room for it. In a corridor it turns round; should that fail too, its nerve ends it.
        let other = if goes_to == Some(RoomKind::Cells) { RoomKind::Parlour } else { RoomKind::Cells };
        next = if here.is_some() { beside(w, at).or(spot) } else { place_for(w, other, at, who, true).or(spot) };
    } else if w.turn_of(id.0, 3 * HZ) && !(goes_to == Some(wish) && spot.is_some_and(|s| is_spot(w, s))) {
        next = place_for(w, wish, at, who, true).or(spot);
    }
    let Some(next) = next else { return false };
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return true };
    if (led || back) && let Some(cap) = c.captive.as_mut() {
        decide(cap, if led { Fate::Persuade } else { Fate::Hold }, false);
    }
    c.give(Driver::Captive);
    if c.spot != Some(next) {
        c.spot = Some(next);
        c.halt();
        c.go(Goal::To(next));
    } else if stuck {
        c.halt();
        if at != next && tick.wrapping_add(id.0).is_multiple_of(HZ) {
            c.go(Goal::To(next));
        }
    } else if at != next {
        c.go(Goal::To(next));
    } else if c.walk.state == Going::There {
        c.halt();
    }
    true
}

/// Once a second. True when it can't be held any longer.
fn nerves(w: &mut World, rules: &Rules, id: CreatureId, of: Keeper) -> bool {
    let Some(c) = w.creatures.get(id) else { return false };
    let at = c.walk.at;
    let able = |c: &Creature| {
        c.keeper == of && c.about() && c.act != Act::Sleep && !rules.kind(c.kind).worker && !c.body.has(Status::Stun) && c.body.health > 0
    };
    let calm = w.crowd.near(at, WATCH * ONE).any(|(o, _)| w.creatures.get(o).is_some_and(able)) || near_post(w, of, at.tile());
    // The share of this second, so that the sum is right although the share is no whole number.
    let sum = |second: u64| second * 1000 * u64::from(HZ) / u64::from(rules.base.break_out.max(1));
    let second = u64::from(w.tick / HZ);
    let more = (sum(second + 1) - sum(second)).min(1000) as u16;
    let Some(cap) = w.creatures.get_mut(id).and_then(|c| c.captive.as_mut()) else { return false };
    cap.nerve = if calm { cap.nerve.saturating_sub(CALM) } else { (cap.nerve + more).min(1000) };
    cap.nerve >= 1000
}

/// Out, and home with all it has seen.
fn set_free(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let Some(cap) = c.captive.take() else { return };
    let at = c.tile();
    if c.driver == Driver::Down {
        // Beaten once more outside the cells: it simply lies there.
        return;
    }
    let home = c.home(rules);
    c.give(home);
    c.halt();
    c.does(Act::Stand, tick);
    // Creatures of another keeper just live on: with this mark they would never fight again.
    c.raid.going_home = home == Driver::Raid;
    c.raid.think_at = 0;
    c.life.think_at = 0;
    let health = (c.body.full + 2) / 3 - c.body.health;
    heal(w, id, cap.of, health);
    let jail = &mut w.keeper(cap.of).jail;
    jail.fled = jail.fled.saturating_add(1);
    out.push(Event::BrokeOut(id, cap.of));
    if jail.told_out == 0 || tick >= jail.told_out + OUT_AGAIN {
        jail.told_out = tick;
        out.push(Event::Alarm(cap.of, at, News::BreakOut));
    }
}

fn count(w: &mut World) {
    let taken = w.taken();
    for nr in 0..w.keepers.len() {
        let k = Keeper(nr as u8);
        let captives = w.creatures.iter().filter(|(_, c)| !c.gone && c.captive.is_some_and(|p| p.of == k)).count();
        let free = w.rooms_of(k, RoomKind::Cells).flat_map(|(_, r)| places::spots(r)).filter(|t| !taken.contains(t)).count();
        let jail = &mut w.keepers[nr].jail;
        (jail.captives, jail.places_free) = (captives as u16, free as u16);
    }
}
