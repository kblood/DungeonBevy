//! What changes tile by tile while a room stays the same: gold in the vault, beds, pallets, meals; and braziers of the corridors.

use crate::item::{Item, Motion, Print, dice, look, pick};
use crate::kit::{ink, v};
use crate::layout::{brazier, cage_place, lamp_warm};
use crate::models::Model;
use std::collections::BTreeSet;
use ug_contract::{Ground, HEROES, Latch, NOBODY, Room, RoomKind, Tile};
use ug_view::{Game, middle};

/// Tile, layer, print of the look, and how to make it.
pub struct Small {
    pub tile: Tile,
    pub layer: u8,
    pub print: u64,
    pub item: Item,
}

/// Wishes for all tiles the player has seen.
pub fn wishes(game: &Game) -> Vec<Small> {
    let mut out = Vec::new();
    let beds: BTreeSet<Tile> = game.sim.creatures.iter().filter_map(|(_, c)| c.life.bed).collect();
    let captives: BTreeSet<Tile> =
        game.sim.creatures.iter().filter(|(_, c)| c.captive.is_some()).map(|(_, c)| c.spot.unwrap_or(c.tile())).collect();
    for (_, room) in game.sim.rooms.iter() {
        match room.kind {
            RoomKind::Vault => heaps(game, room, &mut out),
            RoomKind::Den => {
                for t in seen(game, room) {
                    let used = beds.contains(&t);
                    let nr = pick(t, 40, 5);
                    let model = if used || dice(t, 41) < 0.6 { Model::Bed(nr, used) } else { Model::StrawPile(nr % 3) };
                    // The head end at a wall, when there is one.
                    let wall = [(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0f32)].into_iter().find(|(x, z)| {
                        game.map().at(i32::from(t.x) + *x as i32, i32::from(t.y) + *z as i32).is_none_or(|n| !game.map()[n].ground.open())
                    });
                    let yaw = wall.map_or(f32::from(pick(t, 42, 4)) * 1.571, |(x, z)| look(x, z) + 1.571) + (dice(t, 43) - 0.5) * 0.35;
                    let mut item = Item::new(model, middle(t), yaw).size(0.92);
                    if used {
                        item = item.lit(0.9, ink(0xFFB468), 3.5, 0.35, 0.3);
                    }
                    out.push(Small { tile: t, layer: 0, print: u64::from(used), item });
                }
            }
            RoomKind::Cells => {
                for t in seen(game, room).filter(|t| room.spots.binary_search(t).is_ok()) {
                    let busy = captives.contains(&t);
                    let (walled, yaw) = cage_place(game.map(), room, t);
                    let item = Item::new(Model::Pallet(pick(t, 40, 3), busy), middle(t), yaw).size(0.92);
                    out.push(Small { tile: t, layer: 0, print: u64::from(busy), item });
                    let cage = Item::new(Model::Cage(walled, busy), middle(t), yaw);
                    out.push(Small { tile: t, layer: 1, print: u64::from(busy) << 1 | u64::from(walled), item: cage });
                }
            }
            _ => {}
        }
    }
    corners(game, &mut out);
    out
}
fn seen<'a>(game: &'a Game, room: &'a Room) -> impl Iterator<Item = Tile> + 'a {
    room.tiles.iter().copied().filter(|t| game.sees(*t))
}

/// Gold is one number for a keeper; its vaults share it, and the middle of each fills first.
fn heaps(game: &Game, room: &Room, out: &mut Vec<Small>) {
    const FULL: u32 = 5;
    let stock = &game.sim.state(room.owner).stock;
    if stock.gold == 0 || room.tiles.is_empty() {
        return;
    }
    let many = room.tiles.len() as u32;
    let (sx, sy) = room.tiles.iter().fold((0u32, 0u32), |s, t| (s.0 + u32::from(t.x), s.1 + u32::from(t.y)));
    let far = |t: &Tile| (u32::from(t.x) * many).abs_diff(sx) + (u32::from(t.y) * many).abs_diff(sy);
    let mut order = room.tiles.clone();
    order.sort_by_key(|t| (far(t), *t));
    let steps = many * FULL;
    let mut left = (u64::from(stock.gold) * u64::from(steps)).div_ceil(u64::from(stock.room_for_gold.max(1))).min(steps.into()) as u32;
    for (i, t) in order.into_iter().enumerate() {
        // Spread over the tiles that are still to come, but higher in the middle.
        let rest = many - i as u32;
        let high = (left * 3).div_ceil(rest * 2).min(FULL).min(left);
        left -= high;
        if high > 0 && game.sees(t) {
            let mut item = Item::new(Model::Heap(high as u8, pick(t, 40, 3)), middle(t), dice(t, 41) * 6.0)
                .size(0.92 + 0.26 * dice(t, 44))
                .moves(Motion::Pop);
            // The hoard lights its room, but not with a lamp for every heap.
            if i % 5 == 0 {
                item = item.lit(1.7, ink(0xFFC04A), 6.5, 0.5 + 0.12 * high as f32, 0.08);
            }
            out.push(Small { tile: t, layer: 0, print: high.into(), item });
        }
    }
}

/// Braziers in some corners of claimed corridors and halls. Torches on the walls belong to the terrain.
fn corners(game: &Game, out: &mut Vec<Small>) {
    let map = game.map();
    let solid = |t: Tile, x: i32, y: i32| map.at(i32::from(t.x) + x, i32::from(t.y) + y).is_none_or(|n| !map[n].ground.open());
    for t in map.tiles() {
        let cell = &map[t];
        let fits = cell.ground == Ground::Land && cell.owner != NOBODY && cell.room.is_none() && cell.latch == Latch::None;
        if !fits || dice(t, 50) > 0.45 || !game.sees(t) {
            continue;
        }
        let Some((x, y)) = [(1, -1), (-1, -1), (-1, 1), (1, 1)].into_iter().find(|(x, y)| solid(t, *x, 0) && solid(t, 0, *y)) else {
            continue;
        };
        // Not in a passage of one tile, where everybody would run into it.
        if solid(t, -x, 0) || solid(t, 0, -y) {
            continue;
        }
        let [stand, mut fire] = brazier(middle(t) + v(x as f32 * 0.6, 0.0, y as f32 * 0.6), pick(t, 51, 3), 0.8);
        if cell.owner == HEROES {
            fire.lamp = None;
        }
        let print = Print::new().add(u64::from(cell.owner.0)).0;
        out.push(Small {
            tile: t,
            layer: 1,
            print,
            item: Item { lamp: stand.lamp.map(|l| crate::item::Lamp { ink: lamp_warm(), ..l }), ..stand },
        });
        out.push(Small { tile: t, layer: 2, print, item: fire });
    }
}
