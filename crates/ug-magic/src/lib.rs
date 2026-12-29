//! Mana, spells, the hand, the flag, and looking through a creature's eyes.
//!
//! Owner: lane `magic`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod eyes;
mod hand;
mod spells;
#[cfg(test)]
mod tests;

pub use hand::{may_drop, may_pick};
pub use spells::{can, worker_price};
use ug_contract::*;

/// Tenths of mana that one creature at prayer makes each second.
const PRAYER: u32 = 5;

/// Orders PickUp to Steer. Writes hands, flags and mana; moves the creature a player steers.
pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.tick.is_multiple_of(HZ) {
        mana(w, rules);
    }
    eyes::begin(w);
    for (by, person, order) in w.signed() {
        if usize::from(by.0) >= w.keepers.len() || by == HEROES || by == NOBODY || person >= PERSONS {
            continue;
        }
        // All below knows one hand and one pair of eyes: for this order they are this person's.
        w.keeper(by).magic.swap(person);
        let answer = match order {
            Order::PickUp { creature } => hand::pick_up(w, rules, by, creature, out),
            Order::PickGold { thing } => hand::pick_gold(w, by, thing),
            Order::Drop { at, all } => hand::drop(w, by, at, all, out),
            Order::Scold { creature } => hand::scold(w, by, creature, out),
            Order::Cast { spell, at, whom } => spells::cast(w, rules, by, spell, at, whom, out),
            Order::Flag { at } => flag(w, by, at),
            Order::Release => {
                eyes::release(w, rules, by);
                Ok(())
            }
            Order::Steer(steer) => {
                eyes::steer(w, by, steer);
                Ok(())
            }
            _ => Ok(()),
        };
        w.keeper(by).magic.swap(person);
        if let Err(why) = answer {
            out.push(Event::Refused(by, person, why));
        }
    }
    hand::keep(w, rules, out);
    eyes::go(w, rules);
}

/// Does this for the grip of each person of each dungeon, which lies in the plain fields of [`Magic`] meanwhile.
fn for_each_grip(w: &mut World, mut what: impl FnMut(&mut World, Keeper)) {
    for by in (0..w.keepers.len()).map(|k| Keeper(k as u8)) {
        for person in 0..w.state(by).magic.persons() {
            w.keeper(by).magic.swap(person);
            what(w, by);
            w.keeper(by).magic.swap(person);
        }
    }
}

/// Whether this spell may be cast there now. The same as [`can`].
pub fn allowed(w: &World, rules: &Rules, by: Keeper, spell: SpellKind, at: Tile, whom: Option<CreatureId>) -> Result<(), Why> {
    can(w, rules, by, spell, at, whom)
}

fn mana(w: &mut World, rules: &Rules) {
    let mut prayers = [0; OWNERS];
    for (_, c) in w.creatures.iter().filter(|(_, c)| c.act == Act::Pray && c.about()) {
        if let Some(n) = prayers.get_mut(usize::from(c.keeper.0)) {
            *n += 1;
        }
    }
    let base = &rules.base;
    let most = u32::from(base.most_mana);
    for (state, prayers) in w.keepers.iter_mut().zip(prayers).filter(|(s, _)| s.plays) {
        let more = u32::from(base.mana) + u32::from(base.mana_land) * state.stock.territory / 25 + PRAYER * prayers;
        // A level may give more than fits; that is not taken away.
        if state.magic.mana < most {
            state.magic.mana = (state.magic.mana + more).min(most);
        }
    }
}

fn flag(w: &mut World, by: Keeper, at: Option<Tile>) -> Result<(), Why> {
    if at.is_some_and(|t| !sees(w, by, t) || !w.map[t].ground.open() || w.map[t].ground == Ground::Lava) {
        return Err(Why::NotThere);
    }
    w.keeper(by).magic.flag = at;
    Ok(())
}

/// On the map, and seen by this keeper. Ask this before `w.map[t]`: orders may hold any numbers.
fn sees(w: &World, by: Keeper, t: Tile) -> bool {
    t.x < w.map.w && t.y < w.map.h && w.map[t].seen.has(by)
}

/// Takes a creature out of whatever it was busy with, so that its driver decides anew at once.
fn forget(c: &mut Creature, tick: u32) {
    c.life.plan = Plan::Idle;
    c.life.plan_since = tick;
    c.life.think_at = tick;
    c.work.task = None;
    c.work.drags = None;
    c.work.think_at = tick;
    c.fight.foe = None;
}
