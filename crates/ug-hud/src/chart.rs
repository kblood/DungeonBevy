//! The small map, a few dots for each tile.

use crate::log::Log;
use bevy::math::Vec3;
use ug_canvas::{Ink, Picture, Plot, skin};
use ug_contract::{Driver, Ground, HEROES, Keeper, NOBODY, RoomKind, Rumour, Tile};
use ug_view::{Game, tile_at};

const DARK: Ink = [20, 16, 24, 255];
/// Of the keepers, as their banners.
const OWNERS: [Ink; 4] = [[240, 160, 48, 255], [79, 168, 224, 255], [108, 195, 90, 255], [199, 106, 216, 255]];

fn owner(k: Keeper) -> Ink {
    OWNERS.get(usize::from(k.0)).copied().unwrap_or([200, 196, 210, 255])
}
/// Rooms differ a little, so that one finds them.
fn room(kind: RoomKind) -> Ink {
    match kind {
        RoomKind::Core => [255, 120, 40, 255],
        RoomKind::Gate => [150, 90, 220, 255],
        RoomKind::Vault => [255, 210, 70, 255],
        RoomKind::Den => [110, 140, 220, 255],
        RoomKind::Larder => [220, 120, 90, 255],
        RoomKind::DrillYard => [200, 160, 120, 255],
        RoomKind::Study => [235, 225, 190, 255],
        RoomKind::Forge => [150, 156, 176, 255],
        RoomKind::GuardPost => [220, 80, 70, 255],
        RoomKind::Pool => [70, 190, 200, 255],
        RoomKind::WebNest => [210, 210, 230, 255],
        RoomKind::Shrine => [190, 130, 240, 255],
        RoomKind::Crypt => [120, 160, 120, 255],
        RoomKind::Cells => [120, 126, 142, 255],
        RoomKind::Parlour => [240, 140, 190, 255],
    }
}

fn ground(game: &Game, t: Tile) -> Ink {
    let c = &game.map()[t];
    if !c.seen.has(game.me) {
        return DARK;
    }
    let ink = match c.ground {
        Ground::Rock => [44, 40, 52, 255],
        Ground::Earth => [98, 72, 50, 255],
        Ground::Gold => [206, 152, 44, 255],
        Ground::Gems => [96, 214, 226, 255],
        Ground::Wall => skin::mix([120, 106, 96, 255], owner(c.owner), 1, 4),
        Ground::Path => [62, 52, 50, 255],
        Ground::Water => [44, 92, 146, 255],
        Ground::Lava => [226, 88, 30, 255],
        Ground::Land | Ground::Bridge => match game.sim.room_at(t) {
            Some((_, r)) => skin::mix(owner(c.owner), room(r.kind), 3, 4),
            None if c.owner == NOBODY => [84, 70, 62, 255],
            None => skin::mix([40, 28, 26, 255], owner(c.owner), 1, 2),
        },
    };
    if c.marked.has(game.me) && c.ground.diggable() { skin::mix(ink, [255, 250, 200, 255], 1, 2) } else { ink }
}
/// As the town believes it to be, on parchment.
fn rumour(r: Rumour) -> Ink {
    match r {
        Rumour::Unknown => [74, 56, 40, 255],
        Rumour::Solid => [150, 118, 78, 255],
        Rumour::Floor => [232, 208, 156, 255],
        Rumour::Room(kind) => skin::mix([200, 140, 80, 255], room(kind), 1, 2),
        Rumour::Trap(_) => [206, 40, 30, 255],
        Rumour::Door => [96, 52, 28, 255],
    }
}

pub(crate) fn draw(game: &Game, log: &Log, town: bool, focus: Vec3, now: f32) -> Picture {
    let map = game.map();
    let (w, h) = (i32::from(map.w).max(1), i32::from(map.h).max(1));
    let (most, side) = (w.max(h), Plot::<()>::SIDE);
    // Whole dots for a tile where the map is small enough.
    let (wide, high) =
        if most <= side { (w * (side / most), h * (side / most)) } else { ((w * side / most).max(1), (h * side / most).max(1)) };
    let mut p = Picture::new(wide as usize, high as usize);
    for y in 0..high {
        for x in 0..wide {
            let Some(t) = map.at(x * w / wide, y * h / high) else { continue };
            let ink = if town { rumour(game.sim.town.known.get(map.nr(t)).copied().unwrap_or_default()) } else { ground(game, t) };
            p.set(x, y, ink);
        }
    }
    let spot = |t: Tile| ((2 * i32::from(t.x) + 1) * wide / (2 * w), (2 * i32::from(t.y) + 1) * high / (2 * h));
    let blink = (now * 4.0) as i32 % 2 == 0;

    for (_, c) in game.sim.creatures.iter() {
        let mine = c.keeper == game.me;
        if c.driver == Driver::Hand || !mine && !game.sees(c.tile()) {
            continue;
        }
        let (x, y) = spot(c.tile());
        let ink = match () {
            _ if c.captive.is_some() => [170, 176, 192, 255],
            _ if mine && game.rules.kind(c.kind).worker => [224, 196, 150, 255],
            _ if mine => [255, 252, 236, 255],
            // One with a map in his head on the way out: the one not to miss.
            _ if c.keeper == HEROES && c.raid.going_home && blink => [255, 250, 120, 255],
            _ => [255, 60, 44, 255],
        };
        p.set(x, y, ink);
        if !mine && c.captive.is_none() {
            [(1, 0), (0, 1), (1, 1)].iter().for_each(|(dx, dy)| p.set(x + dx, y + dy, ink));
        }
    }
    if let Some(flag) = game.mine().magic.flag {
        let (x, y) = spot(flag);
        (0..4).for_each(|k| p.set(x, y - k, [255, 255, 255, 255]));
        [(1, 3), (2, 3), (1, 2)].iter().for_each(|(dx, up)| p.set(x + dx, y - up, [255, 90, 60, 255]));
    }
    let mut square = |x: i32, y: i32, rx: i32, ry: i32, ink: Ink| {
        for k in -rx..=rx {
            p.set(x + k, y - ry, ink);
            p.set(x + k, y + ry, ink);
        }
        for k in -ry..=ry {
            p.set(x - rx, y + k, ink);
            p.set(x + rx, y + k, ink);
        }
    };
    // Rings close in on what is urgent.
    for i in log.items.iter().filter(|i| i.urgent && !i.read && now - i.born < 8.0) {
        if let Some(at) = i.at.and_then(|t| map.at(t.x.into(), t.y.into())) {
            let (x, y) = spot(at);
            let r = 3 + (8.0 - (now * 10.0) % 8.0) as i32;
            square(x, y, r, r, [255, 70, 50, 255]);
        }
    }
    if let Some(t) = tile_at(focus).and_then(|(x, y)| map.at(x, y)) {
        let (x, y) = spot(t);
        square(x, y, 9, 6, [255, 244, 210, 255]);
    }
    p
}
