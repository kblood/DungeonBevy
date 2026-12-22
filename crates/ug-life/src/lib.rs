//! Needs, moods and plans. Answers [`Asks::arrive`] and [`Asks::mood`]. Writes `Creature::life`; drives [`Driver::Life`].
//!
//! Owner: lane `life`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
