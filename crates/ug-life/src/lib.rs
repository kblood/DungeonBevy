//! Needs, moods and plans. Answers [`Asks::arrive`] and [`Asks::mood`]. Writes `Creature::life`; drives [`Driver::Life`].
//!
//! `mood` answers the asks, `needs` runs once a second for each creature, `think` chooses a plan every one to two seconds,
//! `plans` begins and ends it, `doing` carries it out, `places` finds where. Each plan has a last tick; whatever fails is barred for a while.
//!
//! Owner: lane `life`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod doing;
mod mood;
mod needs;
mod places;
mod plans;
mod think;
mod whims;

#[cfg(test)]
mod tests;

use places::Book;
use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for new in std::mem::take(&mut w.asks.arrive) {
        if usize::from(new.kind.0) >= rules.kinds.len() || usize::from(new.keeper.0) >= OWNERS {
            continue;
        }
        // The earth may have come down there since it was called.
        let at = if w.map[new.at].ground.open() { new.at } else { w.map.around(new.at).find(|t| w.map[*t].ground.open()).unwrap_or(new.at) };
        let id = w.add_creature(rules, Arrive { at, ..new });
        whims::risen(w, rules, id, out);
        if new.keeper != HEROES {
            out.push(Event::Came(id, new.keeper));
        }
    }
    for (id, what) in std::mem::take(&mut w.asks.mood) {
        mood::answer(w, rules, id, what, out);
    }
    let mut book = Book::default();
    for id in w.creatures.ids() {
        let second = w.turn_of(id.0, HZ);
        let Some(c) = w.creatures.get_mut(id) else { continue };
        // Those who belong to nobody sleep until `ug-level` wakes them.
        if c.gone || c.keeper == NOBODY {
            continue;
        }
        let home = c.home(rules);
        if c.driver == Driver::Life && home != Driver::Life {
            c.give(home);
        }
        if c.driver != Driver::Life {
            plans::forget(c, w.tick);
        }
        if home != Driver::Life {
            continue;
        }
        if second && !matches!(c.driver, Driver::Captive | Driver::Hand) {
            needs::second(w, rules, id);
        }
        plans::drive(w, rules, &mut book, id, second, out);
        if second {
            whims::tend(w, rules, &mut book, id, out);
        }
    }
    whims::alarm(w, rules, out);
    needs::news(w, out);
}

/// Has hunger, sleep, wage and a mood of its own.
fn feels(kind: &KindRow, keeper: Keeper) -> bool {
    !kind.worker && !kind.has(Trick::NeedsNothing) && keeper < HEROES
}
