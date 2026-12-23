//! Fortified walls: plinth, courses of stones, a band in the owner's colour, capstones; torches and banners take turns.

use crate::bits;
use crate::lattice::{STEPS, row_shade, top_shade};
use crate::look::*;
use crate::vec::{Quat, TILE, Vec3, WALL};
use ug_contract::Ground;
use ug_shape::{Ink, ink, shade};

const STONES: [u32; 5] = [0x97897A, 0x857A6E, 0xA3957F, 0x7A736F, 0x8D7F6C];
const MORTAR: f32 = -0.06;

struct Face<'a> {
    site: &'a Site,
    o: Vec3,
    e: Vec3,
    n: Vec3,
    /// The wall turns towards us at its left and right end.
    nook: (bool, bool),
}
impl Face<'_> {
    fn at(&self, u: f32, y: f32, d: f32) -> Vec3 {
        self.o + self.e * u + Vec3::Y * y + self.n * d
    }
    fn tone(&self, u: f32, p: Vec3, c: Ink) -> Ink {
        let mut by = row_shade(p.y);
        if self.nook.0 {
            by *= 0.66 + 0.34 * smooth(0.0, 0.8, u);
        }
        if self.nook.1 {
            by *= 0.66 + 0.34 * smooth(0.0, 0.8, TILE - u);
        }
        self.site.seen(p, c, by)
    }
    /// A stone with slanted edges: `u` and `y` from and to, its front `out` before the wall.
    fn stone(&self, u: (f32, f32), y: (f32, f32), out: f32, c: Ink, into: &mut ug_shape::Shape) {
        let slant = 0.045;
        let low = [(u.0, y.0), (u.1, y.0), (u.1, y.1), (u.0, y.1)];
        let high = [
            (u.0 + slant, y.0 + slant * 0.7),
            (u.1 - slant, y.0 + slant * 0.7),
            (u.1 - slant, y.1 - slant * 0.7),
            (u.0 + slant, y.1 - slant * 0.7),
        ];
        let back = low.map(|(u, y)| self.at(u, y, MORTAR));
        let front = high.map(|(u, y)| self.at(u, y, out));
        into.quad_of(front, std::array::from_fn(|i| self.tone(high[i].0, front[i], c)));
        for i in 0..4 {
            let j = (i + 1) % 4;
            // Light on the upper edge, shade under the lower one.
            let by = [0.55, 0.8, 1.25, 0.8][i];
            let c = self.tone(low[i].0, front[i], shade(c, by));
            into.quad([back[i], back[j], front[j], front[i]], c);
        }
    }
}

pub fn wall(s: &Site, x: i32, z: i32, out: &mut Parts) {
    let spot = s.at(x, z);
    let trim = owner_ink(spot.owner);
    for (nr, side) in SIDES.iter().enumerate() {
        let (ax, az) = (x + side.to.0, z + side.to.1);
        if s.solid(ax, az) {
            continue;
        }
        let nook = (s.solid(ax - side.along.0, az - side.along.1), s.solid(ax + side.along.0, az + side.along.1));
        let f = Face { site: s, o: side.origin(x, z), e: side.right(), n: side.out(), nook };
        let r = |k: i32| hash(x * 5 + nr as i32, 600 + k, z);
        let stone = |k: i32| {
            let c = ink(STONES[(r(k) * 5.0) as usize % 5]);
            shade(c, 0.86 + 0.28 * r(k + 50))
        };
        let back = [(0.0, -0.02), (TILE, -0.02), (TILE, WALL), (0.0, WALL)];
        let p = back.map(|(u, y)| f.at(u, y, MORTAR));
        out.solid.quad_of(p, std::array::from_fn(|i| f.tone(back[i].0, p[i], ink(0x3B332F))));

        let split = 0.8 + 0.4 * r(1);
        f.stone((0.0, split), (0.0, 0.4), 0.12, shade(stone(2), 0.8), &mut out.solid);
        f.stone((split, TILE), (0.0, 0.4), 0.12, shade(stone(3), 0.8), &mut out.solid);
        for course in 0..3 {
            let y = 0.4 + course as f32 * 0.49;
            let cuts: &[f32] = if course == 1 { &[0.0, 0.36, 1.02, 1.64, TILE] } else { &[0.0, 0.7, 1.33, TILE] };
            let shift = |i: usize| if i == 0 || i + 1 == cuts.len() { 0.0 } else { (r(10 * course + i as i32 + 4) - 0.5) * 0.18 };
            for i in 0..cuts.len() - 1 {
                let k = 100 + course * 8 + i as i32;
                f.stone(
                    (cuts[i] + shift(i), cuts[i + 1] + shift(i + 1)),
                    (y, y + 0.49),
                    0.015 + 0.05 * r(k + 90),
                    stone(k),
                    &mut out.solid,
                );
            }
        }
        f.stone((0.0, TILE), (1.88, 2.04), 0.075, trim, &mut out.solid);
        for (i, u) in [(0.0, 1.0), (1.0, TILE)].into_iter().enumerate() {
            let c = shade(stone(150 + i as i32), 1.08);
            f.stone(u, (2.05, 2.47), 0.15, c, &mut out.solid);
            // The upper face of the capstone, back over the wall.
            let p = [(u.0 + 0.02, 0.11), (u.1 - 0.02, 0.11), (u.1 - 0.02, -0.34), (u.0 + 0.02, -0.34)].map(|(u, d)| f.at(u, 2.455, d));
            out.solid.quad_of(p, [1.0, 1.0, 0.5, 0.5].map(|by| s.seen(p[0], c, by)));
        }

        let front = s.at(ax, az);
        let count = side.count(x, z).rem_euclid(4);
        if front.ground == Ground::Land && !front.door {
            if count == 1 {
                bits::torch(out, f.at(1.0, 1.22, 0.05), f.n, front.seen);
            } else if count == 3 && r(5) < 0.6 {
                bits::banner(out, f.at(1.0, 1.8, 0.02), f.e, f.n, spot.owner, s.sight(f.at(1.0, 1.0, 0.3)), x + z);
            }
        }
    }
    corners(s, x, z, trim, out);
    top(s, x, z, trim, out);
}

/// A pillar where the wall ends in the open: it hides the joint of the two sides and gives the room a frame.
fn corners(s: &Site, x: i32, z: i32, trim: Ink, out: &mut Parts) {
    for (dx, dz) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
        if s.solid(x + dx, z) || s.solid(x, z + dz) {
            continue;
        }
        let foot =
            Vec3::new((x + (dx + 1) / 2) as f32, 0.0, (z + (dz + 1) / 2) as f32) * TILE - Vec3::new(dx as f32, 0.0, dz as f32) * 0.07;
        let sight = s.sight(foot);
        let mut block = |low: f32, high: f32, half: f32, c: Ink| {
            let middle = foot + Vec3::Y * (low + high) / 2.0;
            out.solid.cuboid(middle, Vec3::new(half, (high - low) / 2.0, half), Quat::IDENTITY, shade(c, sight));
        };
        block(-0.02, 0.44, 0.25, shade(ink(0x857A6E), 0.6));
        block(0.44, 1.2, 0.19, shade(ink(0x97897A), 0.8));
        block(1.2, 1.9, 0.19, shade(ink(0x97897A), 1.05));
        block(1.9, 2.04, 0.22, trim);
        block(2.04, 2.52, 0.25, shade(ink(0xA3957F), 1.15));
        out.solid.taper(foot + Vec3::Y * 2.52, foot + Vec3::Y * 2.76, 0.2, 0.0, 4, shade(trim, sight));
    }
}

/// Dark slabs with a small inlay of the owner: also from above one sees what is fortified.
fn top(s: &Site, x: i32, z: i32, trim: Ink, out: &mut Parts) {
    let step = TILE / STEPS as f32;
    for i in 0..STEPS {
        for j in 0..STEPS {
            let (a, b) = (x * STEPS + i, z * STEPS + j);
            let slab = hash(a.div_euclid(2), 640, b.div_euclid(2));
            let c = shade(ink(0x5F687B), 0.78 + 0.44 * slab);
            let p = [(a, b), (a, b + 1), (a + 1, b + 1), (a + 1, b)].map(|(a, b)| Vec3::new(a as f32 * step, WALL, b as f32 * step));
            // From a light rim down to a dull blue: walls take half the picture, and rooms should be what one looks at.
            out.solid.quad_of(p, p.map(|p| s.seen(p, c, 0.28 + 2.05 * (top_shade(s, p) - 0.5))));
        }
    }
    let middle = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * TILE + Vec3::Y * (WALL + 0.02);
    let r = 0.2;
    let p = [Vec3::new(0.0, 0.0, -r), Vec3::new(-r, 0.0, 0.0), Vec3::new(0.0, 0.0, r), Vec3::new(r, 0.0, 0.0)].map(|v| middle + v);
    out.solid.quad(p, s.seen(middle, trim, 0.42));
}
