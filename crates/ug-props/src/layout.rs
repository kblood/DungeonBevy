//! Which furniture stands where in a room. The room says where one works (`spots`) and where the large pieces are (`fittings`);
//! walls, corners and free tiles get what makes the place look lived in.

use crate::item::{Item, Motion, dice, look, pick};
use crate::kit::{Ink, Vec3, ink, ry, soul, v};
use crate::models::Model;
use ug_contract::{Keeper, Latch, Map, Room, RoomKind, Tile};
use ug_view::middle;

type Side = (i32, i32);
const SIDES: [Side; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

pub fn lamp_warm() -> Ink {
    ink(0xFFA850)
}

struct Plan<'a> {
    map: &'a Map,
    room: &'a Room,
    /// Where the large pieces stand, sorted.
    large: Vec<Tile>,
    out: Vec<Item>,
}
impl Plan<'_> {
    fn next(&self, t: Tile, d: Side) -> Option<Tile> {
        self.map.at(i32::from(t.x) + d.0, i32::from(t.y) + d.1)
    }
    fn wall(&self, t: Tile, d: Side) -> bool {
        self.next(t, d).is_none_or(|n| !self.map[n].ground.open())
    }
    fn inside(&self, t: Tile, d: Side) -> bool {
        self.next(t, d).is_some_and(|n| self.room.tiles.binary_search(&n).is_ok())
    }
    /// A solid side of the tile, not always the same one.
    fn some_wall(&self, t: Tile) -> Option<Side> {
        let first = usize::from(pick(t, 77, 4));
        (0..4).map(|i| SIDES[(first + i) % 4]).find(|d| self.wall(t, *d))
    }
    fn is_spot(&self, t: Tile) -> bool {
        self.room.spots.binary_search(&t).is_ok()
    }
    fn is_fitting(&self, t: Tile) -> bool {
        self.large.binary_search(&t).is_ok()
    }
    /// Towards the place of whoever works at it; else into the room.
    fn front(&self, t: Tile) -> f32 {
        let of = |test: &dyn Fn(Tile) -> bool| {
            // South first: there the camera looks at the front.
            [(0, 1), (1, 0), (-1, 0), (0, -1)].into_iter().find(|d| self.inside(t, *d) && self.next(t, *d).is_some_and(test))
        };
        let d = of(&|n| self.is_spot(n) && !self.is_fitting(n)).or_else(|| of(&|_| true)).unwrap_or((0, 1));
        look(d.0 as f32, d.1 as f32)
    }
    fn put(&mut self, item: Item) {
        self.out.push(item);
    }
    /// With its back to the wall `d`, `gap` metres from the middle of the tile.
    fn at_wall(&mut self, t: Tile, d: Side, gap: f32, model: Model) {
        let (at, yaw) = on_wall(t, d, gap);
        self.put(Item::new(model, at, yaw));
    }
}
fn on_wall(t: Tile, (x, z): Side, gap: f32) -> (Vec3, f32) {
    (middle(t) + v(x as f32 * gap, 0.0, z as f32 * gap), look(-x as f32, -z as f32))
}
fn candle_light(item: Item, up: f32) -> Item {
    item.lit(up, ink(0xFFC070), 4.0, 0.5, 0.4)
}
/// A burning brazier.
pub fn brazier(at: Vec3, nr: u8, size: f32) -> [Item; 2] {
    [
        Item::new(Model::Brazier, at, f32::from(nr)).size(size).lit(1.45 * size, lamp_warm(), 7.5, 1.0, 0.45),
        Item::new(Model::Fire(nr % 3), at + v(0.0, 0.84 * size, 0.0), 0.0).size(size * 1.5).moves(Motion::Flame),
    ]
}

/// All of a room but what changes often: see [`crate::small`]. `rich` leaves the small things out at 0.
pub fn furnish(map: &Map, room: &Room, me: Keeper, rich: u8) -> Vec<Item> {
    let large = large(room);
    let mut p = Plan { map, room, large: large.clone(), out: Vec::new() };
    let owner = room.owner.0;
    let seen = |t: &&Tile| map[**t].seen.has(me);
    let kind = room.kind;
    for t in room.tiles.iter().filter(seen) {
        let quarter = match kind {
            RoomKind::Den | RoomKind::Pool => 0,
            RoomKind::GuardPost => pick(*t, 1, 2) * 2,
            _ => pick(*t, 1, 4),
        };
        p.put(Item::new(Model::Floor(kind, pick(*t, 2, 3)), middle(*t), f32::from(quarter) * std::f32::consts::FRAC_PI_2));
    }
    for (nr, t) in large.iter().enumerate().filter(|(_, t)| map[**t].seen.has(me)) {
        fitting(&mut p, *t, nr);
    }
    let few = large.len() < 2;
    let mut free = 0;
    for t in room.tiles.iter().filter(seen) {
        if p.is_fitting(*t) {
            continue;
        }
        edge(&mut p, *t, owner, rich);
        if !p.is_spot(*t) {
            alone(&mut p, *t, free, few);
            free += 1;
        }
    }
    if kind == RoomKind::Pool {
        pool(&mut p, me, rich);
    }
    if kind == RoomKind::Cells {
        bars(&mut p, me);
    }
    p.out
}

/// The room's own fittings. Some rooms come without: then a larder still wants its pot and a guard post its table, and in a crypt
/// one rests in a coffin.
fn large(room: &Room) -> Vec<Tile> {
    let mut all = room.fittings.clone();
    match room.kind {
        RoomKind::Crypt => all.extend(&room.spots),
        RoomKind::Larder | RoomKind::GuardPost if all.is_empty() => {
            let around = |t: &Tile| room.tiles.iter().filter(|o| o.x.abs_diff(t.x).max(o.y.abs_diff(t.y)) == 1).count();
            for least in [8, 3, 0] {
                for t in room.tiles.iter().filter(|t| around(t) >= least) {
                    if all.iter().all(|o| o.x.abs_diff(t.x).max(o.y.abs_diff(t.y)) >= 2) {
                        all.push(*t);
                    }
                }
                if !all.is_empty() {
                    break;
                }
            }
        }
        _ => {}
    }
    all.sort();
    all.dedup();
    all
}

/// The large pieces.
fn fitting(p: &mut Plan, t: Tile, nr: usize) {
    let (at, front) = (middle(t), p.front(t));
    let alt = (nr % 3) as u8;
    match p.room.kind {
        RoomKind::Larder if nr == 0 => p.put(Item::new(Model::Pot, at, 0.4).lit(1.1, lamp_warm(), 6.0, 0.8, 0.5)),
        RoomKind::Larder => p.put(Item::new(Model::Mushrooms((nr % 4) as u8), at, dice(t, 3) * 6.0)),
        RoomKind::DrillYard => p.put(Item::new(Model::Dummy(alt), at, front).moves(Motion::Sway)),
        RoomKind::Study => p.put(candle_light(Item::new(Model::Desk(alt), at, front), 1.5)),
        RoomKind::Forge if nr == 0 => p.put(Item::new(Model::Furnace, at, front).lit(1.2, ink(0xFF7A2A), 9.0, 1.6, 0.35)),
        RoomKind::Forge => p.put(Item::new(Model::Anvil((nr % 2) as u8), at, front).lit(1.1, ink(0xFF8A3A), 3.5, 0.5, 0.3)),
        RoomKind::GuardPost if nr == 0 => {
            p.put(candle_light(Item::new(Model::GuardTable, at, front), 1.4));
            for (i, a) in [0.5f32, 2.3, 4.4].into_iter().enumerate() {
                p.put(Item::new(Model::Stool, at + v(a.sin() * 0.82, 0.0, a.cos() * 0.78), i as f32));
            }
        }
        RoomKind::GuardPost => brazier(at, alt, 1.0).into_iter().for_each(|i| p.put(i)),
        RoomKind::WebNest if nr % 2 == 0 => {
            p.put(Item::new(Model::Cocoon(alt), at, dice(t, 3) * 6.0).moves(Motion::Sway).lit(1.3, ink(0xC9A0FF), 5.0, 0.55, 0.1));
        }
        RoomKind::WebNest => p.put(Item::new(Model::Spindle, at, front)),
        RoomKind::Shrine if nr == 0 => p.put(Item::new(Model::Idol, at, front).lit(1.5, ink(0xE08CFF), 7.0, 1.1, 0.25)),
        RoomKind::Shrine => p.put(candle_light(Item::new(Model::Candles(alt), at, front), 0.7).size(1.3)),
        RoomKind::Crypt => {
            let yaw = p.some_wall(t).map_or(f32::from(pick(t, 4, 2)) * 1.571, |(x, z)| look(-x as f32, -z as f32));
            p.put(Item::new(Model::Coffin(pick(t, 5, 3)), at - v(0.12, 0.0, 0.0), yaw));
        }
        RoomKind::Parlour if nr % 3 == 0 => chair(p, at, front),
        RoomKind::Parlour if nr % 3 == 1 => p.put(Item::new(Model::Forms(0), at, front)),
        RoomKind::Parlour => feather(p, at, front),
        // Beds and pallets change with those who live there.
        RoomKind::Den | RoomKind::Cells | RoomKind::Core | RoomKind::Gate | RoomKind::Vault | RoomKind::Pool => {}
    }
}
fn chair(p: &mut Plan, at: Vec3, front: f32) {
    p.put(candle_light(Item::new(Model::Chair, at, front), 1.8));
    let turn = ry(front);
    feather(p, at + turn * v(0.86, 0.0, 0.42), front);
}
fn feather(p: &mut Plan, at: Vec3, front: f32) {
    let turn = ry(front);
    p.put(Item::new(Model::FeatherStand, at, front));
    p.put(Item::new(Model::Feather, at + turn * v(-0.68, 1.42, 0.0), front).moves(Motion::Tickle));
}

/// Things along the walls: they may stand behind a place where somebody works.
fn edge(p: &mut Plan, t: Tile, owner: u8, rich: u8) {
    let Some(d) = p.some_wall(t) else { return };
    let (a, b) = (dice(t, 10), pick(t, 11, 4));
    match p.room.kind {
        RoomKind::Vault if a < 0.28 => p.at_wall(t, d, 0.62, Model::Chest(b % 2 == 0)),
        RoomKind::Larder if a < 0.36 => p.at_wall(t, d, 0.74, Model::Roots(b)),
        RoomKind::Larder if a < 0.72 => p.at_wall(t, d, 0.62, Model::Stores(b % 2)),
        RoomKind::DrillYard if a < 0.6 => p.at_wall(t, d, 0.84, Model::Rack(b)),
        RoomKind::Study => {
            if a < 0.62 {
                p.at_wall(t, d, 0.8, Model::Shelf(b));
            } else if a < 0.85 {
                p.at_wall(t, d, 0.6, Model::Books(b % 3));
            }
        }
        RoomKind::Forge if a < 0.55 => p.at_wall(t, d, 0.93, Model::Chains(b % 3)),
        RoomKind::GuardPost if a < 0.5 => p.at_wall(t, d, 0.68, Model::Spears(owner)),
        RoomKind::Shrine if a < 0.3 => p.at_wall(t, d, 0.66, Model::Bones(3)),
        RoomKind::Shrine if a < 0.6 => {
            let (at, yaw) = on_wall(t, d, 0.62);
            p.put(candle_light(Item::new(Model::Candles(b % 3), at, yaw), 0.6));
        }
        RoomKind::Crypt if a < 0.6 => p.at_wall(t, d, 0.74, Model::Grave(b % 3)),
        RoomKind::Cells if a < 0.5 => p.at_wall(t, d, 0.93, Model::Shackles),
        RoomKind::Parlour if a < 0.35 => p.at_wall(t, d, 0.8, Model::Shelf(b)),
        RoomKind::Parlour if a < 0.55 => p.at_wall(t, d, 0.6, Model::Books(b % 3)),
        RoomKind::WebNest if a < 0.4 => {
            let (at, yaw) = on_wall(t, d, 0.55);
            p.put(Item::new(Model::Cocoon(1), at, yaw).moves(Motion::Sway));
        }
        _ => {}
    }
    match p.room.kind {
        RoomKind::Study if rich > 0 && dice(t, 12) < 0.45 => {
            let at = middle(t) + v(dice(t, 13) - 0.5, 2.0 + 0.5 * dice(t, 14), dice(t, 15) - 0.5);
            p.put(candle_light(Item::new(Model::FloatingCandle(b), at, a * 6.0).moves(Motion::Bob(0.12)), 0.3));
        }
        RoomKind::WebNest => {
            // Corners: two walls that meet.
            for (i, yaw) in [(0, -1.571), (1, 3.1416), (2, 1.571), (3, 0.0f32)] {
                if p.wall(t, SIDES[i]) && p.wall(t, SIDES[(i + 1) % 4]) {
                    p.put(Item::new(Model::CornerWeb, middle(t), yaw));
                }
            }
        }
        _ => {}
    }
}

/// Tiles nobody works on and nothing large stands on. `nr` counts them; `few`: the room has one large piece at most, so that what
/// belongs to its work must find a place here.
fn alone(p: &mut Plan, t: Tile, nr: usize, few: bool) {
    let (at, a) = (middle(t), dice(t, 20));
    let front = p.front(t);
    match p.room.kind {
        RoomKind::Forge if nr == 0 && few => p.put(Item::new(Model::Anvil(0), at, front).lit(1.1, ink(0xFF8A3A), 3.5, 0.5, 0.3)),
        RoomKind::Forge if nr % 4 == 1 => {
            p.put(Item::new(Model::Bellows, at, front));
            p.put(Item::new(Model::BellowsLid, at + v(0.0, 0.5, 0.0), front).moves(Motion::Breathe));
        }
        RoomKind::Forge if nr % 4 == 2 => p.put(Item::new(Model::Coal, at, a * 6.0)),
        RoomKind::Study if nr % 3 == 0 => p.put(Item::new(Model::Books(pick(t, 21, 3)), at, a * 6.0)),
        RoomKind::GuardPost if nr == 0 => brazier(at, 1, 1.0).into_iter().for_each(|i| p.put(i)),
        RoomKind::Parlour if nr == 0 && few => p.put(Item::new(Model::Forms(1), at, front)),
        RoomKind::Shrine if nr % 3 == 1 => p.put(candle_light(Item::new(Model::Candles(pick(t, 21, 3)), at, a * 6.0), 0.6)),
        RoomKind::Crypt if nr % 4 == 0 => p.put(Item::new(Model::GreenLamp, at, 0.3).lit(1.2, soul(), 6.0, 0.95, 0.2)),
        RoomKind::Crypt if a < 0.2 => p.put(Item::new(Model::Bones(pick(t, 21, 3)), at, a * 30.0)),
        RoomKind::WebNest if a < 0.2 => p.put(Item::new(Model::Spindle, at, a * 30.0).size(0.8)),
        RoomKind::DrillYard if nr % 6 == 3 => brazier(at, 2, 0.9).into_iter().for_each(|i| p.put(i)),
        _ => {}
    }
}

fn pool(p: &mut Plan, me: Keeper, rich: u8) {
    let room = p.room;
    let mut steps = 0;
    for t in room.tiles.iter().filter(|t| p.map[**t].seen.has(me)) {
        let mut rim = false;
        for d in SIDES {
            if !p.inside(*t, d) {
                rim = true;
                // Steps on the open sides, one in three.
                let open = !p.wall(*t, d);
                let model = if open && steps % 3 == 0 { Model::PoolSteps } else { Model::PoolRim };
                steps += usize::from(open);
                p.at_wall(*t, d, 1.0, model);
            }
        }
        let a = dice(*t, 30);
        if a < if rim { 0.35 } else { 0.6 } {
            let nr = pick(*t, 31, 3);
            let at = middle(*t) + v(dice(*t, 32) * 0.6 - 0.3, 0.14, dice(*t, 33) * 0.6 - 0.3);
            let mut lily = Item::new(Model::Lily(nr), at, a * 17.0).size(1.15);
            if rich > 0 {
                lily = lily.moves(Motion::Bob(0.012));
            }
            if nr > 0 {
                lily = lily.lit(0.5, if nr == 1 { ink(0xFF9CC8) } else { ink(0x7CF0E0) }, 4.5, 0.6, 0.1);
            }
            p.put(lily);
        }
    }
}

/// Bars where the cells are open, with one gate for every eight metres.
fn bars(p: &mut Plan, me: Keeper) {
    let room = p.room;
    let mut nr = 0;
    for t in room.tiles.iter().filter(|t| p.map[**t].seen.has(me)) {
        for d in SIDES {
            let Some(n) = p.next(*t, d) else { continue };
            if p.wall(*t, d) || p.inside(*t, d) || p.map[n].latch != Latch::None {
                continue;
            }
            p.at_wall(*t, d, 0.98, if nr % 4 == 0 { Model::CellGate } else { Model::Bars });
            nr += 1;
        }
    }
}
