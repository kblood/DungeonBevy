//! Rooms, gold, wages, meals and who comes through the gate.
//!
//! Owner: lane `rooms`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

/// Orders Build, Sell and Refuse.
pub fn orders(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// Finds rooms again where tiles changed ([`World::changed`]); wages, meals, guests; counts [`Stock`].
pub fn settle(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = (w, rules, out);
}

/// The tiles of the rectangle on which this room can be built now, and what they cost. For the preview, too.
pub fn plan(w: &World, rules: &Rules, by: Keeper, room: RoomKind, from: Tile, to: Tile) -> (Vec<Tile>, u32) {
    let (x0, x1, y0, y1) = (from.x.min(to.x), from.x.max(to.x), from.y.min(to.y), from.y.max(to.y));
    let free = |t: &Tile| {
        w.map.at(t.x.into(), t.y.into()).is_some_and(|t| {
            let cell = &w.map[t];
            cell.ground == Ground::Land && cell.owner == by && cell.room.is_none() && cell.latch == Latch::None
        })
    };
    let tiles: Vec<Tile> = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| Tile::new(x, y))).filter(free).collect();
    let cost = tiles.len() as u32 * rules.room(room).cost;
    (tiles, cost)
}
