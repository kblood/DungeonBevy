//! A whole chunk, and the marks on it.

use crate::lattice::{STEPS, TOP, point};
use crate::look::*;
use crate::vec::{TILE, Vec3};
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

/// What shall be dug: a breath of warm light on the earth itself, which stays visible, a thin glowing rim round all of it, and a
/// small pick on each tile.
pub fn marks(s: &Site) -> Shape {
    let mut out = Shape::default();
    let (skin, rim, sign) = ([1.0, 0.60, 0.20, 0.13], [1.0, 0.68, 0.24, 0.90], [1.0, 0.84, 0.52, 0.75]);
    let faint = |by: f32| [rim[0], rim[1] * 0.9, rim[2] * 0.8, by];
    for z in s.z..s.z + CHUNK {
        for x in s.x..s.x + CHUNK {
            let spot = s.at(x, z);
            if !spot.marked || !spot.solid() {
                continue;
            }
            let wall = spot.ground == Ground::Wall;
            let lift = Vec3::Y * if wall { 0.10 } else { 0.05 };
            let top = |a: i32, b: i32| point(s, a, TOP, b) + lift;
            let (ax, az) = (x * STEPS, z * STEPS);
            for i in 0..STEPS {
                for j in 0..STEPS {
                    let (a, b) = (ax + i, az + j);
                    out.quad([top(a, b), top(a, b + 1), top(a + 1, b + 1), top(a + 1, b)], skin);
                }
            }
            for side in &SIDES {
                let beside = s.at(x + side.to.0, z + side.to.1);
                if beside.marked && beside.solid() {
                    continue;
                }
                let (sx, sz) = ((x + side.start.0) * STEPS, (z + side.start.1) * STEPS);
                // Points of the net: `k` along the edge, `m` into the tile.
                let net = |k: i32, m: i32| (sx + side.along.0 * k - side.to.0 * m, sz + side.along.1 * k - side.to.1 * m);
                let on = |k: i32, m: i32| {
                    let (a, b) = net(k, m);
                    top(a, b) + Vec3::Y * 0.05
                };
                for k in 0..STEPS {
                    let (a, b, c, d) = (on(k, 0), on(k + 1, 0), on(k + 1, 1), on(k, 1));
                    let (e, f) = (b.lerp(c, 0.10), a.lerp(d, 0.10));
                    out.quad([a, b, e, f], rim);
                    out.quad_of([f, e, c, d], [faint(0.30), faint(0.30), faint(0.0), faint(0.0)]);
                }
                if beside.solid() {
                    continue;
                }
                let off = side.out() * if wall { 0.17 } else { 0.05 };
                let down = |k: i32, row: usize| {
                    let (a, b) = net(k, 0);
                    point(s, a, row, b) + off
                };
                for k in 0..STEPS {
                    for row in 0..TOP {
                        let ink = |row: usize| [skin[0], skin[1], skin[2], 0.03 + 0.17 * row as f32 / TOP as f32];
                        let (low, high) = (ink(row), ink(row + 1));
                        out.quad_of([down(k, row), down(k + 1, row), down(k + 1, row + 1), down(k, row + 1)], [low, low, high, high]);
                    }
                    // The lip between the side and the top.
                    out.quad([down(k, TOP), down(k + 1, TOP), on(k + 1, 0), on(k, 0)], rim);
                }
            }
            let half = STEPS / 2;
            let high = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))).map(|(a, b)| top(ax + half + a, az + half + b).y).fold(0.0, f32::max);
            let middle = Vec3::new((x as f32 + 0.5) * TILE, high + 0.04, (z as f32 + 0.5) * TILE);
            let mut stroke = |a: (f32, f32), b: (f32, f32), wide: (f32, f32)| {
                let (a, b) = (Vec3::new(a.0, 0.0, a.1), Vec3::new(b.0, 0.0, b.1));
                let across = (b - a).cross(Vec3::Y).normalize_or_zero();
                let p = [a - across * wide.0, b - across * wide.1, b + across * wide.1, a + across * wide.0];
                out.quad(p.map(|p| middle + p), sign);
            };
            stroke((-0.26, 0.28), (0.13, -0.14), (0.035, 0.03));
            stroke((-0.16, -0.30), (0.17, -0.17), (0.008, 0.06));
            stroke((0.17, -0.17), (0.31, 0.15), (0.06, 0.008));
        }
    }
    out
}

/// Where a face finds its bit of the painted grain: seen straight on, whichever way it looks. All corners of a face are seen from
/// the same side, so the way it really lies counts, not its softened normals: with a corner from another side the whole picture is
/// squeezed into the face, and that shows as fine stripes.
pub fn grain_places(shape: &Shape, by: f32) -> Vec<[f32; 2]> {
    let place = |i: u32| Vec3::from(shape.places[i as usize]);
    // No two faces share corners, and both halves of a face begin at its first one.
    let mut first: Vec<usize> = (0..shape.places.len()).collect();
    let mut looks = vec![Vec3::ZERO; shape.places.len()];
    for t in shape.corners.chunks_exact(3) {
        looks[t[0] as usize] += (place(t[1]) - place(t[0])).cross(place(t[2]) - place(t[0]));
        t.iter().for_each(|i| first[*i as usize] = t[0] as usize);
    }
    let one = |(p, first): (&[f32; 3], usize)| {
        let n = looks[first].abs();
        let (a, b) = if n.y >= n.x && n.y >= n.z {
            (p[0], p[2])
        } else if n.x > n.z {
            (p[2], -p[1])
        } else {
            (p[0], -p[1])
        };
        [a * by, b * by]
    };
    shape.places.iter().zip(first).map(one).collect()
}
