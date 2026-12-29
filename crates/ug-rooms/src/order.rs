//! What a keeper orders: build, sell, refuse.

use crate::found;
use std::collections::BTreeSet;
use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for (by, person, order) in w.signed() {
        if w.keepers.get(usize::from(by.0)).is_none_or(|k| !k.plays) {
            continue;
        }
        let answer = match order {
            Order::Build { room, from, to } => build(w, rules, by, room, from, to, out),
            Order::Sell { from, to } => sell(w, rules, by, from, to, out),
            Order::Refuse { kind, on } => refuse(w, rules, by, kind, on),
            _ => Ok(()),
        };
        if let Err(why) = answer {
            out.push(Event::Refused(by, person, why));
        }
    }
}

/// All tiles of the rectangle that are on the map, row by row from the first corner on.
fn rectangle(map: &Map, from: Tile, to: Tile) -> Vec<Tile> {
    let line = |a: u8, b: u8, size: u8| -> Vec<u8> {
        let range = a.min(b)..=a.max(b).min(size.saturating_sub(1));
        if a <= b { range.collect() } else { range.rev().collect() }
    };
    let (xs, ys) = (line(from.x, to.x, map.w), line(from.y, to.y, map.h));
    ys.iter().flat_map(|y| xs.iter().map(|x| Tile::new(*x, *y))).collect()
}

/// The tiles of the rectangle on which this room can be built now, from the first corner on, and what they all cost.
/// With less gold the first ones are built. For the preview, too.
pub fn plan(w: &World, rules: &Rules, by: Keeper, room: RoomKind, from: Tile, to: Tile) -> (Vec<Tile>, u32) {
    let device = |k: &ThingKind| matches!(k, ThingKind::Door { .. } | ThingKind::Trap { .. } | ThingKind::Blueprint { .. });
    let used: BTreeSet<Tile> = w.things.iter().filter(|(_, t)| !t.gone && device(&t.kind)).map(|(_, t)| t.at.tile()).collect();
    let free = |t: &Tile| {
        let cell = &w.map[*t];
        cell.ground == Ground::Land && cell.owner == by && cell.room.is_none() && cell.latch == Latch::None && !used.contains(t)
    };
    let tiles: Vec<Tile> = rectangle(&w.map, from, to).into_iter().filter(free).collect();
    let cost = tiles.len() as u32 * rules.room(room).cost;
    (tiles, cost)
}

fn build(w: &mut World, rules: &Rules, by: Keeper, room: RoomKind, from: Tile, to: Tile, out: &mut Vec<Event>) -> Result<(), Why> {
    if !RoomKind::BUILT.contains(&room) || !w.state(by).knows(Goods::Room(room)) {
        return Err(Why::NotKnown);
    }
    let (mut tiles, _) = plan(w, rules, by, room, from, to);
    if tiles.is_empty() {
        let mine = rectangle(&w.map, from, to).iter().any(|t| w.map[*t].owner == by);
        return Err(if mine { Why::NotThere } else { Why::NotYours });
    }
    let (wanted, cost) = (tiles.len(), rules.room(room).cost);
    tiles.truncate((w.state(by).stock.gold / cost.max(1)) as usize);
    if tiles.is_empty() || !w.keeper(by).spend(tiles.len() as u32 * cost) {
        return Err(Why::NoGold);
    }
    // One new room first; `found` then lets it grow together with what it touches, or falls apart into its pieces.
    let id = w.rooms.add(Room { kind: room, owner: by, tiles: tiles.clone(), worth: 256, spots: vec![], fittings: vec![] });
    for t in &tiles {
        w.map[*t].room = Some(id);
    }
    found::again(w, rules, &tiles, Some(id), out);
    out.extend(tiles.iter().map(|t| Event::Tile(*t)));
    let ids: BTreeSet<RoomId> = tiles.iter().filter_map(|t| w.map[*t].room).collect();
    out.extend(ids.into_iter().map(|id| Event::Built(id, by)));
    if room == RoomKind::Larder {
        // Something is ripe at once, so that nobody waits hungry before a new larder.
        for t in tiles.iter().step_by(3) {
            w.add_thing(ThingKind::Food, t.middle(), by);
        }
    }
    if tiles.len() < wanted { Err(Why::NoGold) } else { Ok(()) }
}

fn sell(w: &mut World, rules: &Rules, by: Keeper, from: Tile, to: Tile, out: &mut Vec<Event>) -> Result<(), Why> {
    let all = rectangle(&w.map, from, to);
    let room = |t: Tile| w.room_at(t).map(|(_, r)| (r.kind, r.owner)).filter(|r| RoomKind::BUILT.contains(&r.0));
    let sold: Vec<(Tile, RoomKind)> = all.iter().filter_map(|t| Some((*t, room(*t).filter(|r| r.1 == by)?.0))).collect();
    if sold.is_empty() {
        return Err(if all.iter().any(|t| room(*t).is_some()) { Why::NotYours } else { Why::NotThere });
    }
    for (t, _) in &sold {
        w.map[*t].room = None;
        out.extend([Event::Tile(*t), Event::Sold(*t, by)]);
    }
    let tiles: Vec<Tile> = sold.iter().map(|s| s.0).collect();
    found::again_from(w, rules, &tiles, out);
    for (t, kind) in sold {
        let rest = w.keeper(by).earn(rules.room(kind).cost / 2);
        if rest > 0 {
            w.add_thing(ThingKind::Gold(rest.min(u16::MAX.into()) as u16), t.middle(), by);
        }
    }
    Ok(())
}

fn refuse(w: &mut World, rules: &Rules, by: Keeper, kind: KindId, on: bool) -> Result<(), Why> {
    if rules.kinds.get(usize::from(kind.0)).is_none_or(|k| k.worker || k.hero) {
        return Err(Why::NotThere);
    }
    let refused = &mut w.keeper(by).stock.refused;
    if on {
        refused.insert(kind)
    } else {
        refused.remove(&kind)
    };
    Ok(())
}
