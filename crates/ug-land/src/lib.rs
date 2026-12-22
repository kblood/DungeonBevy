//! The map: marks, digging, claiming, walls, sight. And how creatures walk.
//!
//! Owner: lane `land`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod sight;
mod soil;
mod steer;
#[cfg(test)]
mod tests;
mod walk;
mod way;

pub use soil::{claimable, fortifiable};
pub use steer::sees;
use ug_contract::*;

/// Orders [`Order::Mark`].
pub fn orders(w: &mut World, _rules: &Rules, out: &mut Vec<Event>) {
    for (by, order) in w.orders() {
        let Order::Mark { from, to, on } = order else { continue };
        if usize::from(by.0) >= OWNERS || w.map.cells.is_empty() {
            continue;
        }
        let (left, right) = (from.x.min(to.x), from.x.max(to.x).min(w.map.w - 1));
        let (top, bottom) = (from.y.min(to.y), from.y.max(to.y).min(w.map.h - 1));
        let mut any = false;
        for y in top..=bottom {
            for x in left..=right {
                let t = Tile { x, y };
                if on && !can_mark(w, by, t) {
                    continue;
                }
                any = true;
                if w.map[t].marked.has(by) != on {
                    w.map[t].marked.set(by, on);
                    w.changed.push(t);
                    out.push(Event::Tile(t));
                }
            }
        }
        if on && !any {
            out.push(Event::Refused(by, Why::NotThere));
        }
    }
}

/// Moves everybody who has a goal and is on its feet, and all with a hand or a player on them stay as they are.
pub fn walk(w: &mut World, rules: &Rules, _out: &mut Vec<Event>) {
    walk::all(w, rules);
}

/// Answers [`Asks::land`], lets everybody see, fills [`World::changed`] and sends [`Event::Tile`].
pub fn settle(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    w.changed.clear();
    for ask in std::mem::take(&mut w.asks.land) {
        soil::answer(w, rules, ask, out);
    }
    sight::look(w, rules);
    w.changed.sort_unstable();
    w.changed.dedup();
    out.extend(w.changed.iter().map(|t| Event::Tile(*t)));
}

/// Whether an order to dig this tile is obeyed: he has seen it, it can be dug, and it is not another's strong wall.
pub fn can_mark(w: &World, by: Keeper, t: Tile) -> bool {
    let Some(t) = w.map.at(i32::from(t.x), i32::from(t.y)) else { return false };
    let cell = &w.map[t];
    cell.seen.has(by) && cell.ground.diggable() && (cell.ground != Ground::Wall || cell.owner == by)
}

/// Whether `by` may mark this tile, as far as he knows. For the preview under the mouse, too: the same answer as the order gets.
pub fn markable(w: &World, by: Keeper, t: Tile) -> bool {
    can_mark(w, by, t)
}
