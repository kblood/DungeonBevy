//! Rooms, gold, wages, meals and who comes through the gate.
//!
//! Owner: lane `rooms`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod found;
mod guests;
mod layout;
mod money;
mod order;
mod stores;
#[cfg(test)]
mod tests;

pub use guests::drawn;
pub use money::wage;
pub use order::plan;

use ug_contract::*;

/// Orders Build, Sell and Refuse.
pub fn orders(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    order::step(w, rules, out);
}

/// Finds rooms again where tiles changed ([`World::changed`]); wages, meals, guests; counts [`Stock`].
pub fn settle(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.tick == 1 {
        // A level may bring rooms that nobody has measured or furnished yet.
        let all: Vec<Tile> = w.map.tiles().filter(|t| w.map[*t].room.is_some()).collect();
        found::again(w, rules, &all, None, out);
    }
    if !w.changed.is_empty() {
        let changed = std::mem::take(&mut w.changed);
        found::again(w, rules, &changed, None, out);
        w.changed = changed;
    }
    guests::owners(w, out);
    for k in (0..HEROES.0).map(Keeper) {
        if !w.state(k).plays {
            continue;
        }
        if w.turn_of(u32::from(k.0) * 5, HZ) {
            stores::count(w, rules, k, out);
            stores::bury(w, rules, k);
        }
        money::payday(w, rules, k, out);
        guests::come(w, rules, k, out);
    }
    money::pay(w, out);
    stores::grow(w, rules);
    if w.turn_of(3, HZ) {
        webs(w, rules);
    }
}

/// Hundredths of speed on a strange web, and how long it clings: a little longer than until the next look.
const WEB_SPEED: i32 = 45;
const WEB_CLINGS: u32 = HZ + HZ / 4;

/// Once a second: the floor of a web nest holds the feet of its owner's enemies. Weavers know where to step.
fn webs(w: &mut World, rules: &Rules) {
    let caught = |c: &Creature| {
        let kind = rules.kind(c.kind);
        let nest = |r: &Room| r.kind == RoomKind::WebNest && w.foes(r.owner, c.keeper) && w.state(r.owner).plays;
        c.about() && !kind.flies && kind.likes != Some(RoomKind::WebNest) && w.room_at(c.tile()).is_some_and(|(_, r)| nest(r))
    };
    let all: Vec<CreatureId> = w.creatures.iter().filter(|(_, c)| caught(c)).map(|(id, _)| id).collect();
    let slow = |whom| Afflict { whom, status: Status::Slow, ticks: WEB_CLINGS, power: WEB_SPEED, by: None };
    w.asks.afflict.extend(all.into_iter().map(slow));
}

/// Those who live with a keeper, down or not; no workers, no captives.
fn household<'a>(w: &'a World, rules: &'a Rules, k: Keeper) -> impl Iterator<Item = (CreatureId, &'a Creature)> {
    w.creatures.iter().filter(move |(_, c)| c.keeper == k && !c.gone && c.captive.is_none() && !rules.kind(c.kind).worker)
}

/// Sends news at most once a minute.
fn say(w: &mut World, k: Keeper, at: Tile, news: News, out: &mut Vec<Event>) {
    say_after(w, k, at, news, secs(60), out);
}
fn say_after(w: &mut World, k: Keeper, at: Tile, news: News, pause: u32, out: &mut Vec<Event>) {
    let tick = w.tick;
    let said = &mut w.keeper(k).stock.said;
    if said.get(&news).is_none_or(|t| tick >= t + pause) {
        said.insert(news, tick);
        out.push(Event::Alarm(k, at, news));
    }
}
