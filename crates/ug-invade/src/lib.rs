//! Waves of heroes and what the town knows. Writes [`World::town`] and `Creature::raid`; drives [`Driver::Raid`].
//!
//! Owner: lane `invade`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
