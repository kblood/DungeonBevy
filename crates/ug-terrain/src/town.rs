//! The dungeon as the town believes it to be: a drawing on parchment, made of what escaped heroes have told.

use crate::look::{SIDES, hash, mix};
use crate::vec::{Quat, TILE, Vec3};
use ug_contract::{RoomKind, Rumour};
use ug_shape::{Ink, Shape, ink, shade};

const PAPER: u32 = 0xD9BE8C;
const INK: u32 = 0x4A2F1E;
const RED: u32 = 0xB2352A;
/// Pencil: what only the player knows.
const PENCIL: u32 = 0x4F6488;
/// Hills of the unknown and rock lie a little higher than halls.
const HILL: f32 = 0.10;

/// A tile of the map: x and z.
pub type Place = (i32, i32);
/// The player's own dungeon, for comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mine {
    #[default]
    No,
    Floor,
    Room(RoomKind),
}

struct Sheet<'a> {
    known: &'a [Rumour],
    mine: &'a [Mine],
    w: i32,
    h: i32,
}
impl Sheet<'_> {
    fn at(&self, x: i32, z: i32) -> Rumour {
        if (0..self.w).contains(&x) && (0..self.h).contains(&z) {
            self.known.get((z * self.w + x) as usize).copied().unwrap_or_default()
        } else {
            Rumour::Unknown
        }
    }
    /// Mine, and the town does not know it.
    fn secret(&self, x: i32, z: i32) -> Mine {
        if self.at(x, z) != Rumour::Unknown || !(0..self.w).contains(&x) || !(0..self.h).contains(&z) {
            return Mine::No;
        }
        self.mine.get((z * self.w + x) as usize).copied().unwrap_or_default()
    }
}
fn walked(r: Rumour) -> bool {
    !matches!(r, Rumour::Unknown | Rumour::Solid)
}

/// The whole sheet. `known` and `mine` may be shorter than the map: the rest is unknown. `marks` are rooms of the player with their
/// middle, for one faint drawing each; `ember` is always shown, for everything on the sheet is measured from there.
pub fn sheet(known: &[Rumour], mine: &[Mine], marks: &[(RoomKind, Place)], ember: Option<Place>, w: i32, h: i32) -> Shape {
    let s = Sheet { known, mine, w, h };
    let mut out = Shape::default();
    for z in 0..h {
        for x in 0..w {
            tile(&s, x, z, &mut out);
        }
    }
    let on = |(x, z): Place, up: f32| Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * TILE + Vec3::Y * (HILL + up);
    for (kind, at) in marks.iter().filter(|(_, at)| s.secret(at.0, at.1) != Mine::No) {
        let mut small = Shape::default();
        glyph(&mut Pen { out: &mut small, at: Vec3::ZERO }, *kind);
        for c in &mut small.colours {
            *c = mix(*c, mix(ink(PAPER), ink(PENCIL), 0.4), 0.55);
        }
        out.add(&small, on(*at, 0.03), Quat::IDENTITY, 1.5);
    }
    if let Some(at) = ember {
        let mut pen = Pen { out: &mut out, at: on(at, 0.05) };
        pen.dot((0.0, 0.0), 2.3, 24, ink(INK));
        pen.at.y += 0.01;
        pen.dot((0.0, 0.0), 2.1, 24, ink(0xF3DDA8));
        let mut flame = Shape::default();
        glyph(&mut Pen { out: &mut flame, at: Vec3::ZERO }, RoomKind::Core);
        out.add(&flame, on(at, 0.08) + Vec3::Z * 0.3, Quat::IDENTITY, 2.4);
    }
    // Table, edge of the sheet, a double line round it, and a rose of the winds.
    let (wide, long) = (w as f32 * TILE, h as f32 * TILE);
    let middle = Vec3::new(wide / 2.0, 0.0, long / 2.0);
    out.cuboid(middle - Vec3::Y * 0.5, Vec3::new(wide / 2.0 + 2.2, 0.2, long / 2.0 + 2.2), Quat::IDENTITY, shade(ink(PAPER), 0.72));
    for (off, thick) in [(0.5, 0.16), (1.1, 0.06)] {
        for (at, half) in [
            (Vec3::new(0.0, 0.0, -long / 2.0 - off), Vec3::new(wide / 2.0 + off, 0.02, thick)),
            (Vec3::new(0.0, 0.0, long / 2.0 + off), Vec3::new(wide / 2.0 + off, 0.02, thick)),
            (Vec3::new(-wide / 2.0 - off, 0.0, 0.0), Vec3::new(thick, 0.02, long / 2.0 + off)),
            (Vec3::new(wide / 2.0 + off, 0.0, 0.0), Vec3::new(thick, 0.02, long / 2.0 + off)),
        ] {
            out.cuboid(middle + at - Vec3::Y * 0.27, half, Quat::IDENTITY, ink(INK));
        }
    }
    out
}

fn tile(s: &Sheet, x: i32, z: i32, out: &mut Shape) {
    let what = s.at(x, z);
    let r = |k: i32| hash(x, 900 + k, z);
    let corner = Vec3::new(x as f32, 0.0, z as f32) * TILE;
    let middle = corner + Vec3::new(TILE / 2.0, 0.0, TILE / 2.0);
    // Stains of long use, wider than a tile.
    let stain = hash(x.div_euclid(5), 950, z.div_euclid(4)) * 0.5 + r(0) * 0.5;
    let paper = shade(ink(PAPER), 0.86 + 0.16 * stain);
    let secret = s.secret(x, z);
    let faint = mix(paper, ink(PENCIL), 0.24);
    let (c, y) = match what {
        Rumour::Unknown => match secret {
            Mine::No => (mix(paper, ink(0x9C7E56), 0.55), HILL),
            Mine::Floor => (faint, HILL),
            Mine::Room(kind) => (mix(faint, room_ink(kind), 0.38), HILL),
        },
        Rumour::Solid => (mix(paper, ink(0x7A5636), 0.55), HILL),
        Rumour::Room(kind) => (mix(paper, room_ink(kind), 0.5), 0.0),
        _ => (shade(paper, 1.12), 0.0),
    };
    let up = Vec3::Y * y;
    let at = |a: f32, b: f32| corner + up + Vec3::new(a, 0.0, b);
    out.quad([at(0.0, 0.0), at(0.0, TILE), at(TILE, TILE), at(TILE, 0.0)], c);
    let mut pen = Pen { out, at: middle + up + Vec3::Y * 0.02 };
    match what {
        Rumour::Unknown if secret != Mine::No => {
            for side in SIDES.iter().filter(|side| s.secret(x + side.to.0, z + side.to.1) == Mine::No) {
                let (a, b) = (side.to.0 as f32 * 0.95, side.to.1 as f32 * 0.95);
                let (c, d) = (side.along.0 as f32, side.along.1 as f32);
                pen.line((a - c, b - d), (a + c, b + d), 0.07, mix(paper, ink(PENCIL), 0.85));
            }
        }
        Rumour::Unknown => {
            // Not on every tile: a few question marks in different sizes tell enough.
            if r(1) < 0.16 {
                question(&mut pen, 0.55 + 0.5 * r(2), (r(3) - 0.5) * 0.7);
            } else if r(1) > 0.9 {
                pen.line((-0.3, 0.1), (0.0, -0.25), 0.03, shade(ink(INK), 1.6));
                pen.line((0.0, -0.25), (0.3, 0.1), 0.03, shade(ink(INK), 1.6));
            }
        }
        Rumour::Solid => {
            for i in 0..3 {
                let a = -0.55 + i as f32 * 0.5 + r(4 + i) * 0.1;
                pen.line((a - 0.22, 0.4 + r(7 + i) * 0.2), (a + 0.25, -0.45 + r(10 + i) * 0.2), 0.028, ink(INK));
            }
        }
        Rumour::Floor => {
            if r(1) < 0.25 {
                pen.line((-0.2, 0.0), (0.15, 0.05), 0.02, shade(ink(INK), 2.0));
            }
        }
        Rumour::Room(kind) => glyph(&mut pen, kind),
        Rumour::Trap(_) => {
            pen.line((-0.6, -0.6), (0.6, 0.6), 0.11, ink(RED));
            pen.line((0.6, -0.6), (-0.6, 0.6), 0.11, ink(RED));
        }
        Rumour::Door => {
            pen.dot((0.0, 0.0), 0.7, 4, ink(0x7A4A25));
            pen.dot((0.3, 0.0), 0.12, 8, ink(0xE6B94A));
        }
    }
    if walked(what) {
        // A bold line of ink where a hall ends.
        for side in SIDES.iter().filter(|side| !walked(s.at(x + side.to.0, z + side.to.1))) {
            let line = side.origin(x, z) + side.right() * (TILE / 2.0);
            let half = Vec3::new(if side.to.0 == 0 { 1.06 } else { 0.08 }, HILL + 0.03, if side.to.1 == 0 { 1.06 } else { 0.08 });
            out.cuboid(line, half, Quat::IDENTITY, ink(INK));
        }
    }
}

/// Draws flat on a tile; places are metres from its middle, x to the right, y down the sheet.
struct Pen<'a> {
    out: &'a mut Shape,
    at: Vec3,
}
impl Pen<'_> {
    fn line(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, c: Ink) {
        let (a, b) = (self.at + Vec3::new(a.0, 0.0, a.1), self.at + Vec3::new(b.0, 0.0, b.1));
        let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X) * wide;
        self.out.quad([a + side, b + side, b - side, a - side], c);
    }
    fn dot(&mut self, m: (f32, f32), r: f32, sides: i32, c: Ink) {
        let m = self.at + Vec3::new(m.0, 0.005, m.1);
        let rim = |i: i32| {
            let a = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
            m + Vec3::new(a.sin(), 0.0, a.cos()) * r
        };
        for i in 0..sides {
            self.out.tri([m, rim(i), rim(i + 1)], c);
        }
    }
}
fn question(pen: &mut Pen, size: f32, lean: f32) {
    let c = shade(ink(INK), 1.3);
    let bow = [(-0.42, -0.35), (-0.3, -0.72), (0.05, -0.85), (0.38, -0.66), (0.4, -0.32), (0.08, -0.02), (0.02, 0.3)];
    let turn = |p: (f32, f32)| {
        let (s, k) = lean.sin_cos();
        ((p.0 * k - p.1 * s) * size, (p.0 * s + p.1 * k) * size)
    };
    for pair in bow.windows(2) {
        pen.line(turn(pair[0]), turn(pair[1]), 0.10 * size, c);
    }
    pen.dot(turn((0.0, 0.66)), 0.14 * size, 7, c);
}

fn room_ink(kind: RoomKind) -> Ink {
    ink(match kind {
        RoomKind::Core => 0xE2572B,
        RoomKind::Gate => 0x5E7FC4,
        RoomKind::Vault => 0xE8B437,
        RoomKind::Den => 0x9A6A42,
        RoomKind::Larder => 0x86A34B,
        RoomKind::DrillYard => 0xC58B49,
        RoomKind::Study => 0x4A6FA0,
        RoomKind::Forge => 0x6E625E,
        RoomKind::GuardPost => 0xA85142,
        RoomKind::Pool => 0x45A09B,
        RoomKind::WebNest => 0x7E70A0,
        RoomKind::Shrine => 0xA878C0,
        RoomKind::Crypt => 0x74908C,
        RoomKind::Cells => 0x72767F,
        RoomKind::Parlour => 0xC25A74,
    })
}
/// One small drawing for each kind of room.
fn glyph(pen: &mut Pen, kind: RoomKind) {
    let c = ink(INK);
    let colour = shade(room_ink(kind), 0.8);
    match kind {
        RoomKind::Core => {
            pen.dot((0.0, 0.1), 0.5, 7, colour);
            pen.line((-0.3, 0.0), (0.0, -0.75), 0.16, colour);
            pen.dot((0.0, 0.2), 0.22, 7, ink(0xFFD877));
        }
        RoomKind::Gate => {
            pen.dot((0.0, 0.0), 0.62, 9, c);
            pen.dot((0.0, 0.0), 0.45, 9, colour);
        }
        RoomKind::Vault => {
            for p in [(-0.25, 0.15), (0.28, 0.2), (0.0, -0.25)] {
                pen.dot(p, 0.25, 8, c);
                pen.dot(p, 0.19, 8, ink(0xF2C64B));
            }
        }
        RoomKind::Den => {
            pen.line((-0.55, 0.2), (0.55, 0.2), 0.16, c);
            pen.dot((-0.35, -0.08), 0.18, 7, colour);
        }
        RoomKind::Larder => {
            pen.dot((0.1, 0.1), 0.34, 8, c);
            pen.line((-0.1, -0.1), (-0.5, -0.5), 0.07, c);
        }
        RoomKind::DrillYard | RoomKind::GuardPost => {
            pen.line((-0.5, 0.5), (0.5, -0.5), 0.05, c);
            pen.line((0.5, 0.5), (-0.5, -0.5), 0.05, c);
            pen.line((-0.5, 0.2), (-0.2, 0.5), 0.05, colour);
            pen.line((0.5, 0.2), (0.2, 0.5), 0.05, colour);
        }
        RoomKind::Study => {
            pen.line((-0.28, -0.4), (-0.28, 0.4), 0.24, c);
            pen.line((0.28, -0.4), (0.28, 0.4), 0.24, c);
            pen.line((0.0, -0.4), (0.0, 0.4), 0.03, ink(PAPER));
        }
        RoomKind::Forge => {
            pen.line((-0.55, -0.2), (0.45, -0.2), 0.14, c);
            pen.line((0.0, -0.2), (0.0, 0.4), 0.14, c);
            pen.line((-0.35, 0.4), (0.35, 0.4), 0.1, c);
        }
        RoomKind::Pool => {
            for y in [-0.3, 0.0, 0.3] {
                pen.line((-0.5, y), (-0.17, y - 0.12), 0.05, colour);
                pen.line((-0.17, y - 0.12), (0.17, y), 0.05, colour);
                pen.line((0.17, y), (0.5, y - 0.12), 0.05, colour);
            }
        }
        RoomKind::WebNest => {
            for i in 0..3 {
                let a = i as f32 * 1.047;
                pen.line((-0.6 * a.cos(), -0.6 * a.sin()), (0.6 * a.cos(), 0.6 * a.sin()), 0.03, c);
            }
            pen.dot((0.0, 0.0), 0.16, 6, c);
        }
        RoomKind::Shrine | RoomKind::Crypt => {
            pen.line((0.0, -0.6), (0.0, 0.5), 0.08, c);
            pen.line((-0.35, -0.2), (0.35, -0.2), 0.08, c);
        }
        RoomKind::Cells => {
            for x in [-0.4, -0.13, 0.13, 0.4] {
                pen.line((x, -0.5), (x, 0.5), 0.045, c);
            }
        }
        RoomKind::Parlour => {
            pen.line((-0.5, 0.4), (0.45, -0.45), 0.04, c);
            pen.dot((0.4, -0.4), 0.2, 6, colour);
        }
    }
}
