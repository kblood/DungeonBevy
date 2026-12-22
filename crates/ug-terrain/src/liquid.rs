//! Water and lava: a bed, banks, a surface, and over it a second one that carries only moving light.

use crate::lattice::{STEPS, bank};
use crate::look::*;
use crate::vec::{TILE, Vec3};
use ug_contract::Ground;
use ug_shape::{Ink, ink, shade};

const LEVEL: f32 = -0.22;

/// Water, lava, or what is under a bridge.
pub fn pool(s: &Site, x: i32, z: i32, out: &mut Parts) {
    // Nobody writes down what a bridge crosses; its neighbours tell.
    let hot = match s.at(x, z).ground {
        Ground::Lava => true,
        Ground::Water => false,
        _ => (-2..=2).any(|a| (-2..=2).any(|b| s.at(x + a, z + b).ground == Ground::Lava)),
    };
    let dry = |a: i32, b: i32| !s.at(x + a, z + b).wet();
    for side in SIDES.iter().filter(|side| dry(side.to.0, side.to.1)) {
        bank(s, x, z, side, hot, &mut out.solid);
    }
    let step = TILE / STEPS as f32;
    // The surface reaches a little under the crooked shore.
    let edge = |i: i32, low: bool, high: bool| match i {
        0 if low => -0.35,
        STEPS if high => TILE + 0.35,
        _ => i as f32 * step,
    };
    let (west, east, north, south) = (dry(-1, 0), dry(1, 0), dry(0, -1), dry(0, 1));
    let corner = Vec3::new(x as f32, 0.0, z as f32) * TILE;
    let at = |i: i32, j: i32, y: f32| corner + Vec3::new(edge(i, west, east), y, edge(j, north, south));
    let shore = |p: Vec3| s.far(p, |spot| !spot.wet());

    if !hot {
        let bed = [(0, 0), (0, STEPS), (STEPS, STEPS), (STEPS, 0)].map(|(i, j)| at(i, j, -0.95));
        out.solid.quad_of(bed, bed.map(|p| s.seen(p, ink(0x2C5A5C), 0.8)));
    }
    for i in 0..STEPS {
        for j in 0..STEPS {
            let quad = |y: f32| [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| at(i, j, y));
            let p = quad(LEVEL);
            if hot {
                out.lava.quad_of(p, p.map(|p| s.seen(p, lava(shore(p)), 1.0)));
                let p = quad(LEVEL + 0.03);
                out.glint.quad_of(p, p.map(|p| shade([0.34, 0.11, 0.015, 1.0], s.sight(p) * smooth(0.0, 1.2, shore(p)))));
            } else {
                out.water.quad_of(p, p.map(|p| s.seen(p, water(shore(p)), 1.0)));
                let p = quad(LEVEL + 0.03);
                // Ripples everywhere, and foam where it laps at the shore.
                let light = |p: Vec3| {
                    let far = shore(p);
                    mix([0.05, 0.12, 0.13, 1.0], [0.34, 0.42, 0.38, 1.0], (1.0 - smooth(0.0, 0.7, far)) * 0.8)
                };
                out.glint.quad_of(p, p.map(|p| shade(light(p), s.sight(p) * (1.0 - 0.4 * smooth(0.0, 1.5, shore(p))))));
            }
        }
    }
    let middle = corner + Vec3::new(1.0, 0.7, 1.0);
    if hot && s.at(x, z).seen && (x + 2 * z).rem_euclid(4) == 0 {
        out.lamps.push(LampAt { at: middle, ink: ink(0xFF6A24), reach: 7.0, power: 0.85, flicker: 0.25, flame: None });
    }
}
fn water(shore: f32) -> Ink {
    let mut c = mix(ink(0x6CC7BE), ink(0x1A6A8C), smooth(0.0, 1.3, shore));
    c[3] = 0.60 + 0.4 * smooth(0.0, 1.0, shore);
    c
}
/// Crusted along the shore, bright in the middle. The material doubles it.
fn lava(shore: f32) -> Ink {
    mix([0.30, 0.05, 0.015, 1.0], [0.72, 0.27, 0.05, 1.0], smooth(0.0, 1.3, shore))
}
