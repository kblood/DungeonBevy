//! Claimed floors in patterns of slabs, borders and signs of the owner, bridges.

use crate::look::*;
use crate::vec::{Quat, TILE, Vec3};
use ug_contract::{Ground, NOBODY, RoomKind};
use ug_shape::{Ink, ink, shade};

type Rect = (f32, f32, f32, f32);
/// Slabs of a tile, in sixths of its width: x, z, wide, long.
const SQUARES: &[Rect] = &[(0.0, 0.0, 3.0, 3.0), (3.0, 0.0, 3.0, 3.0), (0.0, 3.0, 3.0, 3.0), (3.0, 3.0, 3.0, 3.0)];
const WHEEL: &[Rect] = &[(0.0, 0.0, 4.0, 2.0), (4.0, 0.0, 2.0, 4.0), (2.0, 4.0, 4.0, 2.0), (0.0, 2.0, 2.0, 4.0), (2.0, 2.0, 2.0, 2.0)];
const BRICKS: &[Rect] = &[
    (0.0, 0.0, 3.4, 1.5),
    (3.4, 0.0, 2.6, 1.5),
    (0.0, 1.5, 1.8, 1.5),
    (1.8, 1.5, 4.2, 1.5),
    (0.0, 3.0, 3.0, 1.5),
    (3.0, 3.0, 3.0, 1.5),
    (0.0, 4.5, 2.2, 1.5),
    (2.2, 4.5, 3.8, 1.5),
];
const MIXED: &[Rect] = &[(0.0, 0.0, 4.0, 4.0), (4.0, 0.0, 2.0, 2.0), (4.0, 2.0, 2.0, 2.0), (0.0, 4.0, 2.0, 2.0), (2.0, 4.0, 4.0, 2.0)];
const SMALL: &[Rect] = &[
    (0.0, 0.0, 2.0, 2.0),
    (2.0, 0.0, 2.0, 2.0),
    (4.0, 0.0, 2.0, 2.0),
    (0.0, 2.0, 2.0, 2.0),
    (2.0, 2.0, 2.0, 2.0),
    (4.0, 2.0, 2.0, 2.0),
    (0.0, 4.0, 2.0, 2.0),
    (2.0, 4.0, 2.0, 2.0),
    (4.0, 4.0, 2.0, 2.0),
];
const PLANKS: &[Rect] = &[(0.0, 0.0, 6.0, 1.2), (0.0, 1.2, 6.0, 1.2), (0.0, 2.4, 6.0, 1.2), (0.0, 3.6, 6.0, 1.2), (0.0, 4.8, 6.0, 1.2)];

/// Pattern and two colours of the floor of a room; furniture stands on it.
fn style(room: Option<RoomKind>) -> Option<(&'static [Rect], u32, u32)> {
    Some(match room? {
        RoomKind::Core => (MIXED, 0x8A5A46, 0xA9714F),
        RoomKind::Gate => (WHEEL, 0x54658C, 0x6B7FA8),
        RoomKind::Vault => (SQUARES, 0xA08449, 0x86703F),
        RoomKind::Den => (PLANKS, 0x8C5F3A, 0x79502F),
        RoomKind::Larder => (SMALL, 0xB3A987, 0x7F8F62),
        RoomKind::DrillYard => (BRICKS, 0xA98A5A, 0x967748),
        RoomKind::Study => (SMALL, 0x4F6388, 0xA39A86),
        RoomKind::Forge => (SQUARES, 0x5D5450, 0x6E5F55),
        RoomKind::GuardPost => (BRICKS, 0x8B4F45, 0x7C7068),
        RoomKind::Pool => (SMALL, 0x4B9490, 0x6FAFA3),
        RoomKind::WebNest => (MIXED, 0x7A7288, 0x655D74),
        RoomKind::Shrine => (WHEEL, 0xA793B8, 0x7D6A98),
        RoomKind::Crypt => (MIXED, 0x6B7A78, 0x586664),
        RoomKind::Cells => (SQUARES, 0x676A72, 0x565961),
        RoomKind::Parlour => (SMALL, 0xB2566A, 0xC9B79A),
    })
}

pub fn land(s: &Site, x: i32, z: i32, out: &mut Parts) {
    let spot = s.at(x, z);
    let r = |k: i32| hash(x, 700 + k, z);
    let corner = Vec3::new(x as f32, 0.0, z as f32) * TILE;
    let trim = owner_ink(spot.owner);
    let sign = spot.room.is_none() && spot.owner != NOBODY && (x + 2 * z).rem_euclid(5) == 0;

    let grout = [(0.0, 0.0), (0.0, TILE), (TILE, TILE), (TILE, 0.0)].map(|(a, b)| corner + Vec3::new(a, -0.045, b));
    out.solid.quad_of(grout, grout.map(|p| s.seen(p, ink(0x2C2523), s.floor_shade(p))));

    let (slabs, one, two) = match style(spot.room) {
        Some(style) => style,
        None if sign => (WHEEL, 0x8F7F6C, 0x7A6D61),
        None => ([SQUARES, BRICKS, MIXED, SQUARES, WHEEL][(r(0) * 5.0) as usize % 5], 0x8A7B69, 0x716559),
    };
    // Turning the pattern doubles the variants; planks lie all one way.
    let turned = r(1) < 0.5 && spot.room != Some(RoomKind::Den);
    let u = TILE / 6.0;
    for (i, &(a, b, w, l)) in slabs.iter().enumerate() {
        let (a, b, w, l) = if turned { (b, a, l, w) } else { (a, b, w, l) };
        let (low, high) = (corner + Vec3::new(a, 0.0, b) * u, corner + Vec3::new(a + w, 0.0, b + l) * u);
        let k = 20 + i as i32;
        let checker = slabs.len() == SMALL.len();
        let two_tone = if checker { ((i as i32 + x + z) % 2) as f32 } else { r(k) };
        let mut c = mix(ink(one), ink(two), two_tone);
        c = shade(mix(c, trim, if spot.room.is_none() { 0.10 } else { 0.0 }), 0.9 + 0.2 * r(k + 20));
        let sunk = if spot.room.is_none() { r(k + 40) * 0.018 } else { 0.0 };
        slab(s, low, high, -sunk, c, out);
    }
    if sign {
        emblem(s, corner + Vec3::new(1.0, 0.0, 1.0), spot.owner.0, trim, out);
    }
    if spot.owner != NOBODY {
        border(s, x, z, trim, out);
    }
}

/// A slab with slanted edges.
fn slab(s: &Site, low: Vec3, high: Vec3, y: f32, c: Ink, out: &mut Parts) {
    let (gap, slant, deep) = (0.014, 0.045, Vec3::Y * -0.045);
    let ring = |by: f32, y: f32| {
        [
            Vec3::new(low.x + by, y, low.z + by),
            Vec3::new(low.x + by, y, high.z - by),
            Vec3::new(high.x - by, y, high.z - by),
            Vec3::new(high.x - by, y, low.z + by),
        ]
    };
    let (top, foot) = (ring(slant, y), ring(gap, 0.0).map(|p| p + deep));
    let inks = top.map(|p| s.seen(p, c, s.floor_shade(p)));
    out.solid.quad_of(top, inks);
    for i in 0..4 {
        let j = (i + 1) % 4;
        // The two edges towards the south and east catch the eye of who looks from there.
        let by = [0.62, 1.12, 0.9, 0.55][i];
        out.solid.quad_of(
            [foot[i], foot[j], top[j], top[i]],
            [shade(inks[i], by * 0.7), shade(inks[j], by * 0.7), shade(inks[j], by), shade(inks[i], by)],
        );
    }
}

/// The sign of a keeper in the middle of a tile: a star with another number of points for each, faintly shining.
fn emblem(s: &Site, at: Vec3, nr: u8, c: Ink, out: &mut Parts) {
    let points = [4, 3, 5, 6, 8][usize::from(nr).min(4)];
    let sight = s.sight(at);
    let rim = |i: i32, r: f32, y: f32| {
        let a = i as f32 / (points * 2) as f32 * std::f32::consts::TAU;
        at + Vec3::new(a.sin() * r, y, a.cos() * r)
    };
    for i in 0..points * 2 {
        let wide = |i: i32| if i % 2 == 0 { 0.27 } else { 0.12 };
        out.solid.tri([at + Vec3::Y * 0.004, rim(i, 0.31, 0.004), rim(i + 1, 0.31, 0.004)], shade(ink(0x3A302C), sight));
        out.glow.tri([at + Vec3::Y * 0.009, rim(i, wide(i), 0.009), rim(i + 1, wide(i + 1), 0.009)], shade(c, 0.22 * sight));
    }
}

/// A line of the owner's colour where his floor ends in the open.
fn border(s: &Site, x: i32, z: i32, c: Ink, out: &mut Parts) {
    for side in &SIDES {
        let beside = s.at(x + side.to.0, z + side.to.1);
        if beside.solid() || (beside.ground == Ground::Land && beside.owner == s.at(x, z).owner) || beside.ground == Ground::Bridge {
            continue;
        }
        let middle = side.origin(x, z) + side.right() * (TILE / 2.0) - side.out() * 0.08;
        let half = Vec3::new(if side.to.0 == 0 { 1.0 } else { 0.07 }, 0.03, if side.to.1 == 0 { 1.0 } else { 0.07 });
        out.solid.cuboid(middle, half, Quat::IDENTITY, s.seen(middle, c, 0.9));
    }
}

/// Planks on beams over water or lava, laid across the way one walks.
pub fn bridge(s: &Site, x: i32, z: i32, out: &mut Parts) {
    let walk = |a: i32, b: i32| {
        let spot = s.at(x + a, z + b);
        !spot.solid() && !matches!(spot.ground, Ground::Water | Ground::Lava)
    };
    let north_south = u8::from(walk(0, -1)) + u8::from(walk(0, 1)) >= u8::from(walk(-1, 0)) + u8::from(walk(1, 0));
    let middle = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * TILE;
    let sight = s.sight(middle);
    // `a` across the way, `b` along it.
    let put = |a: f32, y: f32, b: f32| middle + if north_south { Vec3::new(a, y, b) } else { Vec3::new(b, y, a) };
    let size = |a: f32, y: f32, b: f32| if north_south { Vec3::new(a, y, b) } else { Vec3::new(b, y, a) };
    let wood = |k: i32| shade(ink(if hash(x, 800 + k, z) < 0.5 { 0x8A5D37 } else { 0x9C6E43 }), sight * (0.8 + 0.3 * hash(x, 820 + k, z)));
    for beam in [-0.66, 0.66] {
        out.solid.cuboid(put(beam, -0.13, 0.0), size(0.09, 0.09, 1.0), Quat::IDENTITY, shade(ink(0x5B3C25), sight));
    }
    for i in 0..7 {
        let b = (i as f32 - 3.0) * 0.286;
        let crooked = Quat::from_rotation_y((hash(x, 840 + i, z) - 0.5) * 0.08);
        let long = 0.88 + 0.08 * hash(x, 860 + i, z);
        out.solid.cuboid(put(0.0, -0.03, b), size(long, 0.035, 0.125), crooked, wood(i));
    }
    let trim = owner_ink(s.at(x, z).owner);
    for a in [-0.9, 0.9] {
        for b in [-0.94, 0.94] {
            out.solid.taper(put(a, -0.6, b), put(a, 0.5, b), 0.07, 0.06, 6, shade(ink(0x6B4526), sight));
            out.solid.taper(put(a, 0.5, b), put(a, 0.6, b), 0.085, 0.05, 6, shade(trim, sight));
        }
        out.solid.cuboid(put(a, 0.38, 0.0), size(0.022, 0.022, 0.92), Quat::IDENTITY, shade(ink(0xC2A26B), sight));
    }
}
