//! The computer keeper: reads what a player could see and sends orders with [`World::send`]. Writes [`KeeperState::computer`].
//!
//! Owner: lane `rival`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}
