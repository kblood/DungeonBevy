//! What the terrain looks at when it is built: a small window of the map, colours, chance and shade. No engine in here.

use crate::vec::{TILE, Vec2, Vec3};
use ug_contract::{Ground, Keeper, Latch, Map, RoomKind, Tile};
use ug_shape::{Ink, ink, shade};

/// Tiles along a side of a chunk.
pub const CHUNK: i32 = 8;
const RIM: i32 = 3;
const WIDE: i32 = CHUNK + 2 * RIM;

/// 0 to 1, always the same for the same three numbers: nothing repeats, nothing jumps when a chunk is built again.
pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

pub fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
pub fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The colour of a keeper in trims, banners and signs. Keeper 0 is teal, so that his things stand out from all the lamplight.
pub fn owner_ink(k: Keeper) -> Ink {
    ink(match k.0 {
        0 => 0x22BFAE,
        1 => 0xD94436,
        2 => 0x9A5FE0,
        3 => 0xB9CC3A,
        4 => 0x5B8FF0,
        _ => 0x8A8078,
    })
}
/// The unseen: deep blue-brown. Not black, so that the light still finds its shape at the edge of what is known.
pub const DARK: Ink = [0.0085, 0.0072, 0.0135, 1.0];
/// So much of a colour is left where nobody has been.
const FAINT: f32 = 0.045;

/// How something of this colour looks where nobody has been.
pub fn unseen(c: Ink) -> Ink {
    [DARK[0] + c[0] * FAINT, DARK[1] + c[1] * FAINT, DARK[2] + c[2] * FAINT, c[3]]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub ground: Ground,
    pub owner: Keeper,
    pub seen: bool,
    pub door: bool,
    pub room: Option<RoomKind>,
    pub marked: bool,
}
impl Spot {
    pub const NOTHING: Spot =
        Spot { ground: Ground::Rock, owner: ug_contract::NOBODY, seen: false, door: false, room: None, marked: false };

    pub fn of(w: &ug_contract::World, t: Tile, me: Keeper) -> Spot {
        let map: &Map = &w.map;
        let cell = &map[t];
        let marked = cell.marked.has(me);
        // What nobody has seen gives nothing away: it is drawn as earth.
        if !cell.seen.has(me) {
            return Spot { ground: Ground::Earth, marked, ..Spot::NOTHING };
        }
        Spot {
            ground: cell.ground,
            owner: cell.owner,
            seen: true,
            door: cell.latch != Latch::None,
            room: cell.room.and_then(|id| w.rooms.get(id)).map(|r| r.kind),
            marked,
        }
    }
    pub fn solid(self) -> bool {
        !self.ground.open()
    }
    pub fn wet(self) -> bool {
        matches!(self.ground, Ground::Water | Ground::Lava | Ground::Bridge)
    }
}

/// A chunk with three tiles around it. Tiles and places are those of the whole map.
pub struct Site {
    pub x: i32,
    pub z: i32,
    spots: Vec<Spot>,
}
impl Site {
    /// The chunk that begins at tile `x`, `z`.
    pub fn new(x: i32, z: i32, of: impl Fn(i32, i32) -> Spot) -> Site {
        let spots = (0..WIDE * WIDE).map(|i| of(x - RIM + i % WIDE, z - RIM + i / WIDE)).collect();
        Site { x, z, spots }
    }
    pub fn at(&self, x: i32, z: i32) -> Spot {
        let (a, b) = (x - self.x + RIM, z - self.z + RIM);
        if (0..WIDE).contains(&a) && (0..WIDE).contains(&b) { self.spots[(b * WIDE + a) as usize] } else { Spot::NOTHING }
    }
    pub fn solid(&self, x: i32, z: i32) -> bool {
        self.at(x, z).solid()
    }
    /// Solid and unseen like all around it: one flat dark face is enough.
    pub fn plain(&self, x: i32, z: i32) -> bool {
        (-1..=1).all(|a| (-1..=1).all(|b| self.at(x + a, z + b).solid() && !self.at(x + a, z + b).seen))
    }
    /// How far a place is known, 0 to 1, soft over the width of a tile.
    pub fn sight(&self, p: Vec3) -> f32 {
        let (x, z) = (p.x / TILE - 0.5, p.z / TILE - 0.5);
        let (x0, z0) = (x.floor(), z.floor());
        let known = |a: i32, b: i32| f32::from(u8::from(self.at(x0 as i32 + a, z0 as i32 + b).seen));
        let north = known(0, 0) + (known(1, 0) - known(0, 0)) * (x - x0);
        let south = known(0, 1) + (known(1, 1) - known(0, 1)) * (x - x0);
        smooth(0.08, 0.85, north + (south - north) * (z - z0))
    }
    /// Metres to the nearest tile of a sort, at most one tile away; else 9.
    pub fn far(&self, p: Vec3, sort: impl Fn(Spot) -> bool) -> f32 {
        let (tx, tz) = ((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32);
        let mut best = 81.0_f32;
        for z in tz - 1..=tz + 1 {
            for x in tx - 1..=tx + 1 {
                if sort(self.at(x, z)) {
                    let low = Vec2::new(x as f32, z as f32) * TILE;
                    let there = Vec2::new(p.x, p.z);
                    best = best.min(there.distance_squared(there.clamp(low, low + Vec2::splat(TILE))));
                }
            }
        }
        best.sqrt()
    }
    /// Shade of a floor: dark along walls and in corners, so that depth reads without shadows.
    pub fn floor_shade(&self, p: Vec3) -> f32 {
        let d = self.far(p, |s| s.solid());
        0.60 + 0.40 * smooth(-0.15, 1.0, d)
    }
    /// A colour on the ground or a wall as it is seen there.
    pub fn seen(&self, p: Vec3, c: Ink, by: f32) -> Ink {
        mix(unseen(c), shade(c, by), self.sight(p))
    }
}

/// The four sides of a tile: where the neighbour is, where the lower edge begins (seen from the neighbour, going right),
/// and which way it goes. Edge, up and outwards are a right-handed set, so quads (start, end, end up, start up) are fronts.
pub struct Side {
    pub to: (i32, i32),
    pub start: (i32, i32),
    pub along: (i32, i32),
}
pub const SIDES: [Side; 4] = [
    Side { to: (0, 1), start: (0, 1), along: (1, 0) },
    Side { to: (1, 0), start: (1, 1), along: (0, -1) },
    Side { to: (0, -1), start: (1, 0), along: (-1, 0) },
    Side { to: (-1, 0), start: (0, 0), along: (0, 1) },
];
impl Side {
    pub fn out(&self) -> Vec3 {
        Vec3::new(self.to.0 as f32, 0.0, self.to.1 as f32)
    }
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.along.0 as f32, 0.0, self.along.1 as f32)
    }
    pub fn origin(&self, x: i32, z: i32) -> Vec3 {
        Vec3::new((x + self.start.0) as f32, 0.0, (z + self.start.1) as f32) * TILE
    }
    /// Counts along the wall, so that lamps and banners keep their distance.
    pub fn count(&self, x: i32, z: i32) -> i32 {
        if self.along.0 != 0 { x } else { z }
    }
}

/// What a chunk is made of, by material.
#[derive(Default)]
pub struct Parts {
    /// Earth, stone, wood, cloth.
    pub solid: ug_shape::Shape,
    pub metal: ug_shape::Shape,
    /// Shines by itself.
    pub glow: ug_shape::Shape,
    pub water: ug_shape::Shape,
    pub lava: ug_shape::Shape,
    /// Light that dances on water and lava.
    pub glint: ug_shape::Shape,
    pub lamps: Vec<LampAt>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampAt {
    pub at: Vec3,
    pub ink: Ink,
    pub reach: f32,
    pub power: f32,
    pub flicker: f32,
    /// Where a flame burns that belongs to it.
    pub flame: Option<Vec3>,
}
