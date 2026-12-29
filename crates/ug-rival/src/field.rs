//! How dear it is to get from the core to every tile, by walking and digging. One search a thought answers all questions of the kind
//! "where is the nearest" and "which tiles must go".

use std::{cmp::Reverse, collections::BinaryHeap};
use ug_contract::*;

const NEVER: u32 = u32::MAX;

pub struct Field {
    cost: Vec<u32>,
    from: Vec<u32>,
}

/// What a tile costs, in tenths of a dug tile, and whether one gets on from there. Unseen ground is taken for earth.
fn price(cell: &Cell, me: Keeper, mates: Keepers) -> Option<(u32, bool)> {
    let marked = if cell.marked.has(me) { 2 } else { 0 };
    if !cell.seen.has(me) {
        return Some((14 - marked, true));
    }
    let on = |n: u32| Some((n, true));
    match cell.ground {
        // A friend's shut door is walked through; his locked one is as shut as a foe's.
        _ if cell.latch != Latch::None && cell.owner != me && !(cell.latch == Latch::Shut && mates.has(cell.owner)) => on(60),
        Ground::Path | Ground::Land | Ground::Bridge => on(2),
        Ground::Water => on(5),
        Ground::Earth => on(10 - marked),
        // Mining it empty takes a while, but pays.
        Ground::Gold => on(34),
        Ground::Gems => Some((10, false)),
        Ground::Wall if cell.owner == me => on(70),
        // Another's strong wall can't be marked.
        Ground::Wall | Ground::Lava | Ground::Rock => None,
    }
}

impl Field {
    pub fn new(w: &World, me: Keeper, start: Tile, bad: &[(Tile, u32)]) -> Field {
        let map = &w.map;
        let mates = map.mates_of(me);
        let mut f = Field { cost: vec![NEVER; map.cells.len()], from: vec![0; map.cells.len()] };
        let first = map.nr(start);
        f.cost[first] = 0;
        f.from[first] = first as u32;
        let mut heap = BinaryHeap::from([Reverse((0, first as u32))]);
        while let Some(Reverse((sum, nr))) = heap.pop() {
            if sum > f.cost[nr as usize] {
                continue;
            }
            for t in map.sides(map.tile(nr as usize)) {
                // The rim is rock on every map.
                if t.x == 0 || t.y == 0 || t.x + 1 == map.w || t.y + 1 == map.h {
                    continue;
                }
                let Some((more, on)) = price(&map[t], me, mates) else { continue };
                let (i, sum) = (map.nr(t), sum + more);
                if sum < f.cost[i] && !(map.cells[i].ground.diggable() && bad.iter().any(|b| b.0 == t)) {
                    (f.cost[i], f.from[i]) = (sum, nr);
                    if on {
                        heap.push(Reverse((sum, i as u32)));
                    }
                }
            }
        }
        f
    }
    pub fn to(&self, map: &Map, t: Tile) -> Option<u32> {
        self.cost.get(map.nr(t)).copied().filter(|c| *c != NEVER)
    }
    /// From the core, which is the first, to the tile. Empty when there is no way.
    pub fn way(&self, map: &Map, to: Tile) -> Vec<Tile> {
        let mut i = map.nr(to);
        if self.cost.get(i).is_none_or(|c| *c == NEVER) {
            return Vec::new();
        }
        let mut out = vec![map.tile(i)];
        while self.from[i] as usize != i {
            i = self.from[i] as usize;
            out.push(map.tile(i));
        }
        out.reverse();
        out
    }
}

pub fn can_dig(cell: &Cell, me: Keeper) -> bool {
    !cell.seen.has(me) || markable(cell, me)
}
/// The same answer as the order gets from `ug-land`.
pub fn markable(cell: &Cell, me: Keeper) -> bool {
    cell.seen.has(me) && cell.ground.diggable() && (cell.ground != Ground::Wall || cell.owner == me)
}

/// Marks what is in the way to a tile, at most `most` tiles at a time, up to where the dark begins: digging shows more.
/// True when there is a way at all.
pub fn carve(w: &mut World, me: Keeper, field: &Field, to: Tile, most: usize) -> bool {
    let way = field.way(&w.map, to);
    let solid = way.iter().take_while(|t| w.map[**t].seen.has(me)).filter(|t| markable(&w.map[**t], me)).take(most);
    let new: Vec<Tile> = solid.filter(|t| !w.map[**t].marked.has(me)).copied().collect();
    for t in new {
        w.send(me, Order::Mark { from: t, to: t, on: true });
    }
    !way.is_empty()
}
