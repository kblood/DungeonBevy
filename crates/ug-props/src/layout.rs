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
        if kind == RoomKind::Pool {
            continue;
        }
        let quarter = match kind {
            RoomKind::Den => 0,
            RoomKind::GuardPost => pick(*t, 1, 2) * 2,
            _ => pick(*t, 1, 4),
        };
        p.put(Item::new(Model::Floor(kind, pick(*t, 2, 3)), middle(*t), f32::from(quarter) * std::f32::consts::FRAC_PI_2));
    }
    for (nr, t) in large.iter().enumerate().filter(|(_, t)| map[**t].seen.has(me)) {
        fitting(&mut p, *t, nr);
    }
    let few = large.len() < 2;
    // In a narrow room every tile is at a wall; else what stands alone keeps to the middle.
    let middle_tile = |p: &Plan, t: Tile| SIDES.iter().all(|d| !p.wall(t, *d));
    let narrow = !room.tiles.iter().any(|t| middle_tile(&p, *t) && !p.is_fitting(*t) && !p.is_spot(*t));
    let (mut free, mut along) = (0, 0);
    for t in room.tiles.iter().filter(seen) {
        if p.is_fitting(*t) {
            hang(&mut p, *t, owner);
            continue;
        }
        edge(&mut p, *t, owner, rich, &mut along);
        if !p.is_spot(*t) && (narrow || middle_tile(&p, *t)) {
            alone(&mut p, *t, free, few);
            free += 1;
        }
    }
    for (nr, at) in knots(&p, me, 0).into_iter().enumerate() {
        between(&mut p, at, nr, owner);
    }
    if matches!(kind, RoomKind::Larder | RoomKind::Forge | RoomKind::Parlour) {
        for (nr, at) in knots(&p, me, 1).into_iter().enumerate() {
            beside(&mut p, at, nr);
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
        RoomKind::Larder if nr == 0 => {
            p.put(Item::new(Model::Pot, at, 0.4).lit(1.5, lamp_warm(), 7.5, 1.2, 0.4));
            smoke(p, at + v(0.0, 1.05, 0.0), 1, 4, 1.7);
        }
        RoomKind::Larder => p.put(Item::new(Model::Mushrooms((nr % 4) as u8), at, dice(t, 3) * 6.0)),
        RoomKind::DrillYard => p.put(Item::new(Model::Dummy(alt), at, front).moves(Motion::Sway)),
        RoomKind::Study => p.put(candle_light(Item::new(Model::Desk(alt), at, front), 1.5)),
        RoomKind::Forge if nr == 0 => p.put(Item::new(Model::Furnace, at, front).lit(1.2, ink(0xFF7A2A), 9.0, 1.6, 0.35)),
        RoomKind::Forge => p.put(Item::new(Model::Anvil((nr % 2) as u8), at, front).lit(1.1, ink(0xFF8A3A), 3.5, 0.5, 0.3)),
        RoomKind::GuardPost if nr == 0 => {
            p.put(Item::new(Model::Rug(4), at, 0.3));
            p.put(candle_light(Item::new(Model::GuardTable, at, front), 1.6));
            for (i, a) in [0.5f32, 2.3, 4.4].into_iter().enumerate() {
                p.put(Item::new(Model::Stool, at + v(a.sin() * 0.82, 0.0, a.cos() * 0.78), i as f32));
            }
        }
        RoomKind::GuardPost => brazier(at, alt, 1.0).into_iter().for_each(|i| p.put(i)),
        RoomKind::WebNest if nr % 2 == 0 => {
            p.put(Item::new(Model::Cocoon(alt), at, dice(t, 3) * 6.0).moves(Motion::Sway).lit(1.3, ink(0xC9A0FF), 5.0, 0.55, 0.1));
        }
        RoomKind::WebNest => p.put(Item::new(Model::Spindle, at, front)),
        RoomKind::Shrine if nr == 0 => {
            p.put(Item::new(Model::Rug(3), at, 0.0).size(1.15));
            p.put(Item::new(Model::Idol, at, front).lit(1.9, ink(0xE08CFF), 8.0, 1.3, 0.25));
        }
        RoomKind::Shrine => p.put(candle_light(Item::new(Model::Candles(alt), at, front), 0.7).size(1.3)),
        RoomKind::Crypt => {
            let yaw = p.some_wall(t).map_or(f32::from(pick(t, 4, 2)) * 1.571, |(x, z)| look(-x as f32, -z as f32));
            p.put(Item::new(Model::Coffin(pick(t, 5, 3)), at - v(0.12, 0.0, 0.0), yaw));
        }
        RoomKind::Parlour if nr % 3 == 0 => chair(p, at, front),
        RoomKind::Parlour if nr % 3 == 1 => tickler(p, at, front),
        RoomKind::Parlour => p.put(Item::new(Model::Forms(0), at, front)),
        // Beds and pallets change with those who live there.
        RoomKind::Den | RoomKind::Cells | RoomKind::Core | RoomKind::Gate | RoomKind::Vault | RoomKind::Pool => {}
    }
}
fn chair(p: &mut Plan, at: Vec3, front: f32) {
    p.put(Item::new(Model::Rug(0), at, 0.0));
    p.put(Item::new(Model::Chair, at, front).lit(2.3, ink(0xFFB0A0), 6.0, 1.0, 0.1));
    let turn = ry(front);
    feather(p, at + turn * v(0.86, 0.0, 0.42), front);
}
fn feather(p: &mut Plan, at: Vec3, front: f32) {
    let turn = ry(front);
    p.put(Item::new(Model::FeatherStand, at, front));
    p.put(Item::new(Model::Feather, at + turn * v(-0.68, 1.42, 0.0), front).moves(Motion::Tickle));
}

fn tickler(p: &mut Plan, at: Vec3, front: f32) {
    p.put(Item::new(Model::TickleStand, at, front));
    p.put(Item::new(Model::TickleRotor, at + v(0.0, 1.05, 0.0), front).moves(Motion::Roll(2.6)));
}
/// Breaths that rise one after another: 0 steam, 1 from the pot, 2 incense.
fn smoke(p: &mut Plan, at: Vec3, nr: u8, many: u32, high: f32) {
    for i in 0..many {
        // Items take their time from their turn, so each has another one.
        p.put(Item::new(Model::Puff(nr), at, i as f32 * 2.7 / many as f32).size(1.1).moves(Motion::Rise(high)));
    }
}

/// Where a tile between four others leaves room for something: every second corner that four tiles of the room share (`odd`: the
/// others). The first is the one nearest to the middle.
fn knots(p: &Plan, me: Keeper, odd: u8) -> Vec<Vec3> {
    let Some(first) = p.room.tiles.first() else { return Vec::new() };
    let sum: Vec3 = p.room.tiles.iter().map(|t| middle(*t)).sum();
    let heart = sum / p.room.tiles.len() as f32;
    let mut all: Vec<Vec3> = p
        .room
        .tiles
        .iter()
        .filter(|t| (t.x ^ t.y ^ first.x ^ first.y) & 1 == odd && p.map[**t].seen.has(me))
        .filter(|t| [(1, 0), (0, 1), (1, 1)].iter().all(|d| p.inside(**t, *d)))
        .map(|t| middle(*t) + v(1.0, 0.0, 1.0))
        .collect();
    all.sort_by(|a, b| a.distance_squared(heart).total_cmp(&b.distance_squared(heart)));
    all
}
/// Smaller things on the corners in between, for rooms that live from being full.
fn beside(p: &mut Plan, at: Vec3, nr: usize) {
    let (alt, turn) = ((nr % 4) as u8, nr as f32 * 1.7);
    if p.room.kind == RoomKind::Parlour {
        if nr % 8 == 2 {
            p.put(Item::new(Model::SurpriseBox, at, 0.4));
            p.put(Item::new(Model::Surprise, at + v(0.0, 0.62, 0.0), 0.4).moves(Motion::Swing(0.2)));
        }
        return;
    }
    let (model, size) = match (p.room.kind, nr % 4) {
        (RoomKind::Larder, 0) => (Model::Roots(alt), 0.8),
        (RoomKind::Larder, 1) => (Model::Crates(2), 0.85),
        (RoomKind::Larder, 2) => (Model::Sacks(alt), 0.9),
        (RoomKind::Larder, _) => (Model::Stores(1), 0.8),
        (_, 0 | 2) => (Model::Coal, 0.65),
        (_, 1) => (Model::ForgePiece(3), 0.9),
        _ => (Model::Crates(0), 0.85),
    };
    p.put(Item::new(model, at, turn).size(size));
}
/// What stands there. The first is the piece one remembers the room by.
fn between(p: &mut Plan, at: Vec3, nr: usize, owner: u8) {
    let (alt, turn) = ((nr % 4) as u8, nr as f32 * 2.1 + 0.5);
    match p.room.kind {
        RoomKind::Larder => match nr % 5 {
            0 | 3 => p.put(candle_light(Item::new(Model::RoundTable(1), at, turn).size(1.25), 1.7)),
            2 => p.put(Item::new(Model::Mushrooms(alt), at, turn).size(0.72)),
            _ => p.put(Item::new(Model::Sacks(alt), at, turn).size(1.3)),
        },
        RoomKind::DrillYard => p.put(Item::new(Model::YardPiece(alt), at, turn).size(0.95)),
        RoomKind::Study if nr == 0 => {
            p.put(Item::new(Model::Rug(1), at, 0.0));
            p.put(Item::new(Model::Orrery, at, 0.0).lit(1.7, ink(0xFFC46A), 7.0, 1.2, 0.05));
            p.put(Item::new(Model::OrreryArms(0), at + v(0.0, 1.3, 0.0), 0.0).moves(Motion::Spin(0.5)));
            p.put(Item::new(Model::OrreryArms(1), at + v(0.0, 1.3, 0.0), 1.0).moves(Motion::Spin(-0.27)));
        }
        RoomKind::Study if nr % 3 == 1 => p.put(Item::new(Model::Lectern, at, 0.4).lit(1.4, ink(0x7AB4FF), 4.5, 0.7, 0.05)),
        RoomKind::Study => p.put(Item::new(Model::Books(alt % 3), at, turn)),
        RoomKind::Forge => {
            let item = Item::new(Model::ForgePiece(alt), at, turn).size(1.2);
            p.put(if alt == 0 { item.lit(0.7, ink(0xFF8A3A), 4.0, 0.7, 0.15) } else { item });
        }
        RoomKind::GuardPost if nr == 0 => {
            p.put(Item::new(Model::BellFrame, at, 0.35));
            p.put(Item::new(Model::Bell, at + v(0.0, 1.74, 0.0), 0.35).moves(Motion::Swing(0.09)));
        }
        RoomKind::GuardPost if nr % 3 == 1 => p.put(candle_light(Item::new(Model::Crates(1), at, turn), 0.9)),
        RoomKind::GuardPost => p.put(Item::new(if nr % 3 == 2 { Model::YardPiece(3) } else { Model::Spears(owner) }, at, turn)),
        RoomKind::WebNest if nr == 0 => {
            p.put(Item::new(Model::SilkMound, at, 0.3).size(0.9).lit(1.1, ink(0xB890FF), 7.5, 1.3, 0.05));
            p.put(Item::new(Model::Eggs, at, 0.3).size(0.9).moves(Motion::Beat(0.5)));
        }
        RoomKind::WebNest => p.put(Item::new(Model::SilkPost(alt), at, turn)),
        RoomKind::Shrine if nr == 0 => {
            p.put(Item::new(Model::Incense, at, 0.0));
            smoke(p, at + v(0.0, 0.7, 0.0), 2, 3, 1.8);
        }
        RoomKind::Shrine => p.put(candle_light(Item::new(Model::Pillar(alt % 2), at, turn), 2.0)),
        RoomKind::Parlour if nr == 0 => p.put(Item::new(Model::ParlourLamp, at, 0.0).lit(1.5, ink(0xFFA878), 7.5, 1.3, 0.03)),
        RoomKind::Parlour if nr % 2 == 1 => {
            p.put(Item::new(Model::RoundTable(0), at, turn));
            smoke(p, at + ry(turn) * v(0.26, 0.85, 0.0), 0, 2, 0.6);
        }
        RoomKind::Parlour if nr % 4 == 2 => p.put(Item::new(Model::ParlourLamp, at, 0.0).lit(1.5, ink(0xFFA878), 6.0, 0.9, 0.03)),
        RoomKind::Parlour => {
            // Turned to whoever looks from the south.
            p.put(Item::new(Model::Gramophone, at, 0.5));
            p.put(Item::new(Model::Record, at + ry(0.5) * v(0.12, 0.86, 0.08), 0.0).moves(Motion::Spin(3.4)));
        }
        RoomKind::Den if nr % 2 == 0 => p.put(candle_light(Item::new(Model::RoundTable(2), at, turn), 1.0)),
        // Before there is any gold one still sees what the room is for. Later the hoard swallows it.
        RoomKind::Vault if nr % 3 == 0 => p.put(Item::new(Model::Chest(nr == 0), at, 0.3)),
        // Heaps, coffins and cages fill these.
        _ => {}
    }
}

/// Whether the walls of the terrain have a torch there (see its `masonry`): nothing tall in front of a flame.
fn torch(t: Tile, d: Side) -> bool {
    (if d.0 == 0 { t.x } else { t.y }) % 4 == 1
}
/// What hangs flat on the walls that have nothing standing before them.
fn hang(p: &mut Plan, t: Tile, owner: u8) {
    for d in SIDES {
        if p.wall(t, d) {
            hang_on(p, t, d, owner);
        }
    }
}
fn hang_on(p: &mut Plan, t: Tile, d: Side, owner: u8) {
    if torch(t, d) {
        return;
    }
    let nr = 60 + (d.0 + 2 * d.1 + 2) as u32;
    let (a, b) = (dice(t, nr), pick(t, nr + 10, 4));
    let (model, gap) = match p.room.kind {
        RoomKind::Larder => (Model::Hams(b), 0.92),
        RoomKind::Forge => (Model::Chains(b % 3), 0.93),
        RoomKind::GuardPost if a < 0.7 => (Model::Arms(owner), 0.95),
        RoomKind::DrillYard if a < 0.4 => (Model::Arms(owner), 0.95),
        RoomKind::WebNest => (Model::WallWeb(b), 0.97),
        RoomKind::Shrine if a < 0.75 => (Model::Drape, 0.95),
        RoomKind::Parlour if a < 0.7 => (Model::Portrait(b), 0.94),
        RoomKind::Den if a < 0.5 => (Model::Socks(b), 0.95),
        RoomKind::Cells if a < 0.4 => {
            let (at, yaw) = on_wall(t, d, 0.94);
            let light = at + ry(yaw) * v(0.0, 0.0, 0.9);
            p.put(Item::new(Model::Window, at, yaw));
            // The lamp of the beam stands where the beam falls.
            p.put(Item::new(Model::Tick(9), light - v(0.0, 0.3, 0.0), yaw).size(0.01).lit(1.6, ink(0x9CC4FF), 6.0, 1.1, 0.0));
            return;
        }
        RoomKind::Cells => (Model::Shackles, 0.95),
        _ => return,
    };
    p.at_wall(t, d, gap, model);
}

/// Things along the walls: they may stand behind a place where somebody works. `along` counts the tiles that got something.
fn edge(p: &mut Plan, t: Tile, owner: u8, rich: u8, along: &mut usize) {
    let kind = p.room.kind;
    let mut stands = None;
    if let Some(d) = p.some_wall(t) {
        let low = torch(t, d);
        let b = pick(t, 11, 4);
        let nr = *along;
        let piece = match kind {
            RoomKind::Vault => match nr % 4 {
                0 => Some((Model::Chest(true), 0.6)),
                1 => Some((Model::Bullion(1), 0.66)),
                2 => Some((Model::Chest(false), 0.62)),
                _ => Some((Model::Bullion(0), 0.62)),
            },
            RoomKind::Larder if low => Some((if nr % 2 == 0 { Model::Stores(b % 2) } else { Model::Sacks(b) }, 0.58)),
            RoomKind::Larder => match nr % 4 {
                0 | 2 => Some((Model::Pantry(b), 0.76)),
                1 => Some((Model::Stores((nr / 4 % 2) as u8), 0.62)),
                _ => Some((Model::Roots(b), 0.74)),
            },
            RoomKind::DrillYard if low => Some((Model::YardPiece(1 + b % 3), 0.55)),
            RoomKind::DrillYard => match nr % 3 {
                0 => Some((Model::Rack(b), 0.84)),
                1 => Some((Model::Target(b % 3), 0.68)),
                _ => None,
            },
            RoomKind::Study if low => Some((Model::Books(b % 3), 0.55)),
            RoomKind::Study => Some((Model::Shelf(b), 0.8)),
            RoomKind::Forge => match nr % 4 {
                0 => Some((Model::ForgePiece(3), 0.52)),
                1 => Some((Model::Coal, 0.5)),
                2 if !low => Some((Model::ForgePiece(1), 0.6)),
                _ => None,
            },
            RoomKind::GuardPost => match nr % 4 {
                0 if !low => Some((Model::Spears(owner), 0.66)),
                3 if !low => Some((Model::Rack(b), 0.84)),
                0 | 3 => Some((Model::YardPiece(3), 0.6)),
                1 => Some((Model::Crates(b % 3), 0.55)),
                2 => {
                    let (at, _) = on_wall(t, d, 0.5);
                    brazier(at, b, 0.85).into_iter().for_each(|i| p.put(i));
                    None
                }
                _ => None,
            },
            RoomKind::Shrine => match nr % 4 {
                0 => {
                    let (at, yaw) = on_wall(t, d, 0.58);
                    p.put(candle_light(Item::new(Model::Candles(b % 3), at, yaw).size(1.25), 0.8));
                    None
                }
                2 => Some((Model::Bones(3), 0.66)),
                _ => None,
            },
            RoomKind::Crypt if low || nr % 3 != 0 => Some((Model::Grave(b % 3), 0.74)),
            RoomKind::Crypt => {
                let (at, yaw) = on_wall(t, d, 0.8);
                p.put(Item::new(Model::Skulls(b), at, yaw).lit(1.0, ink(0xA8F0B0), 4.5, 0.6, 0.3));
                None
            }
            // Cages stand on the places of the captives.
            RoomKind::Cells if p.is_spot(t) => None,
            RoomKind::Cells => match nr % 4 {
                1 => Some((Model::Forgotten, 0.6)),
                3 if !low => Some((Model::Keys, 0.94)),
                _ => None,
            },
            RoomKind::Parlour => match nr % 5 {
                0 if !low => Some((Model::Maiden, 0.66)),
                1 if !low => {
                    let (at, yaw) = on_wall(t, d, 0.78);
                    p.put(Item::new(Model::Pendulum, at + v(0.0, 1.36, 0.0), yaw).moves(Motion::Swing(0.17)));
                    Some((Model::Clock, 0.78))
                }
                2 if !low => Some((Model::Shelf(b), 0.8)),
                3 => Some((Model::Books(b % 3), 0.6)),
                4 => Some((Model::Crates(0), 0.6)),
                _ => None,
            },
            RoomKind::WebNest if nr % 3 == 0 => {
                let (at, yaw) = on_wall(t, d, 0.5);
                p.put(Item::new(Model::Cocoon(b % 3), at, yaw).moves(Motion::Sway));
                None
            }
            RoomKind::Gate if nr % 2 == 0 => {
                let (at, yaw) = on_wall(t, d, 0.55);
                p.put(Item::new(Model::GateStone(b), at, yaw).lit(0.9, ink(0x9A7CFF), 4.5, 0.6, 0.05));
                None
            }
            _ => None,
        };
        *along += 1;
        if let Some((model, gap)) = piece {
            stands = Some(d);
            p.at_wall(t, d, gap, model);
        }
    }
    for d in SIDES {
        if p.wall(t, d) && stands != Some(d) {
            hang_on(p, t, d, owner);
        }
    }
    let (a, b) = (dice(t, 10), pick(t, 11, 4));
    match kind {
        RoomKind::Study if rich > 0 && dice(t, 12) < 0.45 => {
            let at = middle(t) + v(dice(t, 13) - 0.5, 2.0 + 0.5 * dice(t, 14), dice(t, 15) - 0.5);
            p.put(Item::new(Model::FloatingCandle(b), at, a * 6.0).moves(Motion::Bob(0.12)));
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

/// Tiles in the middle that nobody works on and nothing large stands on. `nr` counts them; `few`: the room has one large piece at
/// most, so that what belongs to its work must find a place here.
fn alone(p: &mut Plan, t: Tile, nr: usize, few: bool) {
    let (at, a) = (middle(t), dice(t, 20));
    let front = p.front(t);
    match p.room.kind {
        RoomKind::Forge if nr == 0 && few => p.put(Item::new(Model::Anvil(0), at, front).lit(1.1, ink(0xFF8A3A), 3.5, 0.5, 0.3)),
        RoomKind::Forge if nr % 4 == 1 => {
            p.put(Item::new(Model::Bellows, at, front));
            p.put(Item::new(Model::BellowsLid, at + v(0.0, 0.5, 0.0), front).moves(Motion::Breathe));
        }
        RoomKind::Study if nr % 4 == 0 => p.put(candle_light(Item::new(Model::Desk(2), at, front), 1.5)),
        RoomKind::Study if nr % 4 == 2 => p.put(Item::new(Model::Books(pick(t, 21, 3)), at, a * 6.0)),
        RoomKind::Parlour if nr == 0 && few => tickler(p, at, front),
        RoomKind::Parlour if nr == 1 && few => p.put(Item::new(Model::Forms(1), at, front)),
        RoomKind::Crypt if nr % 3 == 0 => p.put(Item::new(Model::GreenLamp, at, 0.3).lit(1.3, soul(), 7.0, 1.1, 0.2)),
        RoomKind::Crypt if a < 0.4 => p.put(Item::new(Model::Bones(pick(t, 21, 3)), at, a * 30.0)),
        RoomKind::WebNest if nr % 3 == 1 => p.put(Item::new(Model::Spindle, at, a * 30.0).size(0.9)),
        RoomKind::DrillYard if nr % 3 < 2 => p.put(Item::new(Model::Dummy(1 + (nr % 3) as u8), at, front).moves(Motion::Sway)),
        RoomKind::DrillYard => brazier(at, 2, 0.9).into_iter().for_each(|i| p.put(i)),
        _ => {}
    }
}

/// Whether a cage on this tile has a wall behind it, and its turn: the gate looks away from the wall, else into the room.
pub fn cage_place(map: &Map, room: &Room, t: Tile) -> (bool, f32) {
    let p = Plan { map, room, large: Vec::new(), out: Vec::new() };
    // North first: from the south one looks into it.
    for (x, z) in SIDES {
        if p.wall(t, (x, z)) && !p.wall(t, (-x, -z)) {
            return (true, look(-x as f32, -z as f32));
        }
    }
    (false, 0.0)
}

fn pool(p: &mut Plan, me: Keeper, rich: u8) {
    let room = p.room;
    let mut steps = 0;
    let fountain = knots(p, me, 0).first().copied();
    if let Some(at) = fountain {
        p.put(Item::new(Model::Fountain, at, 0.35).lit(1.9, ink(0x7CF0E8), 8.0, 1.2, 0.08));
        p.put(Item::new(Model::Jet, at + v(0.0, 1.56, 0.06), 0.0).moves(Motion::Gush));
    }
    for (nr, t) in room.tiles.iter().enumerate().filter(|(_, t)| p.map[**t].seen.has(me)) {
        let mut rim = 0;
        for (i, d) in SIDES.into_iter().enumerate() {
            if !p.inside(*t, d) {
                rim |= 1 << i;
                // Steps on the open sides, one in three.
                let open = !p.wall(*t, d);
                let model = if open && steps % 3 == 0 { Model::PoolSteps } else { Model::PoolRim };
                steps += usize::from(open);
                p.at_wall(*t, d, 1.0, model);
            }
        }
        let at = middle(*t);
        p.put(Item::new(Model::PoolTile(rim, pick(*t, 2, 3)), at, 0.0));
        p.put(Item::new(Model::Ripples(pick(*t, 3, 3)), at + v(0.0, 0.165, 0.0), f32::from(pick(*t, 4, 4)) * 1.571).size(0.96).moves(Motion::Drift));
        if rich > 0 && nr % 3 == 1 {
            smoke(p, at + v(0.3, 0.3, 0.0), 0, 2, 1.3);
        }
        if nr % 7 == 5 {
            let duck = Item::new(Model::Duck, at + v(0.2, 0.12, 0.3), dice(*t, 34) * 6.0).size(1.2);
            p.put(if rich > 0 { duck.moves(Motion::Bob(0.02)) } else { duck });
        } else if dice(*t, 30) < 0.45 && fountain.is_none_or(|f| f.distance(at) > 1.0) {
            let nr = pick(*t, 31, 3);
            let at = at + v(dice(*t, 32) * 0.6 - 0.3, 0.17, dice(*t, 33) * 0.6 - 0.3);
            let mut lily = Item::new(Model::Lily(nr), at, dice(*t, 30) * 17.0).size(1.15);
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
