//! Where a new room goes: a rectangle beside its land that costs little digging and leaves walls round it.

use crate::view::View;
use ug_contract::*;

/// How far from the core it looks, in tiles.
const FAR: i32 = 17;

/// Sides of the rectangle for so many tiles, the best first.
fn shapes(tiles: u16) -> &'static [(u8, u8)] {
    match tiles {
        0..=9 => &[(3, 3), (4, 3), (3, 4), (3, 2), (2, 3)],
        10..=12 => &[(4, 3), (3, 4), (3, 3)],
        13..=16 => &[(4, 4), (5, 3), (3, 5), (3, 3)],
        17..=20 => &[(5, 4), (4, 5), (4, 4), (3, 3)],
        _ => &[(5, 5), (5, 4), (4, 5), (4, 4), (3, 3)],
    }
}

/// What a tile costs as part of a room; `None` where no room can be.
fn use_of(w: &World, v: &View, mind: &Rival, t: Tile) -> Option<u32> {
    let cell = &w.map[t];
    // The ring round the core stays free: everybody walks there.
    if t.x.abs_diff(v.core.x) <= 2 && t.y.abs_diff(v.core.y) <= 2 {
        return None;
    }
    if t.x == 0 || t.y == 0 || t.x + 1 == w.map.w || t.y + 1 == w.map.h {
        return None;
    }
    if mind.projects.iter().any(|p| (p.1.x..=p.2.x).contains(&t.x) && (p.1.y..=p.2.y).contains(&t.y)) {
        return None;
    }
    if !cell.seen.has(v.me) {
        return Some(8);
    }
    match cell.ground {
        Ground::Earth => Some(4),
        Ground::Gold => Some(18),
        // Strong already: the digging takes ten times as long.
        Ground::Wall if cell.owner == v.me => Some(34),
        // Corridors and roads are wanted for walking; but standing floor is quickly made a room.
        Ground::Land if cell.owner == v.me && cell.room.is_none() && cell.latch == Latch::None => Some(6),
        Ground::Path if cell.room.is_none() => Some(9),
        _ => None,
    }
}

/// The best place for a room of about so many tiles: its corners.
pub fn find(w: &World, mind: &Rival, v: &View, tiles: u16, second: bool) -> Option<(Tile, Tile)> {
    let map = &w.map;
    let uses: Vec<Option<u32>> = map.tiles().map(|t| use_of(w, v, mind, t)).collect();
    let (cx, cy) = (i32::from(v.core.x), i32::from(v.core.y));
    for (wide, high) in shapes(tiles) {
        let mut best: Vec<(u32, Tile, Tile)> = Vec::new();
        for y in cy - FAR..=cy + FAR {
            for x in cx - FAR..=cx + FAR {
                let (Some(from), Some(to)) = (map.at(x, y), map.at(x + i32::from(*wide) - 1, y + i32::from(*high) - 1)) else { continue };
                if mind.bad.iter().any(|b| b.0 == from) {
                    continue;
                }
                let most = best.get(1).map_or(u32::MAX, |b| b.0);
                if let Some(score) = score(w, v, &uses, from, to, most) {
                    best.push((score, from, to));
                    best.sort();
                    best.truncate(2);
                }
            }
        }
        if let Some((_, from, to)) = best.get(usize::from(second)).or(best.first()) {
            return Some((*from, *to));
        }
    }
    None
}

/// `None` as well as soon as it is sure to be more than `most`: that saves most of the work.
fn score(w: &World, v: &View, uses: &[Option<u32>], from: Tile, to: Tile, most: u32) -> Option<u32> {
    let map = &w.map;
    let (mut sum, mut near) = (0, u32::MAX);
    for y in from.y..=to.y {
        for x in from.x..=to.x {
            let t = Tile::new(x, y);
            sum += uses[map.nr(t)]?;
            near = near.min(v.field.to(map, t).unwrap_or(u32::MAX));
        }
        if sum > most {
            return None;
        }
    }
    if near > 400 || sum + near * 2 > most {
        return None;
    }
    // Open sides cost worth; one tile of wall to the next room leaves a neck for a door.
    let mut rim = |x: u8, y: u8| {
        let Some(t) = map.at(x.into(), y.into()) else { return };
        let cell = &map[t];
        if cell.seen.has(v.me) && cell.ground.open() {
            sum += if cell.room.is_some() { 7 } else { 3 };
        }
    };
    for x in from.x..=to.x {
        rim(x, from.y.wrapping_sub(1));
        rim(x, to.y + 1);
    }
    for y in from.y..=to.y {
        rim(from.x.wrapping_sub(1), y);
        rim(to.x + 1, y);
    }
    Some(sum + near * 2)
}
