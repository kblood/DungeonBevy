//! What workers do: dig, mine, claim, fortify, haul, set up, drag. Writes `Creature::work`; drives [`Driver::Work`].
//!
//! Owner: lane `work`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
