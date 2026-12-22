//! The map: marks, digging, claiming, walls, sight. And how creatures walk.
//!
//! Owner: lane `land`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

/// Orders [`Order::Mark`].
pub fn orders(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Moves everybody who has a goal and is on its feet, and all with a hand or a player on them stay as they are.
pub fn walk(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Answers [`Asks::land`], lets everybody see, fills [`World::changed`] and sends [`Event::Tile`].
pub fn settle(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Whether `by` may mark this tile, as far as he knows. For the preview under the mouse, too.
pub fn markable(w: &World, by: Keeper, t: Tile) -> bool {
    let cell = &w.map[t];
    !cell.seen.has(by) || cell.ground.diggable() && (cell.ground != Ground::Wall || cell.owner == by)
}
