//! What becomes of a captive that is where it shall be.

use crate::{
    HEAL, heal,
    places::{is_spot, ward},
};
use ug_contract::*;

/// One who is held gets a meal so often, when the larder has more than this: friends eat first.
const MEAL: u32 = secs(60);
const SPARE_MEALS: u16 = 3;
/// A meal takes away so much nerve.
const SATED: u16 = 150;
/// Hundredths of speed in the parlour when a friend of the house does the talking.
const HOST: u32 = 200;
/// How far a host may stand off, in tiles.
const HOST_NEAR: i32 = 5;
const SERVANT: &str = "boneguard";

pub fn work(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let Some(cap) = c.captive else { return };
    let at = c.tile();
    if c.spot != Some(at) {
        // Stands while it waits for a way.
        let act = if c.walk.goal.is_some() { Act::Go } else { Act::Stand };
        return c.does(act, tick);
    }
    let room = ward(w, at, cap.of);
    let talks = cap.fate == Fate::Persuade && room == Some(RoomKind::Parlour) && is_spot(w, at);
    let slow = w.turn_of(id.0, HZ);
    if cap.fate == Fate::Wither {
        if slow && more(w, id, starves_in(w, rules, id), 100) {
            return wither(w, rules, id, cap.of, out);
        }
    } else {
        if w.turn_of(id.0, HEAL)
            && let Some(body) = w.creatures.get(id).map(|c| &c.body)
        {
            let by = (body.full / 20).max(1).min(body.full - body.health);
            heal(w, id, cap.of, by);
        }
        if talks && slow {
            let speed = if host(w, rules, at, cap.of) { HOST } else { 100 };
            if more(w, id, talks_for(w, rules, id), speed) {
                return turn(w, rules, id, cap.of, out);
            }
        }
        if cap.fate == Fate::Hold && w.turn_of(id.0, MEAL) && feed(w, rules, id, cap.of) {
            return;
        }
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.act == Act::Eat && tick < c.act_since + secs(3) {
        return;
    }
    // Slowly from one to the other, each at its own time; in the parlour it can't help laughing.
    let phase = (tick / secs(1) + id.0 * 7) % 24;
    let act = match () {
        _ if talks && phase % 8 < 3 => Act::Cheer,
        _ if !talks && (c.body.share() < 40 || phase < 10) => Act::Sleep,
        _ => Act::Stand,
    };
    c.does(act, tick);
}

/// A second of work on a fate that takes `whole` ticks, at so many hundredths of speed. True when it is done.
fn more(w: &mut World, id: CreatureId, whole: u32, speed: u32) -> bool {
    let whole = whole.max(1);
    let Some(cap) = w.creatures.get_mut(id).and_then(|c| c.captive.as_mut()) else { return false };
    cap.ticks += HZ * 10 * speed;
    let points = cap.ticks / whole;
    cap.ticks %= whole;
    cap.done = (u32::from(cap.done) + points).min(1000) as u16;
    cap.done >= 1000
}

/// Twice as long at level 10 as at level 1.
fn starves_in(w: &World, rules: &Rules, id: CreatureId) -> u32 {
    let level = w.creatures.get(id).map_or(1, |c| u32::from(c.level.clamp(1, 10)));
    rules.base.wither * (8 + level) / 9
}

fn talks_for(w: &World, rules: &Rules, id: CreatureId) -> u32 {
    let Some(c) = w.creatures.get(id) else { return 1 };
    let proud = if rules.kind(c.kind).has(Trick::Unique) { 3 } else { 1 };
    rules.base.persuade * (4 + u32::from(c.level)) / 4 * proud
}

fn host(w: &World, rules: &Rules, at: Tile, of: Keeper) -> bool {
    let room = w.map[at].room;
    let talks = |c: &Creature| c.keeper == of && c.about() && !rules.kind(c.kind).worker && w.map[c.tile()].room == room;
    w.crowd.near(at.middle(), HOST_NEAR * ONE).any(|(id, _)| w.creatures.get(id).is_some_and(talks))
}

fn feed(w: &mut World, rules: &Rules, id: CreatureId, of: Keeper) -> bool {
    let tick = w.tick;
    let needs = w.creatures.get(id).is_some_and(|c| !rules.kind(c.kind).has(Trick::NeedsNothing));
    if !needs || w.state(of).stock.meals <= SPARE_MEALS {
        return false;
    }
    let Some((_, meal)) = w.things.iter_mut().find(|(_, t)| !t.gone && t.owner == of && t.kind == ThingKind::Food) else { return false };
    meal.gone = true;
    let Some(c) = w.creatures.get_mut(id) else { return false };
    if let Some(cap) = c.captive.as_mut() {
        cap.nerve = cap.nerve.saturating_sub(SATED);
    }
    c.does(Act::Eat, tick);
    true
}

fn wither(w: &mut World, rules: &Rules, id: CreatureId, of: Keeper, out: &mut Vec<Event>) {
    // Bones need no bed and no gate, so they do not wait for a free place among the living: they have a limit of their own.
    let risen = |k: KindId| rules.kind(k).has(Trick::OnlyRises);
    let mine = w.creatures.iter().filter(|(_, c)| !c.gone && c.keeper == of && risen(c.kind)).count();
    let coming = w.asks.arrive.iter().filter(|a| a.keeper == of && risen(a.kind)).count();
    let servant = rules.find(SERVANT).filter(|_| mine + coming < usize::from(rules.base.most_creatures.div_ceil(2)));
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.gone = true;
    let (kind, at, level) = (c.kind, c.walk.at, (c.level / 2).max(1));
    out.push(Event::Withered { who: id, kind, at, rises: servant.is_some() });
    if let Some(kind) = servant {
        w.asks.arrive.push(Arrive { kind, level, keeper: of, at: at.tile() });
    }
    let jail = &mut w.keeper(of).jail;
    jail.withered = jail.withered.saturating_add(1);
}

fn turn(w: &mut World, rules: &Rules, id: CreatureId, of: Keeper, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.keeper = of;
    c.captive = None;
    c.raid = Raider::default();
    c.work = Work::default();
    c.life = Life { mood: 500, xp: c.life.xp, ..Life::default() };
    // Its old foes are its friends now.
    c.fight = Fight::default();
    let home = c.home(rules);
    c.give(home);
    c.does(Act::Stand, tick);
    let jail = &mut w.keeper(of).jail;
    jail.turned = jail.turned.saturating_add(1);
    out.push(Event::Turned(id, of));
}
