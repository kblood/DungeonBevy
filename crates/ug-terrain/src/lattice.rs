//! Earth, rock and the raw floor: one bent net over the whole map. Every face asks the same function where a point of the net
//! lies, so there are no cracks, not even between chunks.

use crate::bits;
use crate::look::*;
use crate::vec::{TILE, Vec2, Vec3, WALL};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use ug_contract::Ground;
use ug_shape::{Ink, Shape, ink, shade};

/// Steps of the net along a tile, and rows up a wall.
pub const STEPS: i32 = 4;
const STEP: f32 = TILE / STEPS as f32;
pub const TOP: usize = 5;
const ROWS: [f32; TOP + 1] = [0.0, 0.46, 0.98, 1.46, 1.96, WALL];
/// How far each row lies back from the edge: the layers of the earth stand out in turn. The lowest never lies back.
const BACK: [f32; TOP + 1] = [-0.05, 0.05, -0.02, 0.09, 0.02, 0.17];

/// The tiles that touch a point of the net.
struct Around {
    solid: u8,
    open: u8,
    tiles: u8,
    /// Straight and smooth here: masonry or slabs begin.
    built: bool,
    laid: bool,
    rock: bool,
    shore: bool,
    plain: bool,
    /// Towards the solid ones.
    way: Vec2,
}
fn around(s: &Site, ix: i32, iz: i32) -> Around {
    let touch = |i: i32| {
        let t = i.div_euclid(STEPS);
        if i.rem_euclid(STEPS) == 0 { (t - 1, t) } else { (t, t) }
    };
    let ((x0, x1), (z0, z1)) = (touch(ix), touch(iz));
    let mut a = Around { solid: 0, open: 0, tiles: 0, built: false, laid: false, rock: false, shore: false, plain: false, way: Vec2::ZERO };
    let (mut wet, mut dry) = (false, false);
    for z in z0..=z1 {
        for x in x0..=x1 {
            let spot = s.at(x, z);
            a.tiles += 1;
            if spot.solid() {
                a.solid += 1;
                a.built |= spot.ground == Ground::Wall;
                a.rock |= spot.ground == Ground::Rock;
                a.plain |= s.plain(x, z);
                if x0 != x1 {
                    a.way.x += if x == x0 { -1.0 } else { 1.0 };
                }
                if z0 != z1 {
                    a.way.y += if z == z0 { -1.0 } else { 1.0 };
                }
            } else {
                a.open += 1;
                a.laid |= spot.ground == Ground::Land;
                wet |= spot.wet();
                dry |= !spot.wet();
            }
        }
    }
    a.shore = wet && dry;
    a
}

/// Where a point of the net lies.
pub fn point(s: &Site, ix: i32, row: usize, iz: i32) -> Vec3 {
    let a = around(s, ix, iz);
    let r = |k: i32| hash(ix, row as i32 * 8 + k, iz) - 0.5;
    let mut p = Vec3::new(ix as f32 * STEP, ROWS[row], iz as f32 * STEP);
    if a.open == 0 {
        if !a.plain && !a.built {
            let lumps = if a.rock { 0.5 } else { 0.2 };
            p += Vec3::new(r(0) * 0.24, (r(2) + 0.1) * lumps, r(1) * 0.24);
        }
    } else if a.solid == 0 {
        if a.shore {
            p += Vec3::new(r(0) * 0.36, -0.02, r(1) * 0.36);
        } else if !a.laid {
            p += Vec3::new(r(0) * 0.2, r(2) * 0.09 - 0.03, r(1) * 0.2);
        }
    } else if !a.built {
        let way = a.way.normalize_or_zero();
        let wild = if a.rock { 2.0 } else { 1.0 };
        let mut back = if row == 0 { BACK[0] - (r(0) + 0.5) * 0.08 } else { BACK[row] + r(0) * 0.14 * wild };
        if a.tiles == 4 && a.solid == 1 && row > 0 {
            back += 0.17;
        }
        if a.tiles == 4 && a.solid == 3 && row < TOP {
            back -= 0.15;
        }
        p.x += way.x * back;
        p.z += way.y * back;
        if row == TOP {
            p.y += -0.09 + r(1) * 0.12 * wild;
        } else if row > 0 {
            p.y += r(3) * 0.15 * wild;
        }
    }
    p
}

/// Earth from above.
const TURF: u32 = 0xA8744A;
const EARTH: [u32; TOP] = [0x6B4632, 0x9C6239, 0xB87B46, 0x8E5B39, 0xCB9150];
/// Ochre layers give a seam away before one sees the nuggets.
const ORE: [u32; TOP] = [0x6B4632, 0xC48A32, 0xB0713F, 0xD6A03C, 0xCB9150];
const ROCK: [u32; TOP] = [0x474B5D, 0x5D6379, 0x6D758E, 0x595F76, 0x818AA4];
/// Gems grow in dark violet slate.
const SLATE: [u32; TOP] = [0x3E3A58, 0x544E78, 0x655E90, 0x4D4870, 0x7A72A8];

/// Where the gold runs through its rock, 0 to 1: bands that wander on over the borders of tiles.
pub fn vein(x: f32, z: f32) -> f32 {
    let bend = (x * 0.9 + 1.7 * (z * 0.55).sin()).sin() * 0.9 + (z * 1.3 - x * 0.35).sin() * 0.6;
    let line = |v: f32| 1.0 - v.sin().abs();
    smooth(0.42, 0.82, line(x * 0.95 + z * 0.6 + bend).max(line(z * 1.05 - x * 0.5 + 2.0 + bend * 0.8)))
}

/// The rows of a wall are dark below and light at the rim.
pub fn row_shade(y: f32) -> f32 {
    0.62 + 0.46 * smooth(-0.3, 2.3, y)
}
fn wall_ink(s: &Site, ix: i32, row: usize, iz: i32, p: Vec3, c: Ink) -> Ink {
    let a = around(s, ix, iz);
    let corner = match (a.tiles, a.solid) {
        (4, 3) => 0.68,
        (4, 1) => 1.2,
        _ => 1.0,
    };
    let rim = if row == TOP { 1.18 } else { 1.0 };
    s.seen(p, c, row_shade(ROWS[row]) * corner * rim)
}

/// The colour of the top of solid ground: light at the edge of a room, dark behind it, so that rooms stand out.
pub fn top_shade(s: &Site, p: Vec3) -> f32 {
    let d = s.far(p, |spot| !spot.solid());
    0.50 + 0.38 * (1.0 - smooth(0.0, 0.9, d))
}

/// Sides and top of a solid tile that nobody fortified.
pub fn solid(s: &Site, x: i32, z: i32, into: &mut Shape) {
    let ground = s.at(x, z).ground;
    let layers = match ground {
        Ground::Rock => ROCK,
        Ground::Gold => ORE,
        Ground::Gems => SLATE,
        _ => EARTH,
    };
    if s.plain(x, z) {
        let at = |a: i32, b: i32| Vec3::new((x + a) as f32 * TILE, WALL, (z + b) as f32 * TILE);
        into.quad([at(0, 0), at(0, 1), at(1, 1), at(1, 0)], unseen(ink(TURF)));
        return;
    }
    for side in SIDES.iter().filter(|side| !s.solid(x + side.to.0, z + side.to.1)) {
        let (sx, sz) = ((x + side.start.0) * STEPS, (z + side.start.1) * STEPS);
        let at = |i: i32| (sx + side.along.0 * i, sz + side.along.1 * i);
        for i in 0..STEPS {
            let (a, b) = (at(i), at(i + 1));
            for row in 0..TOP {
                // Now and then a layer reaches into the next one.
                let chance = hash(a.0 * 3 + b.0, row as i32, a.1 * 3 + b.1);
                let layer = if chance < 0.12 { (row + 1).min(TOP - 1) } else { row };
                let c = shade(ink(layers[layer]), 0.88 + 0.24 * hash(a.0 + b.0, 40 + row as i32, a.1 + b.1));
                let corners = [(a, row), (b, row), (b, row + 1), (a, row + 1)];
                let p = corners.map(|(c, r)| point(s, c.0, r, c.1));
                let inks = std::array::from_fn(|k| wall_ink(s, corners[k].0.0, corners[k].1, corners[k].0.1, p[k], c));
                into.quad_of(p, inks);
            }
        }
    }
    let base = ink(match ground {
        Ground::Rock => 0x6D7690,
        Ground::Gold => 0x7E5A3E,
        Ground::Gems => 0x5F5888,
        _ => TURF,
    });
    let ore = ink(0xF7B733);
    for i in 0..STEPS {
        for j in 0..STEPS {
            let (a, b) = (x * STEPS + i, z * STEPS + j);
            let c = shade(base, 0.8 + 0.4 * hash(a, 77, b));
            let p = [(a, b), (a, b + 1), (a + 1, b + 1), (a + 1, b)].map(|(a, b)| point(s, a, TOP, b));
            let ink_of = |p: Vec3| if ground == Ground::Gold { mix(c, ore, 0.85 * vein(p.x, p.z)) } else { c };
            into.quad_of(p, p.map(|p| s.seen(p, ink_of(p), top_shade(s, p) * if ground == Ground::Gold { 1.25 } else { 1.0 })));
        }
    }
}

/// The floor as the digging left it.
pub fn path(s: &Site, x: i32, z: i32, into: &mut Shape) {
    for i in 0..STEPS {
        for j in 0..STEPS {
            let (a, b) = (x * STEPS + i, z * STEPS + j);
            let tone = hash(a, 91, b);
            let c = mix(ink(0x91674A), ink(if tone > 0.8 { 0x9A7350 } else { 0x7A543B }), tone);
            let p = [(a, b), (a, b + 1), (a + 1, b + 1), (a + 1, b)].map(|(a, b)| point(s, a, 0, b));
            into.quad_of(p, p.map(|p| s.seen(p, c, s.floor_shade(p))));
        }
    }
}

/// The bank of water or lava below the edge of the floor, seen from the wet tile.
pub fn bank(s: &Site, x: i32, z: i32, side: &Side, hot: bool, into: &mut Shape) {
    let (sx, sz) = ((x + side.start.0) * STEPS, (z + side.start.1) * STEPS);
    let (up, low) = (ink(if hot { 0x5A3226 } else { 0x5B4636 }), if hot { [1.6, 0.32, 0.04, 1.0] } else { ink(0x1B2C2E) });
    for i in 0..STEPS {
        let at = |i: i32| point(s, sx + side.along.0 * i, 0, sz + side.along.1 * i);
        let (a, b) = (at(i), at(i + 1));
        let down = Vec3::new(0.0, -0.8, 0.0) - side.out() * 0.22;
        let p = [b + down, a + down, a, b];
        into.quad_of(p, [low, low, up, up].map(|c| s.seen(a, c, 0.8)));
    }
}

/// Things that stick in earth, gold and gems, on sides and top.
pub fn dress(s: &Site, x: i32, z: i32, out: &mut Parts) {
    let spot = s.at(x, z);
    if !spot.seen {
        return;
    }
    let ground = spot.ground;
    for (nr, side) in SIDES.iter().enumerate() {
        if s.solid(x + side.to.0, z + side.to.1) {
            continue;
        }
        let (o, e, n) = (side.origin(x, z), side.right(), side.out());
        let r = |k: i32| hash(x * 5 + nr as i32, 200 + k, z);
        let on = |u: f32, y: f32| o + e * u + Vec3::Y * y;
        match ground {
            Ground::Gold => {
                // Two veins that wander across the face.
                for i in 0..17 {
                    let u = 0.1 + i as f32 * 0.112;
                    let wave = (u * 2.3 + r(0) * 6.0).sin() * 0.36;
                    let y = if i % 3 == 0 { 0.55 + r(1) * 0.3 - wave * 0.6 } else { 1.35 + r(2) * 0.4 + wave };
                    let at = on(u, y + (r(i + 10) - 0.5) * 0.28) + n * 0.02;
                    bits::gold(out, at, 0.07 + 0.11 * r(i + 30), x * 97 + z * 31 + i, s.sight(at));
                }
            }
            Ground::Gems => {
                for i in 0..5 {
                    let u = 0.3 + 1.4 * r(i + 10);
                    let at = on(u, 0.4 + 1.6 * r(i + 20)) - n * 0.12;
                    let lean = (n + e * (r(i + 30) - 0.5) * 1.2 + Vec3::Y * (r(i + 40) - 0.1)).normalize_or(n);
                    bits::crystal(&mut out.glow, at, lean, 0.45 + 0.45 * r(i + 50), 0.10 + 0.07 * r(i + 60), x + z + i);
                }
            }
            _ => {
                for i in 0..(r(3) * 3.4) as i32 {
                    let size = 0.10 + 0.17 * r(i + 20) * r(i + 21);
                    let at = on(0.25 + 1.5 * r(i + 30), 0.12 + 1.5 * r(i + 40)) - n * 0.03;
                    let c = if ground == Ground::Rock { 0x8D96B0 } else { 0xA3937F };
                    let c = s.seen(at, ink(c), row_shade(at.y));
                    bits::stone(&mut out.solid, at, size, x * 7 + z * 13 + i, c);
                }
                let beside = s.at(x + side.to.0, z + side.to.1);
                if beside.ground == Ground::Land && side.count(x, z).rem_euclid(5) == 2 && r(4) < 0.75 {
                    bits::torch(out, on(1.0, 1.28) + n * 0.02, n, beside.seen);
                }
            }
        }
    }
    let middle = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * TILE;
    let r = |k: i32| hash(x, 300 + k, z);
    let top = |a: f32, b: f32| middle + Vec3::new(a, WALL + 0.02, b);
    if ground == Ground::Gold {
        // Lumps half in the rock, only where a vein runs.
        for i in 0..26 {
            let at = top((r(i + 10) - 0.5) * 1.9, (r(i + 40) - 0.5) * 1.9);
            let rich = vein(at.x, at.z);
            if rich > 0.45 {
                let size = (0.08 + 0.15 * r(i + 70)) * (0.6 + 0.4 * rich);
                bits::gold(out, at - Vec3::Y * 0.03, size, x * 53 + z * 17 + i, s.sight(at));
            }
        }
    }
    if ground == Ground::Gems {
        for i in 0..6 {
            let (a, b) = ((r(i + 10) - 0.5) * 1.4, (r(i + 20) - 0.5) * 1.4);
            let lean = Vec3::new(a * 0.5, 1.0, b * 0.5).normalize();
            bits::crystal(&mut out.glow, top(a, b) - Vec3::Y * 0.1, lean, 0.35 + 0.55 * r(i + 30), 0.13, x + z + i);
        }
        out.lamps.push(LampAt { at: middle + Vec3::Y * 2.9, ink: ink(0x9FD8FF), reach: 6.5, power: 0.75, flicker: 0.12, flame: None });
    }
}

/// Rubble and small life on the raw floor.
pub fn litter(s: &Site, x: i32, z: i32, out: &mut Parts) {
    let r = |k: i32| hash(x, 400 + k, z);
    for i in 0..(r(0) * 5.5) as i32 {
        let at = Vec3::new(x as f32 * TILE + 0.15 + 1.7 * r(i * 2 + 1), 0.0, z as f32 * TILE + 0.15 + 1.7 * r(i * 2 + 2));
        let c = s.seen(at, ink(if r(i + 30) < 0.5 { 0x9A8470 } else { 0x7C6350 }), s.floor_shade(at));
        bits::stone(&mut out.solid, at, 0.05 + 0.11 * r(i + 40) * r(i + 41), x * 11 + z * 5 + i, c);
    }
    if r(60) < 0.09 {
        // Mushrooms like the foot of a wall.
        if let Some(side) = SIDES.iter().find(|side| s.solid(x + side.to.0, z + side.to.1)) {
            let foot = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * TILE + side.out() * 0.72;
            for i in 0..4 {
                let at = foot + side.right() * (r(i + 70) - 0.5) * 0.8 - side.out() * 0.25 * r(i + 80);
                bits::mushroom(out, at, 0.12 + 0.16 * r(i + 90), s.sight(at));
            }
        }
    }
}

/// The standard one guards against strangers and takes half the time of a chunk; here are only our own numbers.
#[derive(Default)]
struct Quick(u64);
impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_i32(i32::from(*b));
        }
    }
    fn write_i32(&mut self, i: i32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(i as u32)).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
}

/// Rounds the look of flat faces: normals of faces that meet in a place are drawn towards each other. `rest` are the faces of
/// the neighbours, so that the light does not break at the edge of a chunk.
pub fn soften(shape: &mut Shape, rest: &Shape, by: f32) {
    let near = |v: f32| (v * 128.0).round() as i32;
    let key = |p: &[f32; 3]| (near(p[0]), near(p[1]), near(p[2]));
    let mut sums: HashMap<(i32, i32, i32), Vec3, BuildHasherDefault<Quick>> = HashMap::default();
    sums.reserve(shape.places.len() / 3);
    for part in [&*shape, rest] {
        for (p, n) in part.places.iter().zip(&part.normals) {
            *sums.entry(key(p)).or_default() += Vec3::from(*n);
        }
    }
    for (p, n) in shape.places.iter().zip(&mut shape.normals) {
        let flat = Vec3::from(*n);
        let round = sums.get(&key(p)).map_or(flat, |sum| sum.normalize_or(flat));
        *n = flat.lerp(round, by).normalize_or(flat).into();
    }
}
