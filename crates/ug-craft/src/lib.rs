//! Research, the forge, doors and traps.
//!
//! Owner: lane `craft`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

/// Orders Place, Remove, Lock and Study; work at desks and anvils; blueprints that are finished; traps that spring.
pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Whether this door or trap may be placed there now. For the preview, too.
pub fn fits(w: &World, rules: &Rules, by: Keeper, what: Device, at: Tile) -> Result<(), Why> {
    let cell = &w.map[at];
    let state = w.state(by);
    match () {
        _ if !state.knows(Goods::Device(what)) => Err(Why::NotKnown),
        _ if cell.owner != by => Err(Why::NotYours),
        _ if cell.ground != Ground::Land || cell.room.is_some() => Err(Why::NotThere),
        _ if state.stock.gold < rules.device(what).cost => Err(Why::NoGold),
        _ => Ok(()),
    }
}
