//! Captives. Answers [`Order::Judge`] and [`Order::CellRule`]. Writes `Creature::captive`, `KeeperState::jail`; drives [`Driver::Captive`].
//!
//! Owner: lane `cells`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
