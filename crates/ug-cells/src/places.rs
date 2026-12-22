//! Where captives may be.

use ug_contract::*;

/// A guard post calms captives up to so many tiles away.
const POST: u8 = 8;

/// The room of this jailer that holds a captive on this tile.
pub fn ward(w: &World, t: Tile, of: Keeper) -> Option<RoomKind> {
    if t.x >= w.map.w || t.y >= w.map.h {
        return None;
    }
    let (_, room) = w.room_at(t)?;
    (room.owner == of && matches!(room.kind, RoomKind::Cells | RoomKind::Parlour)).then_some(room.kind)
}

pub fn spots(room: &Room) -> &[Tile] {
    if room.spots.is_empty() { &room.tiles } else { &room.spots }
}

pub fn is_spot(w: &World, t: Tile) -> bool {
    w.room_at(t).is_some_and(|(_, r)| spots(r).contains(&t))
}

/// Where to wait in this room when it has no spot left: the nearest tile that nobody has. `None` when it is full to the last tile.
pub fn beside(w: &World, at: Tile) -> Option<Tile> {
    let taken = w.taken();
    let tiles = w.room_at(at).map(|(_, r)| r.tiles.as_slice()).unwrap_or_default();
    tiles.iter().copied().filter(|t| !taken.contains(t)).min_by_key(|t| (t.far(at), *t))
}

/// The nearest free spot in such a room of the traveller's keeper; with `reach` only where it can walk to.
pub fn place_for(w: &World, kind: RoomKind, from: Tile, who: Traveller, reach: bool) -> Option<Tile> {
    let taken = w.taken();
    w.rooms_of(who.keeper, kind)
        .flat_map(|(_, r)| spots(r))
        .copied()
        .filter(|t| !taken.contains(t) && (!reach || *t == from || w.links.joined(&w.map, who, from, *t)))
        .min_by_key(|t| (t.far(from), *t))
}

pub fn near_post(w: &World, of: Keeper, at: Tile) -> bool {
    w.rooms_of(of, RoomKind::GuardPost).any(|(_, r)| r.tiles.iter().any(|t| t.x.abs_diff(at.x).max(t.y.abs_diff(at.y)) <= POST))
}
