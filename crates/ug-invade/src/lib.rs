//! Waves of heroes and what the town knows. Writes [`World::town`] and `Creature::raid`; drives [`Driver::Raid`].
//!
//! Owner: lane `invade`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod dig;
mod eyes;
mod hero;
mod party;
#[cfg(test)]
mod tests;
mod waves;

use ug_contract::*;
pub use waves::next;

/// Ticks between two thoughts of a hero.
const THINK: u32 = 10;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.town.known.len() != w.map.cells.len() {
        w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    }
    waves::come(w, rules, out);
    drop_gold(w);
    waves::adopt(w, rules);
    eyes::look(w, rules);
    let mut parties = std::mem::take(&mut w.town.parties);
    for p in &mut parties {
        party::step(w, rules, p, out);
    }
    parties.retain(|p| !party::over(w, p));
    w.town.parties = parties;
    loners(w, rules, out);
}

/// Those who broke out of the cells, and others without a party who only want home.
fn loners(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let alone = |id: CreatureId, c: &Creature| {
        c.keeper == HEROES
            && !c.gone
            && c.raid.going_home
            && c.driver == Driver::Raid
            && w.turn_of(id.0, THINK)
            && !w.town.parties.iter().any(|p| p.members.contains(&id))
    };
    let ids: Vec<CreatureId> = w.creatures.iter().filter(|(id, c)| alone(*id, c)).map(|(id, _)| id).collect();
    for id in ids {
        hero::homeward(w, rules, id, out);
    }
}

/// Whoever is beaten lets go of what he has stolen.
fn drop_gold(w: &mut World) {
    let mut lost = Vec::new();
    for (_, c) in w.creatures.iter_mut() {
        if c.keeper == HEROES && c.driver != Driver::Raid {
            // Needs both hands.
            c.work.drags = None;
        }
        if c.raid.gold > 0 && matches!(c.driver, Driver::Down | Driver::Captive) {
            lost.push((std::mem::take(&mut c.raid.gold), c.walk.at));
        }
    }
    for (gold, at) in lost {
        w.add_thing(ThingKind::Gold(gold), at, NOBODY);
    }
}
