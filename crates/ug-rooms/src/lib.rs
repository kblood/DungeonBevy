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
}

/// Those who live with a keeper, down or not; no workers, no captives.
fn household<'a>(w: &'a World, rules: &'a Rules, k: Keeper) -> impl Iterator<Item = (CreatureId, &'a Creature)> {
    w.creatures.iter().filter(move |(_, c)| c.keeper == k && !c.gone && c.captive.is_none() && !rules.kind(c.kind).worker)
}

/// Sends news at most once a minute.
fn say(w: &mut World, k: Keeper, at: Tile, news: News, out: &mut Vec<Event>) {
    let tick = w.tick;
    let said = &mut w.keeper(k).stock.said;
    if said.get(&news).is_none_or(|t| tick >= t + secs(60)) {
        said.insert(news, tick);
        out.push(Event::Alarm(k, at, news));
    }
}
