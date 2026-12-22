//! A whole chunk, and the marks on it.

use crate::look::*;
use crate::vec::{TILE, Vec3, WALL};
use crate::{floor, lattice, liquid, masonry};
use ug_contract::Ground;
use ug_shape::Shape;

pub fn chunk(s: &Site, inside: impl Fn(i32, i32) -> bool) -> Parts {
    let mut out = Parts::default();
    // Faces of the ring around the chunk only help to round its edge.
    let (mut net, mut ring) = (Shape::default(), Shape::default());
    for z in s.z - 1..=s.z + CHUNK {
        for x in s.x - 1..=s.x + CHUNK {
            let mine = (s.x..s.x + CHUNK).contains(&x) && (s.z..s.z + CHUNK).contains(&z);
            if !inside(x, z) {
                continue;
            }
            let ground = s.at(x, z).ground;
            let into = if mine { &mut net } else { &mut ring };
            match ground {
                Ground::Rock | Ground::Earth | Ground::Gold | Ground::Gems => lattice::solid(s, x, z, into),
                Ground::Path => lattice::path(s, x, z, into),
                _ => {}
            }
            if !mine {
                continue;
            }
            match ground {
                Ground::Wall => masonry::wall(s, x, z, &mut out),
                Ground::Path => lattice::litter(s, x, z, &mut out),
                Ground::Land => floor::land(s, x, z, &mut out),
                Ground::Water | Ground::Lava => liquid::pool(s, x, z, &mut out),
                Ground::Bridge => {
                    liquid::pool(s, x, z, &mut out);
                    floor::bridge(s, x, z, &mut out);
                }
                _ => lattice::dress(s, x, z, &mut out),
            }
        }
    }
    lattice::soften(&mut net, &ring, 0.6);
    out.solid.add(&net, Vec3::ZERO, crate::vec::Quat::IDENTITY, 1.0);
    out
}

/// What shall be dug: a warm skin with a bright rim and a crossed pick over the block and down its open sides.
pub fn marks(s: &Site) -> Shape {
    let mut out = Shape::default();
    let (skin, rim, cross) = ([1.0, 0.50, 0.10, 0.26], [1.0, 0.72, 0.25, 0.85], [1.0, 0.82, 0.45, 0.80]);
    for z in s.z..s.z + CHUNK {
        for x in s.x..s.x + CHUNK {
            let spot = s.at(x, z);
            if !spot.marked || !spot.solid() {
                continue;
            }
            let high = WALL + 0.24;
            let corner = Vec3::new(x as f32 * TILE, high, z as f32 * TILE);
            let mut flat = |a: (f32, f32), b: (f32, f32), up: f32, c| {
                let at = |x: f32, z: f32| corner + Vec3::new(x, up, z);
                out.quad([at(a.0, a.1), at(a.0, b.1), at(b.0, b.1), at(b.0, a.1)], c);
            };
            flat((0.0, 0.0), (TILE, TILE), 0.0, skin);
            for side in &SIDES {
                let beside = s.at(x + side.to.0, z + side.to.1);
                if !(beside.marked && beside.solid()) {
                    // On an open side it reaches out to meet the skin that hangs down there.
                    let (e, out) = (side.right() * TILE, if beside.solid() { 0.0 } else { 0.2 });
                    let o = side.origin(0, 0) + side.out() * out;
                    let far = side.origin(0, 0) + e - side.out() * 0.13;
                    flat((o.x.min(far.x), o.z.min(far.z)), (o.x.max(far.x), o.z.max(far.z)), 0.01, rim);
                }
            }
            for (a, b) in
                [(Vec3::new(-0.42, 0.0, -0.42), Vec3::new(0.42, 0.0, 0.42)), (Vec3::new(0.42, 0.0, -0.42), Vec3::new(-0.42, 0.0, 0.42))]
            {
                let wide = (b - a).cross(Vec3::Y).normalize() * 0.07;
                let m = corner + Vec3::new(TILE / 2.0, 0.02, TILE / 2.0);
                out.quad([m + a - wide, m + b - wide, m + b + wide, m + a + wide], cross);
            }
            for side in SIDES.iter().filter(|side| !s.solid(x + side.to.0, z + side.to.1)) {
                let (o, e, n) = (side.origin(x, z), side.right() * TILE, side.out() * 0.2);
                let row = |y: f32| [o + n + Vec3::Y * y, o + e + n + Vec3::Y * y];
                let ([a, b], [c, d], [f, g]) = (row(0.05), row(high - 0.13), row(high));
                let faint = [skin[0], skin[1], skin[2], 0.03];
                out.quad_of([a, b, d, c], [faint, faint, skin, skin]);
                out.quad([c, d, g, f], rim);
            }
        }
    }
    out
}

/// Where a face finds its bit of the painted grain: seen straight on, whichever way it looks.
pub fn grain_places(shape: &Shape, by: f32) -> Vec<[f32; 2]> {
    let one = |(p, n): (&[f32; 3], &[f32; 3])| {
        let (x, y, z) = (n[0].abs(), n[1].abs(), n[2].abs());
        let (a, b) = if y >= x && y >= z {
            (p[0], p[2])
        } else if x > z {
            (p[2], -p[1])
        } else {
            (p[0], -p[1])
        };
        [a * by, b * by]
    };
    shape.places.iter().zip(&shape.normals).map(one).collect()
}
