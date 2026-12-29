//! The small part of walking: straight lines over open floor, room for each other, and not into walls.

use ug_contract::*;

/// How far one looks ahead for a short cut, in parts.
pub const AHEAD: i32 = 6 * ONE;
/// Distance of the points looked at on a line.
const GRAIN: i32 = ONE / 4;
/// Nobody needs more than this from the middle to a wall, or he would not fit a corridor.
const WIDEST: i32 = 360;
/// Parts a tick by which bodies that stand are pushed.
const NUDGE: i32 = 14;

pub fn tile_at(map: &Map, p: Pos) -> Option<Tile> {
    if p.x < 0 || p.y < 0 { None } else { map.at(p.x / ONE, p.y / ONE) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    Free,
    Door,
    No,
}
/// Ways of fighters lead through strange doors, but only ghosts really go through them.
pub fn pass(cell: &Cell, who: Traveller, ghost: bool, mates: Keepers) -> Pass {
    if price(cell, Traveller { breaks: ghost, ..who }, mates).is_some() {
        Pass::Free
    } else if who.breaks && price(cell, who, mates).is_some() {
        Pass::Door
    } else {
        Pass::No
    }
}

/// How much of a body is kept from walls.
pub fn wide(radius: i32) -> i32 {
    radius.clamp(120, WIDEST)
}

fn between(a: Pos, b: Pos, i: i32, n: i32) -> Pos {
    Pos { x: a.x + (b.x - a.x) * i / n, y: a.y + (b.y - a.y) * i / n }
}

/// Whether one can see from one place to another: no walls and no doors between them.
pub fn sees(map: &Map, a: Pos, b: Pos) -> bool {
    let n = a.dist(b) / GRAIN + 1;
    let (first, last) = (tile_at(map, a), tile_at(map, b));
    (1..n).all(|i| {
        let t = tile_at(map, between(a, b, i, n));
        t.is_some_and(|t| t == first.unwrap_or(t) || Some(t) == last || map[t].ground.open() && map[t].latch == Latch::None)
    })
}

/// Whether a body can go straight, over floor that costs nothing extra, without touching a wall.
pub fn clear(map: &Map, who: Traveller, a: Pos, b: Pos, radius: i32) -> bool {
    let d = a.dist(b);
    let Some(first) = tile_at(map, a) else { return false };
    if d == 0 || tile_at(map, b) == Some(first) {
        return true;
    }
    if d > AHEAD {
        return false;
    }
    let r = wide(radius).min(300);
    let side = Pos { x: -(b.y - a.y) * r / d, y: (b.x - a.x) * r / d };
    let n = d / GRAIN + 1;
    let mut last = [first; 2];
    for i in 1..=n {
        let p = between(a, b, i, n);
        for (known, s) in last.iter_mut().zip([1, -1]) {
            let Some(t) = tile_at(map, Pos { x: p.x + side.x * s, y: p.y + side.y * s }) else { return false };
            if t != *known && price(&map[t], who, map.mates_of(who.keeper)) != Some(0) {
                return false;
            }
            *known = t;
        }
    }
    true
}

/// Soft pushes of the bodies near. `heading` is the way one walks: then one gives way to the right rather than back.
pub fn push(w: &World, rules: &Rules, id: CreatureId, at: Pos, radius: i32, heading: Option<Pos>, step: i32) -> Pos {
    let mut sum = Pos::default();
    for (other, p) in w.crowd.near(at, radius + WIDEST + 60) {
        if other == id {
            continue;
        }
        let Some(o) = w.creatures.get(other) else { continue };
        let touch = radius + rules.kind(o.kind).radius;
        let d = at.dist(p);
        if d >= touch || o.body.has(Status::Away) {
            continue;
        }
        let deep = (touch - d).min(ONE / 2);
        let away = if d < 8 {
            // On the same spot: any way will do, but not the same for both.
            let turn = [(1, 0), (0, 1), (-1, 0), (0, -1)][(id.0 % 4) as usize];
            Pos { x: turn.0, y: turn.1 }
        } else {
            Pos { x: at.x - p.x, y: at.y - p.y }
        };
        let long = d.max(1);
        let long = if d < 8 { 1 } else { long };
        (sum.x, sum.y) = (sum.x + away.x * deep / long / 4, sum.y + away.y * deep / long / 4);
        if let Some(h) = heading
            && i64::from(h.x) * i64::from(away.x) + i64::from(h.y) * i64::from(away.y) < 0
        {
            let long = h.dist(Pos::default()).max(1);
            (sum.x, sum.y) = (sum.x - h.y * deep / long / 3, sum.y + h.x * deep / long / 3);
        }
    }
    // Always less than one step, so that nobody can be held for good.
    let most = if heading.is_some() { step * 2 / 5 } else { NUDGE };
    Pos::default().toward(sum, most)
}

/// A place a little away from closed sides of the tile, by at most `most` parts.
pub fn off_walls(map: &Map, who: Traveller, ghost: bool, at: Pos, radius: i32, most: i32) -> Pos {
    let Some(t) = tile_at(map, at) else { return at };
    let r = wide(radius);
    let mates = map.mates_of(who.keeper);
    let shut = |dx: i32, dy: i32| {
        map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).is_none_or(|n| pass(&map[n], who, ghost, mates) == Pass::No)
    };
    let along = |v: i32, tile: u8, low: bool, high: bool| {
        let start = i32::from(tile) * ONE;
        let v = if low { v.max(start + r) } else { v };
        if high { v.min(start + ONE - r) } else { v }
    };
    let to = Pos { x: along(at.x, t.x, shut(-1, 0), shut(1, 0)), y: along(at.y, t.y, shut(0, -1), shut(0, 1)) };
    if to == at { at } else { at.toward(to, most.max(1)) }
}

/// The nearest floor this traveller can stand on, for whoever finds himself in a wall, in lava or in a door that is not his.
pub fn way_out(map: &Map, who: Traveller, at: Pos) -> Option<Pos> {
    let here = tile_at(map, at)?;
    let (x, y) = (i32::from(here.x), i32::from(here.y));
    for r in 1..=6i32 {
        let ring = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).filter(|(dx, dy)| dx.abs().max(dy.abs()) == r);
        let best = ring
            .filter_map(|(dx, dy)| map.at(x + dx, y + dy))
            .filter(|t| price(&map[*t], who, map.mates_of(who.keeper)).is_some())
            .map(Tile::middle)
            .min_by_key(|p| (p.dist2(at), p.y, p.x));
        if best.is_some() {
            return best;
        }
    }
    None
}
