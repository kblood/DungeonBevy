//! Beaten, not dead: lies for a while, is carried to bed by its friends or to the cells by its enemies, or is gone.

use ug_contract::*;

/// Lies so long in a den or beside its Ember until it gets up, with so many hundredths of its health.
const RECOVERS: u16 = secs(8) as u16;
const GETS_UP: i32 = 40;
/// A heap of bones puts itself together once.
const BONES: u32 = secs(6);
/// Time that is left at least when somebody lets go of it on the way.
const LET_GO: u32 = secs(10);
const CORPSE: u32 = secs(120);
/// Experience for the level of the one who was beaten: for who did it, and for each friend who fought beside him.
const XP_WON: u32 = 60;
const XP_HELPED: u32 = 25;
const SEES_IT: i32 = 7 * ONE;

pub fn check(w: &mut World, rules: &Rules, id: CreatureId, by: Option<CreatureId>, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    if c.gone || c.driver == Driver::Down {
        return;
    }
    let kind = rules.kind(c.kind);
    let twin = kind.has(Trick::Splits) && !c.body.spent && c.level > 0;
    if twin && c.body.health * 2 <= c.body.full && c.body.health > 0 {
        return split(w, id);
    }
    if c.body.health > 0 {
        return;
    }
    let (at, level) = (c.walk.at, u32::from(c.level));
    learn(w, by, id, at, level);
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.give(Driver::Down);
    c.halt();
    c.body.health = 0;
    c.body.effects.clear();
    c.body.rests = 0;
    c.body.dies_at = tick + rules.base.down;
    if kind.has(Trick::OnlyRises) {
        // Nobody can carry a heap of bones: up again soon, or gone.
        c.body.dies_at = tick + BONES;
    }
    c.fight = Fight { ready: c.fight.ready, halved: c.fight.halved, ..Fight::default() };
    c.does(Act::Lie, tick);
    out.push(Event::Downed(id, at));
}
fn learn(w: &mut World, by: Option<CreatureId>, id: CreatureId, at: Pos, level: u32) {
    let Some(winner) = by.and_then(|b| w.creatures.get(b).map(|c| (b, c.keeper))) else { return };
    let helpers: Vec<CreatureId> = w
        .crowd
        .near(at, 6 * ONE)
        .map(|n| n.0)
        .filter(|n| *n != winner.0 && *n != id)
        .filter(|n| w.creatures.get(*n).is_some_and(|c| c.keeper == winner.1 && matches!(c.driver, Driver::Fight | Driver::Player)))
        .collect();
    w.asks.mood.push((winner.0, Mood::WonFight));
    w.asks.mood.push((winner.0, Mood::Learned((XP_WON * level) as u16)));
    w.asks.mood.extend(helpers.into_iter().map(|h| (h, Mood::Learned((XP_HELPED * level) as u16))));
}

/// One becomes two, each with half of what it could take. The second one is made by `ug-life`; it gets its half in [`twins`].
fn split(w: &mut World, id: CreatureId) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.body.spent = true;
    c.body.full = (c.body.full / 2).max(1);
    c.body.health = c.body.health.min(c.body.full);
    c.fight.halved = tick;
    let ask = Arrive { kind: c.kind, level: c.level, keeper: c.keeper, at: c.walk.at.tile() };
    w.asks.arrive.push(ask);
}
/// A blob that has just come beside one that has just split is its other half.
fn twins(w: &mut World, rules: &Rules) {
    const LATELY: u32 = 4;
    let tick = w.tick;
    let halves: Vec<(CreatureId, Creature)> = w
        .creatures
        .iter()
        .filter(|(_, c)| c.fight.halved > 0 && c.fight.halved + LATELY >= tick && rules.kind(c.kind).has(Trick::Splits))
        .map(|(id, c)| (id, c.clone()))
        .collect();
    for (id, half) in halves {
        let new = w
            .creatures
            .iter_mut()
            .filter(|(n, c)| *n > id && c.kind == half.kind && c.keeper == half.keeper && !c.body.spent && c.fight.halved == 0)
            .find(|(_, c)| c.body.health == c.body.full && c.walk.at.dist(half.walk.at) < 2 * ONE && c.act_since + LATELY >= tick);
        if let Some((_, c)) = new {
            (c.body.spent, c.body.full, c.body.health) = (true, half.body.full, half.body.health.max(1));
            if let Some(h) = w.creatures.get_mut(id) {
                h.fight.halved = 1;
            }
        }
    }
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    twins(w, rules);
    let tick = w.tick;
    let lying: Vec<CreatureId> = w.creatures.iter().filter(|(_, c)| c.driver == Driver::Down && !c.gone).map(|c| c.0).collect();
    if !lying.is_empty() {
        let dragged: Vec<CreatureId> = w.creatures.iter().filter(|(_, c)| c.about()).filter_map(|(_, c)| c.work.drags).collect();
        for id in lying {
            lies(w, rules, id, dragged.contains(&id), out);
        }
    }
    if tick.is_multiple_of(HZ) {
        for (_, t) in w.things.iter_mut() {
            t.gone |= matches!(t.kind, ThingKind::Corpse { .. }) && t.since + CORPSE < tick;
        }
    }
}
fn lies(w: &mut World, rules: &Rules, id: CreatureId, dragged: bool, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let (at, keeper) = (c.walk.at, c.keeper);
    let kind = rules.kind(c.kind);
    // Its own bed, any den of its keeper, or the ring round the Ember.
    let bed = c.life.bed == Some(at.tile())
        || w.room_at(at.tile()).is_some_and(|(_, r)| r.owner == keeper && matches!(r.kind, RoomKind::Den | RoomKind::Core));
    let Some(c) = w.creatures.get_mut(id) else { return };
    if dragged {
        c.body.rests = 0;
        c.body.dies_at = c.body.dies_at.max(tick + LET_GO);
        return;
    }
    if bed {
        c.body.rests += 1;
        c.body.dies_at = c.body.dies_at.max(tick + HZ);
        if c.body.rests >= RECOVERS {
            up(w, rules, id, GETS_UP);
        }
        return;
    }
    if tick < c.body.dies_at {
        return;
    }
    if kind.has(Trick::OnlyRises) && !c.body.spent {
        c.body.spent = true;
        return up(w, rules, id, 50);
    }
    c.gone = true;
    let (of, level) = (c.kind, c.level);
    out.push(Event::Died { who: id, kind: of, keeper, at });
    if !kind.has(Trick::NeedsNothing) {
        w.add_thing(ThingKind::Corpse { of, level }, at, keeper);
    }
    let friends: Vec<CreatureId> = w
        .crowd
        .near(at, SEES_IT)
        .map(|n| n.0)
        .filter(|n| w.creatures.get(*n).is_some_and(|c| c.keeper == keeper && !rules.kind(c.kind).worker))
        .collect();
    w.asks.mood.extend(friends.into_iter().map(|f| (f, Mood::SawDeath)));
}
fn up(w: &mut World, rules: &Rules, id: CreatureId, share: i32) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.body.health = (c.body.full * share / 100).max(1);
    (c.body.rests, c.body.dies_at) = (0, 0);
    let home = c.home(rules);
    c.give(home);
    // Time for the clip before anything else begins.
    c.fight.pause_until = tick + HZ;
    c.fight.look_at = tick + HZ;
    c.does(Act::Rise, tick);
}

/// Whether anybody still stands on the field for a side; for tests.
#[cfg(test)]
pub fn standing(w: &World, rules: &Rules, side: Keeper) -> usize {
    crate::field::Field::of(w, rules).rows.iter().filter(|f| f.keeper == side && !f.worker).count()
}
