//! Which tiles are one room, how well it is built, and what happens to the gold when a vault shrinks.

use crate::{layout, money};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};
use ug_contract::*;

/// Finds all rooms at and beside these tiles again. The largest old part keeps its number; `fresh`, a room just built, gives its
/// number up to any older one it touches.
pub fn again(w: &mut World, rules: &Rules, dirty: &[Tile], fresh: Option<RoomId>, out: &mut Vec<Event>) {
    let lost = drop_strange(w, dirty, out);
    look(w, rules, dirty, &lost, fresh, out);
}

/// The same after these tiles were sold: their numbers are gone already.
pub fn again_from(w: &mut World, rules: &Rules, sold: &[Tile], out: &mut Vec<Event>) {
    look(w, rules, sold, sold, None, out);
}

/// Room tiles that are no floor of the room's owner any more are lost.
fn drop_strange(w: &mut World, dirty: &[Tile], out: &mut Vec<Event>) -> Vec<Tile> {
    let mut lost = Vec::new();
    for t in dirty {
        let cell = &w.map[*t];
        let Some(id) = cell.room else { continue };
        let stays =
            w.rooms.get(id).is_some_and(|r| !RoomKind::BUILT.contains(&r.kind) || cell.ground == Ground::Land && cell.owner == r.owner);
        if !stays {
            w.map[*t].room = None;
            lost.push(*t);
            out.push(Event::Tile(*t));
        }
    }
    lost
}

fn look(w: &mut World, rules: &Rules, dirty: &[Tile], lost: &[Tile], fresh: Option<RoomId>, out: &mut Vec<Event>) {
    // Tiles just lost have no number any more, so the rooms that still list them are looked up by their tiles.
    let mut hit: BTreeSet<RoomId> = BTreeSet::new();
    for t in dirty {
        hit.extend(w.map[*t].room);
        hit.extend(w.map.sides(*t).filter_map(|s| w.map[s].room));
    }
    if !lost.is_empty() {
        hit.extend(w.rooms.iter().filter(|(_, r)| lost.iter().any(|t| r.tiles.binary_search(t).is_ok())).map(|(id, _)| id));
    }
    hit.retain(|id| w.rooms.get(*id).is_some_and(|r| RoomKind::BUILT.contains(&r.kind)));
    if hit.is_empty() {
        return;
    }
    let vaults: BTreeSet<Keeper> =
        hit.iter().filter_map(|id| w.rooms.get(*id)).filter(|r| r.kind == RoomKind::Vault).map(|r| r.owner).collect();
    let before: Vec<(Keeper, u32)> = vaults.into_iter().map(|k| (k, money::capacity(w, rules, k))).collect();

    // The parts there are now, the largest first.
    let mut done: BTreeSet<Tile> = BTreeSet::new();
    let mut parts: Vec<(RoomKind, Keeper, Vec<Tile>)> = Vec::new();
    for id in &hit {
        let Some(room) = w.rooms.get(*id) else { continue };
        for t in &room.tiles {
            if w.map[*t].room != Some(*id) || done.contains(t) {
                continue;
            }
            let same = |c: &Cell| c.room.and_then(|r| w.rooms.get(r)).is_some_and(|r| r.kind == room.kind && r.owner == room.owner);
            let mut tiles = w.map.fill(*t, |_, c| same(c));
            tiles.sort();
            done.extend(&tiles);
            parts.push((room.kind, room.owner, tiles));
        }
    }
    parts.sort_by_key(|p| (Reverse(p.2.len()), p.2[0]));

    let mut used: BTreeSet<RoomId> = BTreeSet::new();
    for (kind, owner, tiles) in parts {
        let mut old: BTreeMap<RoomId, usize> = BTreeMap::new();
        for id in tiles.iter().filter_map(|t| w.map[*t].room) {
            *old.entry(id).or_default() += 1;
        }
        hit.extend(old.keys());
        let best = old.iter().filter(|(id, _)| !used.contains(id)).max_by_key(|(id, n)| (Some(**id) != fresh, **n, Reverse(**id)));
        let (spots, fittings) = layout::furnish(kind, &tiles);
        let room = Room { kind, owner, worth: worth(&w.map, &tiles, owner), tiles, spots, fittings };
        let (id, stood) = match best.map(|(id, _)| *id) {
            Some(id) => (id, w.rooms.get_mut(id).map(|r| std::mem::replace(r, room)).map_or(vec![], |r| r.fittings)),
            None => (w.rooms.add(room), vec![]),
        };
        used.insert(id);
        let Some(room) = w.rooms.get(id) else { continue };
        for t in &room.tiles {
            let furniture = room.fittings.binary_search(t).is_ok() != stood.binary_search(t).is_ok();
            if w.map[*t].room != Some(id) || furniture {
                w.map[*t].room = Some(id);
                out.push(Event::Tile(*t));
            }
        }
    }
    w.rooms.retain(|id, _| !hit.contains(&id) || used.contains(&id));

    for (k, held) in before {
        let holds = money::capacity(w, rules, k);
        w.keeper(k).stock.room_for_gold = holds;
        if !lost.is_empty() {
            spill(w, k, held.saturating_sub(holds), lost);
        }
    }
}

/// Gold that lost its place falls on the floor where the vault was.
fn spill(w: &mut World, k: Keeper, shrunk: u32, lost: &[Tile]) {
    let stock = &w.state(k).stock;
    let mut falls = stock.gold.saturating_sub(stock.room_for_gold).min(shrunk);
    w.keeper(k).stock.gold -= falls;
    let floor: Vec<Tile> = lost.iter().copied().filter(|t| w.map[*t].ground.open()).collect();
    for (i, t) in floor.iter().enumerate() {
        let part = falls.div_ceil((floor.len() - i) as u32).min(u16::MAX.into());
        if part > 0 {
            falls -= part;
            w.add_thing(ThingKind::Gold(part as u16), t.middle(), w.map[*t].owner);
        }
    }
}

/// 256 for the worst; up to 256 more each for size (16 tiles are enough), for being compact, and for walls around.
pub fn worth(map: &Map, tiles: &[Tile], owner: Keeper) -> u16 {
    let (mut edges, mut halves) = (0u32, 0u32);
    for t in tiles {
        for side in map.sides(*t).filter(|s| tiles.binary_search(s).is_err()) {
            edges += 1;
            let cell = &map[side];
            halves += match cell.ground {
                Ground::Wall | Ground::Rock => 2,
                Ground::Earth | Ground::Gold | Ground::Gems => 1,
                _ if cell.owner == owner && cell.latch != Latch::None => 2,
                _ => 0,
            };
        }
    }
    let (count, edges) = (tiles.len() as u32, edges.max(1));
    // The shortest edge so many tiles can have: twice the root of four times the number, rounded up.
    let root = (4 * count).isqrt();
    let best = 2 * (root + u32::from(root * root < 4 * count));
    (256 + 16 * count.min(16) + (256 * best / edges).min(256) + 128 * halves / edges).min(1024) as u16
}
