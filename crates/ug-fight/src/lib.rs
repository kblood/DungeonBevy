//! Foes, blows, shots, clouds, status effects, being down and dying. Answers [`Asks::hurt`] and [`Asks::afflict`].
//!
//! Owner: lane `fight`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
