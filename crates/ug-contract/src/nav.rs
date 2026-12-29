//! Who can go where. One search serves both "the way to that tile" (A*) and "the nearest tile where ..." (Dijkstra).

use crate::*;
use serde::{Deserialize, Serialize};
use std::{cell::Cell as Slot, cmp::Reverse, collections::BinaryHeap};

/// Who walks. Two travellers with the same values can go to the same places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traveller {
    pub keeper: Keeper,
    /// Lava does nothing to it, or it flies.
    pub fireproof: bool,
    /// Goes to fight: ways lead through strange doors, which it breaks down.
    pub breaks: bool,
}
const LAYERS: usize = (OWNERS + 1) * 2;
impl Traveller {
    fn layer(self) -> usize {
        let row = if self.breaks { OWNERS } else { usize::from(self.keeper.0) };
        row * 2 + usize::from(self.fireproof)
    }
    fn of(layer: usize) -> Traveller {
        Traveller { keeper: Keeper((layer / 2) as u8), fireproof: layer % 2 == 1, breaks: layer / 2 == OWNERS }
    }
}

/// What a tile costs on top of the 10 or 14 of the step; `None` where this traveller can't go.
pub fn price(cell: &Cell, who: Traveller, mates: Keepers) -> Option<u32> {
    let ground = match cell.ground {
        Ground::Land | Ground::Bridge | Ground::Path => 0,
        Ground::Water => 5,
        Ground::Lava if who.fireproof => 0,
        _ => return None,
    };
    match cell.latch {
        Latch::None => Some(ground),
        Latch::Shut if mates.has(cell.owner) => Some(ground),
        _ if who.breaks => Some(ground + 200),
        _ => None,
    }
}

/// Every tile one can step to. Never cuts a corner.
fn steps(map: &Map, who: Traveller, from: Tile, mut visit: impl FnMut(Tile, u32)) {
    let mates = map.mates_of(who.keeper);
    let open = |dx: i32, dy: i32| {
        let t = map.at(i32::from(from.x) + dx, i32::from(from.y) + dy)?;
        Some((t, price(&map[t], who, mates)?))
    };
    let side = [open(0, -1), open(1, 0), open(0, 1), open(-1, 0)];
    for (t, more) in side.into_iter().flatten() {
        visit(t, 10 + more);
    }
    for (a, b, dx, dy) in [(0, 1, 1, -1), (1, 2, 1, 1), (2, 3, -1, 1), (3, 0, -1, -1)] {
        if side[a].is_some()
            && side[b].is_some()
            && let Some((t, more)) = open(dx, dy)
        {
            visit(t, 14 + more);
        }
    }
}

#[derive(Default)]
struct Scratch {
    round: u32,
    seen: Vec<u32>,
    cost: Vec<u32>,
    from: Vec<u32>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
}
thread_local! {
    static SCRATCH: Slot<Scratch> = Slot::default();
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    /// From the start, which is the first, to the end.
    pub tiles: Vec<Tile>,
    pub cost: u32,
}

/// Visits tiles from the nearest on, until `done(tile, cost)` says yes or `limit` is reached.
/// `guess` must never say more than the true rest: `|t| t.far(goal)`, or `|_| 0` to find the nearest of many.
pub fn search(
    map: &Map,
    who: Traveller,
    start: Tile,
    limit: u32,
    guess: impl Fn(Tile) -> u32,
    mut done: impl FnMut(Tile, u32) -> bool,
) -> Option<Way> {
    let mut s = SCRATCH.take();
    if s.seen.len() != map.cells.len() || s.round == u32::MAX {
        let none = vec![0; map.cells.len()];
        s = Scratch { round: 0, seen: none.clone(), cost: none.clone(), from: none, heap: BinaryHeap::new() };
    }
    s.round += 1;
    s.heap.clear();
    let first = map.nr(start);
    (s.seen[first], s.cost[first], s.from[first]) = (s.round, 0, first as u32);
    s.heap.push(Reverse((guess(start), first as u32)));
    let mut found = None;
    while let Some(Reverse((total, nr))) = s.heap.pop() {
        let (here, cost) = (map.tile(nr as usize), s.cost[nr as usize]);
        if total > cost + guess(here) {
            // A shorter way here was found since.
            continue;
        }
        if done(here, cost) {
            found = Some((nr as usize, cost));
            break;
        }
        steps(map, who, here, |to, more| {
            let (i, sum) = (map.nr(to), cost + more);
            if sum <= limit && (s.seen[i] != s.round || sum < s.cost[i]) {
                (s.seen[i], s.cost[i], s.from[i]) = (s.round, sum, nr);
                s.heap.push(Reverse((sum + guess(to), i as u32)));
            }
        });
    }
    let way = found.map(|(end, cost)| {
        let mut tiles = vec![map.tile(end)];
        let mut i = end;
        while i != first {
            i = s.from[i] as usize;
            tiles.push(map.tile(i));
        }
        tiles.reverse();
        Way { tiles, cost }
    });
    SCRATCH.set(s);
    way
}

/// Which places hang together, for every sort of traveller. Not saved: it follows from the map.
#[derive(Clone, Debug, Default)]
pub struct Links(Vec<Layer>);
#[derive(Clone, Debug, Default)]
struct Layer {
    fresh: bool,
    /// The part of each tile, 0 for none.
    part: Vec<u32>,
    /// Parts that have grown together point to an older one.
    root: Vec<u32>,
}
impl Layer {
    fn find(&self, map: &Map, t: Tile) -> u32 {
        let mut p = self.part[map.nr(t)];
        while self.root[p as usize] != p {
            p = self.root[p as usize];
        }
        p
    }
}
impl Links {
    /// Begins a tick: draws layers anew that something has closed. `ug-sim` calls it.
    pub fn refresh(&mut self, map: &Map) {
        self.0.resize_with(LAYERS, Layer::default);
        if self.0.iter().all(|l| l.fresh) {
            return;
        }
        // Only lava and doors of their own tell travellers apart: whoever has neither goes where another one went already.
        let lava = map.cells.iter().any(|c| c.ground == Ground::Lava);
        let sort = |i: usize| {
            let who = Traveller::of(i);
            let mates = map.mates_of(who.keeper);
            let doors = !who.breaks && map.cells.iter().any(|c| c.latch == Latch::Shut && mates.has(c.owner));
            (who.breaks, doors.then_some(who.keeper), lava && who.fireproof)
        };
        let mut drawn: Vec<((bool, Option<Keeper>, bool), usize)> = Vec::new();
        for i in 0..LAYERS {
            if self.0[i].fresh {
                continue;
            }
            let sort = sort(i);
            if let Some((_, like)) = drawn.iter().find(|d| d.0 == sort) {
                self.0[i] = self.0[*like].clone();
                continue;
            }
            drawn.push((sort, i));
            let (layer, who) = (&mut self.0[i], Traveller::of(i));
            let mates = map.mates_of(who.keeper);
            *layer = Layer { fresh: true, part: vec![0; map.cells.len()], root: vec![0] };
            for t in map.tiles() {
                if layer.part[map.nr(t)] != 0 || price(&map[t], who, mates).is_none() {
                    continue;
                }
                let part = layer.root.len() as u32;
                layer.root.push(part);
                layer.part[map.nr(t)] = part;
                let mut open = vec![t];
                while let Some(here) = open.pop() {
                    for to in map.sides(here) {
                        let n = map.nr(to);
                        if layer.part[n] == 0 && price(&map.cells[n], who, mates).is_some() {
                            layer.part[n] = part;
                            open.push(to);
                        }
                    }
                }
            }
        }
    }
    /// A tile was dug, bridged or lost its door. Cheap. Call it after the cell is changed.
    pub fn opened(&mut self, map: &Map, t: Tile) {
        for (i, layer) in self.0.iter_mut().enumerate().filter(|l| l.1.fresh) {
            let who = Traveller::of(i);
            if price(&map[t], who, map.mates_of(who.keeper)).is_none() {
                continue;
            }
            let mut mine = layer.find(map, t);
            if mine == 0 {
                mine = layer.root.len() as u32;
                layer.root.push(mine);
                layer.part[map.nr(t)] = mine;
            }
            for side in map.sides(t) {
                let other = layer.find(map, side);
                if other != 0 && other != mine {
                    let (old, new) = (mine.min(other), mine.max(other));
                    layer.root[new as usize] = old;
                    mine = old;
                }
            }
        }
    }
    /// Something was closed (a door built or locked, a bridge gone, a door's floor changed hands). Drawn anew next tick.
    pub fn closed(&mut self) {
        self.0.iter_mut().for_each(|l| l.fresh = false);
    }
    pub fn joined(&self, map: &Map, who: Traveller, a: Tile, b: Tile) -> bool {
        let Some(layer) = self.0.get(who.layer()) else { return false };
        layer.part.len() == map.cells.len() && layer.find(map, a) != 0 && layer.find(map, a) == layer.find(map, b)
    }
    /// Whether one can stand beside a tile, to dig or hit it.
    pub fn beside(&self, map: &Map, who: Traveller, from: Tile, solid: Tile) -> bool {
        map.sides(solid).any(|t| self.joined(map, who, from, t))
    }
}

/// The way to a tile; at once `None` when there is none.
pub fn way_to(map: &Map, links: &Links, who: Traveller, from: Tile, to: Tile) -> Option<Way> {
    if !links.joined(map, who, from, to) {
        return None;
    }
    search(map, who, from, u32::MAX / 2, |t| t.far(to), |t, _| t == to)
}
/// The way to the nearest side of a tile.
pub fn way_beside(map: &Map, links: &Links, who: Traveller, from: Tile, solid: Tile) -> Option<Way> {
    if !links.beside(map, who, from, solid) {
        return None;
    }
    search(map, who, from, u32::MAX / 2, |t| t.far(solid).saturating_sub(10), |t, _| t.touches(solid))
}
