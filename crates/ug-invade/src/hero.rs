//! What a single hero does while no foe is near. Called every [`crate::THINK`] ticks for each.

use crate::{dig, eyes, party};
use ug_contract::*;

/// Gold a thief of the first level can carry, and more for each level.
const SACK: u32 = 150;
const SACK_MORE: u32 = 50;
/// Half seconds for a trap and for a sack of gold.
const TAKE_APART: u16 = 6;
const FILL_SACK: u16 = 5;
/// Half seconds shut in before hunger sets in.
const SHUT_IN: u16 = 240;
/// Half seconds the leader waits for stragglers.
const PATIENCE: u8 = 14;

/// Not more than so many tiles away, across counts as one.
pub fn near(a: Tile, b: Tile, tiles: u8) -> bool {
    a.x.abs_diff(b.x) <= tiles && a.y.abs_diff(b.y) <= tiles
}

fn go(c: &mut Creature, goal: Goal, hurry: u16, tick: u32) {
    if c.walk.state == Going::NoWay {
        c.halt();
    }
    c.go(goal);
    c.walk.hurry = hurry;
    c.does(if c.walk.state == Going::There { Act::Guard } else { Act::Go }, tick);
}
fn stand(c: &mut Creature, act: Act, tick: u32) {
    c.halt();
    c.does(act, tick);
}

/// Starts the way anew for whoever pushes against something without coming on.
fn unstick(c: &mut Creature) {
    let waits = c.walk.goal.is_none() || c.walk.state != Going::Walking || c.walk.at.dist(c.walk.was) > 4;
    c.raid.still = if waits { 0 } else { c.raid.still + 1 };
    if c.raid.still >= 8 {
        c.raid.still = 0;
        c.halt();
    }
}

pub fn member(w: &mut World, rules: &Rules, p: &mut Party, nr: usize, out: &mut Vec<Event>) {
    let (id, tick) = (p.members[nr], w.tick);
    let entrance = w.town.entrance.is_some();
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.driver != Driver::Raid || c.gone {
        return;
    }
    if (p.mood == PartyMood::Retreat || c.raid.going_home) && entrance {
        c.raid.going_home = true;
        if p.mood == PartyMood::Retreat && rescue(w, rules, id, out) {
            return;
        }
        homeward(w, rules, id, out);
        return;
    }
    unstick(c);
    if door(w, rules, id, out) {
        return;
    }
    match p.mood {
        PartyMood::Gather | PartyMood::Retreat => {
            if let Some(c) = w.creatures.get_mut(id)
                && (c.act != Act::Rise || tick > c.act_since + secs(1))
            {
                stand(c, Act::Guard, tick);
            }
        }
        PartyMood::Fight => help(w, p, id),
        PartyMood::Regroup => regroup(w, p, nr),
        PartyMood::March => march(w, rules, p, nr, out),
    }
}

/// To the nearest friend who fights; there it finds a foe of its own. When that is a door, all who find room lend a hand.
fn help(w: &mut World, p: &Party, id: CreatureId) {
    let tick = w.tick;
    let Some(at) = w.creatures.get(id).map(|c| c.walk.at) else { return };
    let fights = |f: &CreatureId| w.creatures.get(*f).filter(|c| c.driver == Driver::Fight).map(|c| (c.walk.at.dist2(at), *f));
    let friend = p.members.iter().filter(|f| **f != id).filter_map(fights).min();
    let door = friend.and_then(|(_, f)| w.creatures.get(f)).and_then(|f| f.fight.foe).and_then(|foe| match foe {
        Foe::Thing(thing) => w.things.get(thing).filter(|t| !t.gone && matches!(t.kind, ThingKind::Door { .. })).map(|t| t.at.tile()),
        Foe::Creature(_) => None,
    });
    let Some(c) = w.creatures.get_mut(id) else { return };
    match (door, friend) {
        (Some(door), _) => go(c, Goal::To(door), 1200, tick),
        (_, Some((_, friend))) => go(c, Goal::Near(friend, 2 * ONE), 1200, tick),
        _ => stand(c, Act::Guard, tick),
    }
}

fn regroup(w: &mut World, p: &Party, nr: usize) {
    let (id, tick) = (p.members[nr], w.tick);
    let Some(c) = w.creatures.get_mut(id) else { return };
    match p.leader {
        Some(lead) if lead != id => go(c, Goal::Near(lead, 2 * ONE), 1100, tick),
        _ => stand(c, Act::Guard, tick),
    }
    // Bandages, once a second.
    if (tick / crate::THINK).is_multiple_of(2) && c.body.health < c.body.full {
        let harm = -(c.body.full / 40).max(1);
        w.asks.hurt.push(Hurt { whom: Foe::Creature(id), harm, element: Element::Holy, by: None, from: None, keeper: HEROES });
    }
}

fn march(w: &mut World, rules: &Rules, p: &mut Party, nr: usize, out: &mut Vec<Event>) {
    let (id, tick) = (p.members[nr], w.tick);
    let Some(row) = w.creatures.get(id).map(|c| rules.kind(c.kind)) else { return };
    if row.has(Trick::Steals) && steal(w, rules, id, out) {
        return;
    }
    if row.has(Trick::Disarms) && disarm(w, rules, p, id, out) {
        return;
    }
    if let Some(at) = p.dig.filter(|_| p.digger == Some(id)) {
        if !dig::work(w, rules, id, at, out) {
            // Dug through, or no way to it: a new plan either way.
            p.failed = if w.map[at].ground.open() { 0 } else { p.failed.saturating_add(1) };
            (p.aim, p.dig, p.think_at) = (None, None, tick);
            if let Some(c) = w.creatures.get_mut(id) {
                stand(c, Act::Guard, tick);
            }
        }
        return;
    }
    if at_core(w, rules, p, id, out) {
        return;
    }
    if tick < p.hold_until {
        if let Some(c) = w.creatures.get_mut(id) {
            stand(c, Act::Guard, tick);
        }
        return;
    }
    if p.leader == Some(id) {
        lead(w, rules, p, id, out);
    } else if let Some(at) = p.leader.and_then(|l| w.creatures.get(l)).map(Creature::tile) {
        // The strong ones before, bows in the middle, healers behind.
        let apart = ONE + ONE / 4 + (nr as i32 % 2) * ONE / 2 + party::rank(row) * 5 * ONE / 4;
        let Some(c) = w.creatures.get(id) else { return };
        let joined = w.links.joined(&w.map, c.traveller(rules), c.tile(), at);
        let Some(c) = w.creatures.get_mut(id) else { return };
        if joined {
            c.raid.stuck = 0;
            go(c, Goal::Near(p.leader.unwrap_or(id), apart), 1150, tick);
        } else {
            // Cut off: after a while each looks out for himself.
            c.raid.stuck += 1;
            c.raid.going_home = c.raid.stuck > 20;
            stand(c, Act::Guard, tick);
        }
    }
}

fn lead(w: &mut World, rules: &Rules, p: &mut Party, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    if party::wrong(w, p) {
        // The town's map said there was a way. He scratches his head, looks round, and thinks again.
        (p.aim, p.hold_until, p.think_at) = (None, tick + secs(3), tick + secs(3));
        p.route.clear();
        p.way.clear();
        w.whim(id, Whim::Astray, None, out);
        if let Some(c) = w.creatures.get_mut(id) {
            stand(c, Act::Guard, tick);
        }
        return;
    }
    let slow = party::scattered(w, rules, p);
    p.waits = if slow { p.waits.saturating_add(1) } else { 0 };
    let core = party::core_of(w, p.against);
    let Some(c) = w.creatures.get_mut(id) else { return };
    if slow && p.waits < PATIENCE {
        stand(c, Act::Guard, tick);
        return;
    }
    if let (Some(_), Some(digger)) = (p.dig, p.digger) {
        go(c, Goal::Near(digger, 2 * ONE), 1000, tick);
        return;
    }
    if c.walk.state == Going::NoWay {
        c.halt();
        (p.aim, p.think_at, p.failed) = (None, tick, p.failed.saturating_add(1));
        return;
    }
    while p.route.last().is_some_and(|t| near(*t, c.tile(), 1)) {
        p.route.pop();
    }
    let (here, who) = (c.tile(), c.traveller(rules));
    if let Some(point) = p.route.last()
        && !w.links.joined(&w.map, who, here, *point)
        && let Some(end) = p.way.iter().take_while(|t| w.links.joined(&w.map, who, here, **t)).last()
    {
        // It can't be done, but he does not know it yet: on to where the way ends.
        if near(*end, here, 0) {
            p.way.clear();
            p.route.clear();
            (p.aim, p.hold_until, p.think_at) = (None, tick + secs(2), tick + secs(2));
            p.failed = p.failed.saturating_add(1);
            return stand(c, Act::Guard, tick);
        }
        return go(c, Goal::To(*end), 900, tick);
    }
    let goal = match (p.route.last(), p.aim) {
        (Some(point), _) => Goal::To(*point),
        (_, Some(aim)) if Some(aim) == core => Goal::Beside(aim),
        (_, Some(aim)) => Goal::To(aim),
        _ => return stand(c, Act::Guard, tick),
    };
    if c.walk.state == Going::There && c.walk.goal == Some(goal) {
        (p.think_at, p.failed) = (tick, 0);
    }
    go(c, goal, 900, tick);
}

/// The last steps to the core each takes alone, and strikes it even if the fight has not taken him over.
fn at_core(w: &mut World, rules: &Rules, p: &Party, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let (Some(core), Some(c)) = (party::core_of(w, p.against), w.creatures.get_mut(id)) else { return false };
    if p.aim != Some(core) || p.dig.is_some() || !near(c.tile(), core, 3) || c.walk.state == Going::NoWay {
        return false;
    }
    if near(c.tile(), core, 1) {
        if let Some(thing) = w.state(p.against).core {
            strike(w, rules, id, thing, core, out);
        }
    } else {
        go(c, Goal::Beside(core), 1000, w.tick);
    }
    true
}

/// A strange door is in the way.
fn door(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let Some(Going::Door(at)) = w.creatures.get(id).map(|c| c.walk.state) else { return false };
    if w.map[at].latch == Latch::None {
        if let Some(c) = w.creatures.get_mut(id) {
            c.halt();
        }
        return false;
    }
    let door = w.things.iter().find(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Door { .. }) && t.at.tile() == at).map(|(id, _)| id);
    match door {
        Some(thing) => strike(w, rules, id, thing, at, out),
        // A latch without a door would stop everybody for ever.
        None => w.asks.land.push(LandAsk::Latch { at, latch: Latch::None }),
    }
    true
}

fn strike(w: &mut World, rules: &Rules, id: CreatureId, thing: ThingId, at: Tile, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get_mut(id) else { return };
    let (row, here, to) = (rules.kind(c.kind), c.walk.at, at.middle());
    c.walk.look = Pos { x: to.x - here.x, y: to.y - here.y };
    c.does(Act::Dig, w.tick);
    // Half a second is about a third of the pause between two blows.
    let harm = (rules.grown(c.kind, row.harm, c.level) / 3).max(1);
    w.asks.hurt.push(Hurt { whom: Foe::Thing(thing), harm, element: Element::Physical, by: Some(id), from: None, keeper: HEROES });
    out.push(Event::Stroke { at, act: Act::Dig, who: id });
}

/// The thief's own errand: to a vault he knows of, fill the sack and be gone.
fn steal(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let (here, who) = (c.tile(), c.traveller(rules));
    let is_vault = |t: Tile| eyes::believes(w, c, t) == Rumour::Room(RoomKind::Vault);
    let reach = |t: Tile| w.links.joined(&w.map, who, here, t);
    let mut vault = c.raid.vault.filter(|t| is_vault(*t) && reach(*t) && c.walk.state != Going::NoWay);
    let looks = vault.is_none() && tick >= c.raid.think_at;
    if looks {
        vault = w.map.tiles().filter(|t| is_vault(*t) && reach(*t)).min_by_key(|t| (here.far(*t), *t));
    }
    let owner = w.room_at(here).filter(|(_, r)| r.kind == RoomKind::Vault && r.owner != HEROES && r.owner != NOBODY).map(|(_, r)| r.owner);
    let gold = owner.map_or(0, |k| w.state(k).stock.gold);
    let Some(c) = w.creatures.get_mut(id) else { return false };
    if looks {
        c.raid.think_at = tick + secs(3);
    }
    c.raid.vault = vault;
    let Some(vault) = vault else { return false };
    if owner.is_none() {
        c.raid.busy = 0;
        go(c, Goal::To(vault), 1200, tick);
        return true;
    }
    stand(c, Act::Mine, tick);
    c.raid.busy += 1;
    out.push(Event::Stroke { at: here, act: Act::Mine, who: id });
    if c.raid.busy >= FILL_SACK {
        let take = gold.min(SACK + SACK_MORE * u32::from(c.level)).min(u32::from(u16::MAX - c.raid.gold));
        c.raid.gold += take as u16;
        c.raid.busy = 0;
        // Also with an empty sack: there is nothing here for him.
        c.raid.going_home = true;
        if let Some(k) = owner {
            w.keeper(k).stock.gold -= take;
        }
    }
    true
}

/// Goes ahead to a trap near the way and takes it apart, while the others wait.
fn disarm(w: &mut World, rules: &Rules, p: &mut Party, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let (here, who) = (c.tile(), c.traveller(rules));
    let trap = |id: ThingId| w.things.get(id).filter(|t| !t.gone && matches!(t.kind, ThingKind::Trap { .. })).map(|t| t.at.tile());
    let mut job = c.raid.trap.filter(|t| trap(*t).is_some());
    let gives_up = job.is_some() && ((c.walk.state == Going::NoWay && matches!(c.walk.goal, Some(Goal::Beside(_)))) || c.raid.busy > 40);
    if gives_up {
        job = None;
    } else if job.is_none() && tick >= c.raid.think_at {
        let close = |t: &Tile| near(*t, here, 4) && w.links.joined(&w.map, who, here, *t);
        // Not those another one is busy with.
        let free = |t: &ThingId| !p.members.iter().any(|m| *m != id && w.creatures.get(*m).is_some_and(|c| c.raid.trap == Some(*t)));
        job = w
            .things
            .iter()
            .filter_map(|(nr, _)| Some((trap(nr)?, nr)))
            .filter(|(t, nr)| close(t) && free(nr))
            .min_by_key(|(t, nr)| (here.far(*t), *nr))
            .map(|(_, nr)| nr);
        if job.is_some() {
            p.hold_until = tick + secs(6);
        }
    }
    let at = job.and_then(trap);
    let Some(c) = w.creatures.get_mut(id) else { return false };
    if c.raid.trap != job {
        (c.raid.trap, c.raid.busy) = (job, 0);
    }
    if gives_up {
        c.halt();
        c.raid.think_at = tick + secs(15);
    }
    let (Some(at), Some(thing)) = (at, job) else {
        c.raid.think_at = c.raid.think_at.max(tick + secs(1));
        return false;
    };
    c.raid.busy += 1;
    if !here.touches(at) && here != at {
        go(c, Goal::Beside(at), 1300, tick);
        // Only the time at the trap counts, but the way there is not without end either.
        if c.raid.busy > TAKE_APART * 5 {
            c.raid.busy = 41;
        }
        return true;
    }
    if c.act != Act::Install {
        stand(c, Act::Install, tick);
        c.raid.busy = 0;
        let (from, to) = (c.walk.at, at.middle());
        c.walk.look = Pos { x: to.x - from.x, y: to.y - from.y };
    }
    out.push(Event::Stroke { at, act: Act::Install, who: id });
    if c.raid.busy >= TAKE_APART {
        (c.raid.trap, c.raid.busy) = (None, 0);
        c.does(Act::Cheer, tick);
        if let Some(t) = w.things.get_mut(thing) {
            t.gone = true;
        }
        p.hold_until = 0;
        out.push(Event::Tile(at));
    }
    true
}

/// On the way out: takes a friend who lies near along, by the collar.
fn rescue(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let (at, who) = (c.walk.at, c.traveller(rules));
    let lies = |f: &Creature| f.driver == Driver::Down && !f.gone && f.keeper == HEROES && f.captive.is_none();
    if let Some(friend) = c.work.drags {
        if w.creatures.get(friend).is_some_and(|f| lies(f) && f.walk.at.dist(at) < 2 * ONE) {
            return false;
        }
        if let Some(c) = w.creatures.get_mut(id) {
            c.work.drags = None;
        }
        return false;
    }
    // Loot fills his arms, the purse he came with does not.
    if c.body.share() < 30 || c.raid.gold > crate::waves::purse(rules, c) || c.walk.state == Going::NoWay {
        return false;
    }
    let dragged = |f: CreatureId| w.creatures.iter().any(|(other, o)| other != id && o.work.drags == Some(f));
    let friend = w
        .creatures
        .iter()
        .filter(|(f, o)| lies(o) && o.walk.at.dist(at) < 5 * ONE && !dragged(*f))
        .map(|(f, o)| (f, o.walk.at))
        .filter(|(_, to)| w.links.joined(&w.map, who, at.tile(), to.tile()))
        .min_by_key(|(f, to)| (at.dist2(*to), *f));
    let Some((friend, to)) = friend else { return false };
    let Some(c) = w.creatures.get_mut(id) else { return false };
    if at.dist(to) > ONE {
        go(c, Goal::To(to.tile()), 1250, tick);
        return true;
    }
    c.work.drags = Some(friend);
    w.whim(id, Whim::Rescue, Some(friend), out);
    false
}

/// To the entrance and out. Shut in, he digs; where he can't dig, hunger beats him in the end.
pub fn homeward(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let (Some(home), Some(c)) = (w.town.entrance, w.creatures.get_mut(id)) else { return };
    if near(c.tile(), home, 1) {
        let friend = c.work.drags.take();
        eyes::escape(w, id, out);
        if let Some(friend) = friend.filter(|f| w.creatures.get(*f).is_some_and(|f| f.driver == Driver::Down && !f.gone)) {
            eyes::escape(w, friend, out);
        }
        return;
    }
    unstick(c);
    if door(w, rules, id, out) {
        return;
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    let here = c.tile();
    if w.links.joined(&w.map, c.traveller(rules), here, home) {
        c.raid.dig = None;
        c.raid.stuck = if c.walk.state == Going::NoWay { c.raid.stuck.saturating_add(1) } else { 0 };
        go(c, Goal::To(home), 1250, tick);
    } else {
        c.raid.stuck = c.raid.stuck.saturating_add(1);
        let tunnels = rules.kind(c.kind).has(Trick::Tunnels);
        if c.raid.dig.is_none() && c.raid.stuck % 10 == 1 {
            c.raid.dig = dig::tunnel(&w.map, c.traveller(rules), here, home, tunnels);
        }
        if let Some(at) = c.raid.dig {
            c.raid.stuck = 1;
            if !dig::work(w, rules, id, at, out)
                && let Some(c) = w.creatures.get_mut(id)
            {
                // Two, so that he waits some seconds before he looks for another way.
                (c.raid.dig, c.raid.stuck) = (None, 2);
            }
            return;
        }
        stand(c, Act::Guard, tick);
    }
    if c.raid.stuck > SHUT_IN && c.raid.stuck.is_multiple_of(2) {
        let harm = (c.body.full / 20).max(1);
        w.asks.hurt.push(Hurt { whom: Foe::Creature(id), harm, element: Element::Magic, by: None, from: None, keeper: NOBODY });
    }
}
