//! Gold: heaps in the vault, chests, coins on the floor, things found.

use crate::kit::*;

/// Heaps of a vault tile, `full` 1 to 5.
pub fn heap(full: u8, nr: u8) -> Parts {
    let mut p = Parts::default();
    let t = f32::from(full.clamp(1, 5)) / 5.0;
    let seed = u32::from(full) * 10 + u32::from(nr);
    let (r, h) = (0.5 + 0.6 * t, 0.14 + 0.72 * t * t.sqrt());
    let g = gold();
    let mut hill = Shape::default();
    hill.lathe(
        Vec3::ZERO,
        &[(1.12, 0.0), (0.92, 0.12), (0.7, 0.36), (0.5, 0.62), (0.3, 0.86), (0.13, 0.97), (0.0, 1.0)],
        16,
        &[shade(ink(0xD88A1C), 0.8), ink(0xF0A628), g, shade(g, 1.1), shade(g, 1.2)],
    );
    hill.bend(|q| {
        let s = seed as f32;
        let lump = 1.0 + 0.16 * (q.x * 4.1 + s).sin() * (q.z * 3.7 + 1.7 * s).cos();
        // The top leans, and a second shoulder keeps it from being a cone.
        let lean = v((s * 1.3).sin(), 0.0, (s * 1.3).cos()) * 0.22 * q.y;
        let shoulder = 0.16 * q.y * (1.0 - q.y) * 4.0 * (q.x * 3.0 + s).cos();
        v(q.x * r * lump + lean.x, (q.y + shoulder) * h * (1.6 * lump - 0.6), q.z * r * lump + lean.z)
    });
    hill.grain(seed, 0.22);
    p.metal = hill;
    let lies = |i: u32, out: f32| {
        let a = chance(seed, i) * 6.28;
        let up = (1.0 - out).max(0.0) * h * 0.98;
        (
            v(a.sin() * r * out, up + 0.02, a.cos() * r * out),
            Quat::from_euler(bevy::math::EulerRot::XYZ, chance(seed, i + 40) - 0.5, a, chance(seed, i + 60) - 0.5),
        )
    };
    for i in 0..6 + u32::from(full) * 4 {
        let (at, turn) = lies(i, 0.15 + 0.95 * chance(seed, i + 20));
        coin(&mut p.metal, at, turn, 0.085);
    }
    // Some of them catch the light.
    for i in 0..2 + u32::from(full) {
        let (at, turn) = lies(i + 200, 0.1 + 0.8 * chance(seed, i + 220));
        let up = turn * v(0.0, 0.05, 0.0);
        p.glow.taper(at + up * 0.8, at + up, 0.07, 0.06, 7, shade(ink(0xFFD25A), 0.42));
    }
    // Something to look at in the bigger ones.
    if full >= 3 {
        let gems = [ink(0xE23B5A), ink(0x35B6E8), ink(0x4FD66B)];
        for i in 0..u32::from(full) {
            let (at, turn) = lies(i + 100, 0.35 + 0.4 * chance(seed, i + 7));
            let c = gems[(i as usize + usize::from(nr)) % 3];
            p.metal.lathe(
                at + turn * v(0.0, 0.02, 0.0),
                &[(0.0, -0.07), (0.08, 0.03), (0.05, 0.08), (0.0, 0.08)],
                6,
                &[shade(c, 0.8), c, shade(c, 1.5)],
            );
        }
    }
    if full >= 4 {
        let (at, _) = lies(3, 0.4);
        let up = at + v(0.0, 0.02, 0.0);
        match nr % 3 {
            // A cup, a crown, a ring of keys nobody has a door for.
            0 => p.metal.lathe(
                up,
                &[(0.1, 0.0), (0.03, 0.05), (0.03, 0.14), (0.12, 0.22), (0.14, 0.36), (0.12, 0.36), (0.0, 0.22)],
                9,
                &[shade(g, 1.2)],
            ),
            1 => {
                p.metal.lathe(up, &[(0.17, 0.0), (0.19, 0.12), (0.17, 0.12), (0.15, 0.0)], 10, &[shade(g, 1.25)]);
                for i in 0..5 {
                    let c = up + round(i, 5, 0.18) + v(0.0, 0.11, 0.0);
                    p.metal.taper(c, c + v(0.0, 0.12, 0.0), 0.05, 0.0, 4, shade(g, 1.25));
                    p.metal.ball(c + v(0.0, 0.13, 0.0), Vec3::splat(0.03), 5, ink(0xE23B5A));
                }
            }
            _ => p.metal.lathe(up, &[(0.06, 0.0), (0.13, 0.1), (0.13, 0.22), (0.06, 0.32), (0.09, 0.4), (0.0, 0.36)], 9, &[ink(0x9ED8E8)]),
        }
    }
    p.metal.dusk(0.0, 0.3, 0.7);
    gilded(&mut p, 0.34);
    p
}
pub fn chest(open: bool) -> Parts {
    let mut p = Parts::default();
    let c = wood();
    p.solid.block(v(0.0, 0.26, 0.0), v(0.5, 0.25, 0.32), 0.03, I, c);
    let mut lid = Shape::default();
    let mut bands = Shape::default();
    for i in 0..5 {
        let a = |k: u32| std::f32::consts::PI * k as f32 / 5.0;
        let at = |k: u32, x: f32, r: f32| v(x, a(k).sin() * r * 0.8, -a(k).cos() * r);
        lid.quad([at(i, -0.5, 0.32), at(i + 1, -0.5, 0.32), at(i + 1, 0.5, 0.32), at(i, 0.5, 0.32)], shade(c, 1.1));
        lid.tri([v(0.5, 0.0, 0.0), at(i, 0.5, 0.32), at(i + 1, 0.5, 0.32)], c);
        lid.tri([v(-0.5, 0.0, 0.0), at(i + 1, -0.5, 0.32), at(i, -0.5, 0.32)], c);
        for x in [-0.36, 0.36] {
            bands.quad([at(i, x - 0.05, 0.34), at(i + 1, x - 0.05, 0.34), at(i + 1, x + 0.05, 0.34), at(i, x + 0.05, 0.34)], brass());
        }
    }
    lid.quad([v(-0.5, 0.0, 0.32), v(-0.5, 0.0, -0.32), v(0.5, 0.0, -0.32), v(0.5, 0.0, 0.32)], dark_wood());
    // The hinge is at the back.
    let turn = if open { rx(-1.15) } else { I };
    let hinge = v(0.0, 0.51, -0.32);
    let at = hinge + turn * v(0.0, 0.0, 0.32);
    p.solid.add(&lid, at, turn, 1.0);
    p.metal.add(&bands, at, turn, 1.0);
    for x in [-0.36, 0.36] {
        p.metal.block(v(x, 0.26, 0.0), v(0.05, 0.26, 0.335), 0.01, I, brass());
    }
    if open {
        p.metal.ball(v(0.0, 0.46, 0.0), v(0.44, 0.2, 0.26), 10, gold());
        p.glow.ball(v(0.0, 0.46, 0.0), v(0.36, 0.215, 0.2), 10, shade(ink(0xFFC040), 0.14));
        for i in 0..8 {
            coin(&mut p.metal, v(chance(1, i) * 0.7 - 0.35, 0.6, chance(2, i) * 0.4 - 0.2), rz(chance(3, i) - 0.5), 0.07);
        }
    } else {
        p.metal.block(v(0.0, 0.5, 0.34), v(0.08, 0.1, 0.03), 0.02, I, gold());
    }
    p.finish(5)
}
/// Gold on the floor, 0 to 2.
pub fn loose(size: u8) -> Parts {
    let mut p = Parts::default();
    let many = [5, 14, 30][usize::from(size.min(2))];
    let wide = [0.2, 0.32, 0.46][usize::from(size.min(2))];
    for i in 0..many {
        let far = chance(71, i).sqrt() * wide;
        let up = (wide - far) * chance(72, i) * 0.7 + 0.015;
        let a = chance(73, i) * 6.28;
        coin(
            &mut p.metal,
            v(a.sin() * far, up, a.cos() * far),
            Quat::from_euler(bevy::math::EulerRot::XYZ, chance(74, i) * 0.7 - 0.35, a, 0.2),
            0.085,
        );
    }
    if size > 0 {
        let sack = ink(0xB58A56);
        let k = if size > 1 { 1.25 } else { 0.9 };
        p.solid.lathe(
            v(-0.05, 0.0, -0.05),
            &[
                (0.0, 0.0),
                (0.2 * k, 0.02),
                (0.25 * k, 0.16 * k),
                (0.17 * k, 0.32 * k),
                (0.07 * k, 0.38 * k),
                (0.12 * k, 0.48 * k),
                (0.0, 0.42 * k),
            ],
            9,
            &[sack, sack, shade(sack, 1.1), red(), shade(sack, 1.15), dark_wood()],
        );
    }
    p.metal.dusk(0.0, 0.2, 0.75);
    p.solid.soft(42.0);
    gilded(&mut p, 0.4);
    p
}
/// Shiny parcels: gold, a level, a map, a worker. They float, so they are made round their middle.
pub fn find(kind: u8) -> Parts {
    let mut p = Parts::default();
    match kind {
        0 => {
            p.metal.block(Vec3::ZERO, v(0.3, 0.2, 0.2), 0.05, I, gold());
            p.solid.cuboid(Vec3::ZERO, v(0.05, 0.21, 0.21), I, red());
            p.solid.cuboid(Vec3::ZERO, v(0.31, 0.21, 0.04), I, red());
        }
        1 => {
            // A star with five fat points.
            for i in 0..5 {
                let turn = rz(i as f32 / 5.0 * std::f32::consts::TAU);
                for z in [-1.0, 1.0] {
                    let (m, tip) = (v(0.0, 0.0, z * 0.12), turn * v(0.0, 0.42, 0.0));
                    let half = std::f32::consts::PI / 5.0;
                    let (a, b) = (turn * (rz(half) * v(0.0, 0.18, 0.0)), turn * (rz(-half) * v(0.0, 0.18, 0.0)));
                    p.glow.tri_out([m, tip, a], v(0.0, 0.0, z), shade(ink(0xFFD84A), 0.62));
                    p.glow.tri_out([m, b, tip], v(0.0, 0.0, z), shade(ink(0xFFB52A), 0.45));
                }
            }
        }
        2 => {
            p.solid.taper(v(-0.34, 0.0, 0.0), v(0.34, 0.0, 0.0), 0.11, 0.11, 9, paper());
            p.solid.taper(v(-0.07, 0.0, 0.0), v(0.07, 0.0, 0.0), 0.125, 0.125, 9, red());
            for x in [-0.36, 0.36] {
                p.metal.ball(v(x, 0.0, 0.0), Vec3::splat(0.09), 8, gold());
            }
        }
        _ => {
            // A moldling still in its pot.
            let clay = ink(0xC9743F);
            p.solid.lathe(
                v(0.0, -0.3, 0.0),
                &[(0.0, 0.0), (0.18, 0.0), (0.27, 0.26), (0.31, 0.27), (0.31, 0.35), (0.0, 0.33)],
                10,
                &[clay, clay, shade(clay, 1.2), shade(clay, 1.1), ink(0x4B3323)],
            );
            mushroom(&mut p.solid, v(0.0, 0.02, 0.0), 0.2, 0.17, ink(0x7FCB6A));
        }
    }
    p.solid.soft(42.0);
    p
}
