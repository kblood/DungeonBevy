//! Cells and parlour: cages with gates that open, a light from far above, and comforts nobody asked for.

use crate::kit::*;

fn steel() -> Ink {
    ink(0x98A2BE)
}
fn plush() -> Ink {
    ink(0xD8486F)
}

/// A cage for one captive over most of a tile. Its back is at -z, against a wall when `walled`; the gate is at +z.
/// Hip-high: from above one looks at who sits in it, not at a thicket of bars. Nobody has climbed out yet; they are too polite.
pub fn cage(walled: bool, shut: bool) -> Parts {
    let mut p = Parts::default();
    // An empty one steps back behind those that are taken.
    let (r, high, c) = (0.9, 0.8, shade(steel(), if shut { 1.0 } else { 0.72 }));
    let bar = |p: &mut Parts, x: f32, z: f32| {
        p.metal.taper(v(x, 0.03, z), v(x, high, z), 0.026, 0.026, 4, c);
    };
    let back = if walled { -0.98 } else { -r };
    let posts: &[f32] = if walled { &[0.9] } else { &[-0.9, 0.9] };
    for x in [-r, r] {
        for z in posts {
            p.solid.block(v(x, 0.45, *z), v(0.085, 0.45, 0.085), 0.03, I, dark_stone());
            p.metal.lathe(v(x, 0.9, *z), &[(0.1, 0.0), (0.1, 0.05), (0.0, 0.2)], 4, &[brass()]);
        }
        for i in 0..4 {
            bar(&mut p, x, back + 0.2 + 0.43 * i as f32);
        }
    }
    if !walled {
        for i in 0..3 {
            bar(&mut p, -0.45 + 0.45 * i as f32, -r);
        }
    }
    for x in [-0.66, 0.66] {
        bar(&mut p, x, r);
    }
    // The gate stands a little higher than the rest, so that one sees which way it opens.
    for x in [-0.46, 0.46] {
        p.metal.taper(v(x, 0.0, r), v(x, 1.2, r), 0.045, 0.045, 4, c);
        p.metal.ball(v(x, 1.23, r), Vec3::splat(0.06), 5, brass());
    }
    for y in [0.14, 0.76] {
        for x in [-r, r] {
            p.metal.cuboid(v(x, y, (back + r) / 2.0), v(0.03, 0.035, (r - back) / 2.0), I, c);
        }
        if !walled {
            p.metal.cuboid(v(0.0, y, -r), v(r, 0.035, 0.03), I, c);
        }
        for x in [-0.66, 0.66] {
            p.metal.cuboid(v(x, y, r), v(0.23, 0.035, 0.03), I, c);
        }
    }
    // The gate itself.
    let (hinge, turn) = (v(-0.42, 0.0, r + 0.02), if shut { I } else { ry(-1.95) });
    for y in [0.16, 1.02] {
        p.metal.cuboid(hinge + turn * v(0.42, y, 0.0), v(0.42, 0.035, 0.03), turn, shade(c, 1.1));
    }
    for i in 0..4 {
        let at = hinge + turn * v(0.03 + 0.26 * i as f32, 0.0, 0.0);
        p.metal.taper(at + v(0.0, 0.08, 0.0), at + v(0.0, 1.08, 0.0), 0.03, 0.03, 4, shade(c, 1.1));
    }
    let lock = hinge + turn * v(0.72, 0.6, 0.0);
    p.metal.block(lock, v(0.11, 0.13, 0.07), 0.03, turn, gold());
    p.solid.cuboid(lock + turn * v(0.0, -0.02, 0.072), v(0.02, 0.05, 0.006), turn, ink(0x2A1A10));
    if shut {
        // A tag: this place is taken.
        p.solid.cuboid(hinge + v(0.3, 0.82, 0.05), v(0.13, 0.09, 0.008), rz(0.08), paper());
        for i in 0..2 {
            p.solid.cuboid(hinge + v(0.3, 0.85 - 0.06 * i as f32, 0.06), v(0.09, 0.008, 0.004), rz(0.08), red());
        }
    }
    p.finish(252)
}
/// A shaft to the surface behind three bars: the moon looks in.
pub fn window() -> Parts {
    let mut p = Parts::default();
    let cold = ink(0x8FBCFF);
    for (at, half) in [
        (v(0.0, 2.08, 0.0), v(0.5, 0.09, 0.12)),
        (v(0.0, 1.3, 0.02), v(0.52, 0.08, 0.15)),
        (v(-0.45, 1.69, 0.0), v(0.09, 0.32, 0.12)),
        (v(0.45, 1.69, 0.0), v(0.09, 0.32, 0.12)),
    ] {
        p.solid.block(at, half, 0.03, I, stone());
    }
    p.glow.quad([v(-0.37, 1.38, 0.02), v(0.37, 1.38, 0.02), v(0.37, 2.0, 0.02), v(-0.37, 2.0, 0.02)], shade(cold, 0.42));
    for x in [-0.18, 0.0, 0.18] {
        p.metal.taper(v(x, 1.36, 0.08), v(x, 2.02, 0.08), 0.028, 0.028, 5, dark_iron());
    }
    // The beam, and the bright patch where it meets the floor.
    let (a, none) = (shade(cold, 0.10), [0.0, 0.0, 0.0, 1.0]);
    for x in [-0.36, -0.12, 0.12] {
        let (l, r) = (x + 0.03, x + 0.21);
        for (y0, z0, z1) in [(1.98, 1.75, 0.0), (1.42, 1.1, 0.0)] {
            p.spark.quad_of([v(l * 1.3, 0.05, z0), v(r * 1.3, 0.05, z0), v(r, y0, z1), v(l, y0, z1)], [none, none, a, a]);
        }
        let q = [v(l * 1.3, 0.05, 1.75), v(r * 1.3, 0.05, 1.75), v(r * 1.3, 0.05, 1.05), v(l * 1.3, 0.05, 1.05)];
        p.spark.quad(q, shade(cold, 0.16));
    }
    p
}
/// Hooks with keys far larger than their locks.
pub fn keys() -> Parts {
    let mut p = Parts::default();
    p.solid.block(v(0.0, 1.55, 0.0), v(0.5, 0.13, 0.03), 0.02, I, wood());
    for (i, x) in [-0.34, -0.1, 0.16, 0.36].into_iter().enumerate() {
        let y = 1.36 - 0.04 * (i % 2) as f32;
        let c = if i == 2 { gold() } else { iron() };
        for k in 0..6 {
            let (a, b) = (round(k, 6, 0.065), round(k + 1, 6, 0.065));
            p.metal.taper(v(x + a.x, y + a.z, 0.06), v(x + b.x, y + b.z, 0.06), 0.017, 0.017, 4, c);
        }
        p.metal.taper(v(x, y - 0.06, 0.06), v(x, y - 0.38, 0.06), 0.018, 0.018, 4, c);
        for k in 0..2 {
            p.metal.cuboid(v(x + 0.045, y - 0.36 + 0.08 * k as f32, 0.06), v(0.045, 0.018, 0.014), I, c);
        }
    }
    p
}
/// A former guest, still sitting against his wall.
pub fn forgotten() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let c = bone();
    s.ball(v(0.0, 0.12, 0.0), v(0.16, 0.09, 0.11), 7, c);
    s.taper(v(0.0, 0.12, 0.0), v(0.03, 0.74, -0.08), 0.03, 0.03, 5, c);
    for i in 0..4 {
        let (y, w) = (0.38 + 0.1 * i as f32, 0.17 - 0.012 * i as f32);
        for x in [-1.0f32, 1.0] {
            s.tube(&[v(0.0, y + 0.03, -0.08), v(x * w, y, -0.03), v(x * w * 0.9, y - 0.03, 0.1), v(x * 0.04, y - 0.04, 0.13)], 0.017, 0.013, 4, c);
        }
    }
    skull(s, v(0.06, 0.9, 0.0), ry(0.35) * rz(-0.25) * rx(0.2), 0.15);
    for x in [-1.0f32, 1.0] {
        let knee = v(x * 0.22, 0.32, 0.42);
        s.taper(v(x * 0.1, 0.12, 0.05), knee, 0.035, 0.03, 5, c);
        s.ball(knee, Vec3::splat(0.05), 6, c);
        s.taper(knee, v(x * 0.26, 0.05, 0.75), 0.03, 0.025, 5, c);
        s.block(v(x * 0.26, 0.05, 0.82), v(0.05, 0.035, 0.1), 0.02, I, c);
        // One arm still hangs from the wall.
        let hand = if x < 0.0 { v(-0.42, 1.18, -0.1) } else { v(0.36, 0.06, 0.2) };
        let elbow = if x < 0.0 { v(-0.36, 0.84, 0.0) } else { v(0.32, 0.36, -0.02) };
        s.taper(v(x * 0.16, 0.7, -0.07), elbow, 0.025, 0.022, 5, c);
        s.taper(elbow, hand, 0.022, 0.02, 5, c);
    }
    p.metal.taper(v(-0.42, 1.14, -0.1), v(-0.42, 1.22, -0.1), 0.06, 0.06, 7, iron());
    p.metal.taper(v(-0.42, 1.2, -0.12), v(-0.42, 1.6, -0.16), 0.02, 0.02, 4, iron());
    litter(s, v(0.0, 0.0, 0.3), 0.6, 14, 9, straw());
    // His party hat.
    s.lathe(v(0.14, 1.0, 0.0), &[(0.09, 0.0), (0.0, 0.24)], 8, &[cloth(2)]);
    p.finish(253)
}

/// The stand of the tickling wheel; it turns in [`tickle_rotor`]. Looks along +z.
pub fn tickle_stand() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.42, 0.42] {
        plank(s, v(x, 0.0, -0.5), v(x, 1.05, 0.0), 0.05, 0.05, dark_wood());
        plank(s, v(x, 0.0, 0.5), v(x, 1.05, 0.0), 0.05, 0.05, dark_wood());
        s.block(v(x, 0.05, 0.0), v(0.06, 0.05, 0.62), 0.02, I, wood());
    }
    p.metal.taper(v(-0.56, 1.05, 0.0), v(0.62, 1.05, 0.0), 0.045, 0.045, 7, brass());
    p.metal.taper(v(0.6, 1.05, 0.0), v(0.6, 0.72, 0.12), 0.03, 0.03, 5, brass());
    p.solid.taper(v(0.58, 0.72, 0.12), v(0.78, 0.72, 0.12), 0.045, 0.045, 7, red());
    // Where the soles go.
    p.solid.block(v(0.0, 0.42, 0.84), v(0.36, 0.05, 0.12), 0.02, rx(-0.5), wood());
    for x in [-0.15, 0.15] {
        p.metal.ring(v(x, 0.5, 0.83), 0.075, 0.1, 9, brass(), brass());
    }
    p.solid.block(v(0.0, 0.2, 0.86), v(0.4, 0.2, 0.07), 0.03, I, plush());
    p.finish(143)
}
/// Turns round its own x.
pub fn tickle_rotor() -> Parts {
    let mut p = Parts::default();
    p.metal.taper(v(-0.3, 0.0, 0.0), v(0.3, 0.0, 0.0), 0.13, 0.13, 9, brass());
    let inks = [ink(0x4FC8F0), ink(0xF27FB0), ink(0xFFE08A), ink(0x8FE07A)];
    for i in 0..8u32 {
        let turn = rx(i as f32 / 8.0 * std::f32::consts::TAU);
        let x = if i % 2 == 0 { -0.13 } else { 0.13 };
        let c = inks[i as usize % 4];
        p.solid.taper(turn * v(x, 0.1, 0.0), turn * v(x, 0.86, 0.0), 0.018, 0.008, 4, bone());
        for (y0, y1, w0, w1) in [(0.3, 0.5, 0.05, 0.16), (0.5, 0.72, 0.16, 0.14), (0.72, 0.92, 0.14, 0.02)] {
            let q = [v(x - w0, y0, 0.0), v(x + w0, y0, 0.0), v(x + w1, y1, 0.03), v(x - w1, y1, 0.03)].map(|q| turn * q);
            p.solid.quad_out(q, turn * v(0.0, 0.0, 1.0), c);
            p.solid.quad_out(q.map(|q| q - turn * v(0.0, 0.0, 0.012)), turn * v(0.0, 0.0, -1.0), shade(c, 0.8));
        }
    }
    p
}
/// An iron cupboard with a severe face, upholstered inside. Its back is at -z.
pub fn maiden() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x6C6F8A);
    // Outline of the body from the foot to the shoulder: half width at a height.
    let rim = [(0.34, 0.0), (0.4, 0.5), (0.5, 1.15), (0.42, 1.45), (0.2, 1.55)];
    for w in rim.windows(2) {
        let ((a, y0), (b, y1)) = (w[0], w[1]);
        for x in [-1.0f32, 1.0] {
            let q = [v(x * a, y0, -0.24), v(x * a, y0, 0.2), v(x * b, y1, 0.2), v(x * b, y1, -0.24)];
            p.metal.quad_out(q, v(x, 0.1, 0.0), c);
            p.solid.quad_out(q.map(|q| v(q.x * 0.9, q.y, q.z)), v(-x, 0.0, 0.0), shade(plush(), 0.7));
            // The edge.
            let e = [v(x * a, y0, 0.2), v(x * a * 0.9, y0, 0.2), v(x * b * 0.9, y1, 0.2), v(x * b, y1, 0.2)];
            p.metal.quad_out(e, Vec3::Z, shade(c, 1.4));
        }
        p.solid.quad_out(
            [v(-a * 0.9, y0, -0.2), v(a * 0.9, y0, -0.2), v(b * 0.9, y1, -0.2), v(-b * 0.9, y1, -0.2)],
            Vec3::Z,
            shade(plush(), 0.95),
        );
        // The door, wide open to the left, seen from inside: more plush.
        let (hinge, turn) = (v(-0.5, 0.0, 0.2), ry(-2.1));
        let q = [v(0.5 - a, y0, 0.0), v(0.5 + a, y0, 0.0), v(0.5 + b, y1, 0.0), v(0.5 - b, y1, 0.0)].map(|q| hinge + turn * q);
        p.solid.quad_out(q, turn * v(0.0, 0.0, -1.0), shade(plush(), 1.05));
        p.metal.quad_out(q.map(|q| q + turn * v(0.0, 0.0, 0.06)), turn * v(0.0, 0.0, 1.0), c);
        for x in [-1.0f32, 1.0] {
            let e = [
                v(0.5 + x * a, y0, 0.0),
                v(0.5 + x * a, y0, 0.06),
                v(0.5 + x * b, y1, 0.06),
                v(0.5 + x * b, y1, 0.0),
            ]
            .map(|q| hinge + turn * q);
            p.metal.quad_out(e, turn * v(x, 0.0, 0.0), shade(c, 1.4));
        }
    }
    // Feathers where one would expect spikes.
    for i in 0..9u32 {
        let (x, y) = (-0.2 + 0.2 * (i % 3) as f32, 0.45 + 0.34 * (i / 3) as f32);
        let k = [ink(0xFFE9A8), ink(0x9FE0F4), ink(0xFFFFFF)][i as usize % 3];
        p.solid.taper(v(x, y, -0.19), v(x + 0.02, y + 0.08, 0.06), 0.035, 0.0, 4, k);
    }
    // Head and crown.
    p.metal.ball(v(0.0, 1.76, -0.02), v(0.24, 0.25, 0.22), 10, shade(c, 1.15));
    for x in [-0.09, 0.09] {
        p.solid.cuboid(v(x, 1.78, 0.19), v(0.045, 0.014, 0.02), rz(x * 3.0), ink(0x20202C));
    }
    p.solid.cuboid(v(0.0, 1.66, 0.19), v(0.05, 0.014, 0.02), I, red());
    p.metal.lathe(v(0.0, 1.92, -0.02), &[(0.17, 0.0), (0.2, 0.1), (0.17, 0.1)], 9, &[gold()]);
    p.metal.block(v(0.0, 0.03, -0.02), v(0.42, 0.04, 0.3), 0.02, I, shade(c, 0.8));
    p.finish(144)
}
/// A tall clock that is always five minutes to. Its [`pendulum`] swings in the lower half.
pub fn clock() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x7A3E2A);
    let s = &mut p.solid;
    s.block(v(0.0, 0.12, 0.0), v(0.34, 0.12, 0.2), 0.03, I, c);
    for x in [-0.25, 0.25] {
        s.block(v(x, 0.8, 0.0), v(0.045, 0.62, 0.16), 0.02, I, c);
    }
    s.cuboid(v(0.0, 0.8, -0.14), v(0.24, 0.62, 0.015), I, shade(c, 0.35));
    s.block(v(0.0, 1.66, 0.0), v(0.36, 0.3, 0.2), 0.04, I, shade(c, 1.15));
    s.tri([v(-0.4, 1.94, 0.18), v(0.4, 1.94, 0.18), v(0.0, 2.2, 0.18)], shade(c, 1.3));
    s.quad_out([v(-0.4, 1.94, 0.18), v(0.0, 2.2, 0.18), v(0.0, 2.2, -0.18), v(-0.4, 1.94, -0.18)], v(-0.5, 1.0, 0.0), c);
    s.quad_out([v(0.4, 1.94, 0.18), v(0.0, 2.2, 0.18), v(0.0, 2.2, -0.18), v(0.4, 1.94, -0.18)], v(0.5, 1.0, 0.0), c);
    s.taper(v(0.0, 1.66, 0.19), v(0.0, 1.66, 0.215), 0.25, 0.25, 14, ink(0xFFF4D8));
    for i in 0..12 {
        let at = round(i, 12, 0.2);
        s.cuboid(v(at.x, 1.66 + at.z, 0.22), v(0.012, 0.022, 0.004), rz(-(i as f32) * 0.524), ink(0x33241E));
    }
    s.cuboid(v(0.0, 1.73, 0.226), v(0.012, 0.09, 0.004), rz(0.03), ink(0x33241E));
    s.cuboid(v(-0.035, 1.73, 0.23), v(0.01, 0.075, 0.004), rz(0.5), red());
    p.metal.taper(v(0.0, 1.66, 0.2), v(0.0, 1.66, 0.222), 0.28, 0.265, 14, brass());
    p.finish(145)
}
pub fn pendulum() -> Parts {
    let mut p = Parts::default();
    p.metal.taper(Vec3::ZERO, v(0.0, -0.75, 0.0), 0.014, 0.014, 4, brass());
    p.metal.taper(v(0.0, -0.78, -0.02), v(0.0, -0.78, 0.03), 0.12, 0.12, 12, gold());
    p
}
/// Round tables: 0 tea, 1 a feast, 2 a night table.
pub fn round_table(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let (r, y) = if nr == 2 { (0.3, 0.45) } else { (0.52, 0.66) };
    let c = [ink(0xF3D9E0), wood(), dark_wood()][usize::from(nr) % 3];
    s.lathe(Vec3::ZERO, &[(0.3 * r * 2.0, 0.0), (0.1, 0.08), (0.07, y - 0.08)], 8, &[dark_wood()]);
    s.lathe(
        v(0.0, y - 0.05, 0.0),
        &[(r * 0.9, 0.0), (r, 0.01), (r, 0.05), (0.0, 0.055)],
        14,
        &[shade(c, 0.6), shade(c, 0.85), c],
    );
    let y = y + 0.01;
    match nr % 3 {
        0 => {
            // A cloth with a hem of points, a pot of tea, cups, and a cake nobody trusts.
            for i in 0..14 {
                let (a, b) = (round(i, 14, r + 0.01), round(i + 1, 14, r + 0.01));
                let m = (a + b) / 2.0 * 1.04;
                s.tri_out([a + v(0.0, y - 0.01, 0.0), b + v(0.0, y - 0.01, 0.0), m + v(0.0, y - 0.2, 0.0)], a, shade(plush(), 1.1));
            }
            let pot = ink(0x5FB6D8);
            s.lathe(v(0.0, y, 0.0), &[(0.08, 0.0), (0.15, 0.07), (0.14, 0.16), (0.07, 0.21), (0.0, 0.24)], 10, &[pot, shade(pot, 1.2), pot, paper()]);
            s.tube(&[v(0.13, y + 0.08, 0.0), v(0.22, y + 0.12, 0.0), v(0.26, y + 0.2, 0.0)], 0.03, 0.018, 5, pot);
            s.tube(&[v(-0.13, y + 0.16, 0.0), v(-0.23, y + 0.13, 0.0), v(-0.14, y + 0.06, 0.0)], 0.016, 0.016, 4, pot);
            for a in [0.6f32, 2.6] {
                let at = v(a.sin() * 0.36, y, a.cos() * 0.36);
                s.lathe(at, &[(0.1, 0.0), (0.11, 0.015), (0.04, 0.02), (0.07, 0.09), (0.0, 0.08)], 8, &[paper(), paper(), paper(), ink(0x8A4A22)]);
            }
            let cake = v(-0.28, y, 0.2);
            s.lathe(cake, &[(0.14, 0.0), (0.14, 0.09), (0.0, 0.1)], 10, &[ink(0xF0C98A), ink(0xF58FB4)]);
            s.ball(cake + v(0.0, 0.12, 0.0), Vec3::splat(0.03), 6, red());
        }
        1 => {
            let crust = ink(0xE2A04E);
            s.lathe(v(0.0, y, 0.0), &[(0.2, 0.0), (0.24, 0.07), (0.17, 0.14), (0.0, 0.17)], 11, &[pale_wood(), crust, shade(crust, 1.15)]);
            for i in 0..3 {
                s.cuboid(round(i, 3, 0.08) + v(0.0, y + 0.165, 0.0), v(0.016, 0.01, 0.05), ry(i as f32 * 2.09), ink(0x8C2F2A));
            }
            let cheese = v(0.33, y, 0.18);
            s.lathe(cheese, &[(0.13, 0.0), (0.13, 0.1), (0.0, 0.1)], 10, &[ink(0xF5B93A), ink(0xFFDD78)]);
            s.ball(v(-0.32, y + 0.06, 0.2), v(0.15, 0.07, 0.08), 8, ink(0xC9803C));
            s.ball(v(0.24, y + 0.07, -0.28), v(0.13, 0.1, 0.1), 8, ink(0xB9553A));
            long_bone(s, v(0.36, y + 0.09, -0.34), ry(0.8), 0.09);
            for (x, z, k) in [(-0.3, -0.24, red()), (-0.19, -0.31, moss()), (-0.36, -0.12, ink(0xE9A13B))] {
                s.ball(v(x, y + 0.05, z), Vec3::splat(0.06), 7, k);
            }
            s.lathe(v(0.06, y, 0.4), &[(0.05, 0.0), (0.055, 0.12), (0.04, 0.12), (0.0, 0.1)], 7, &[pale_wood(), pale_wood(), ink(0xFFF2D0)]);
        }
        _ => {
            candle(&mut p, v(-0.1, y, -0.06), 0.14, 0.04);
            p.solid.lathe(v(0.12, y, 0.08), &[(0.06, 0.0), (0.06, 0.11), (0.0, 0.09)], 7, &[cloth(1), ink(0x8FD0E0)]);
        }
    }
    p.finish(146)
}
/// A standing lamp with a fringe, far too cosy for the place.
pub fn parlour_lamp() -> Parts {
    let mut p = Parts::default();
    p.metal.lathe(Vec3::ZERO, &[(0.24, 0.0), (0.22, 0.05), (0.04, 0.1), (0.03, 1.45)], 9, &[brass()]);
    let c = ink(0xFF9A6A);
    p.glow.lathe(v(0.0, 1.3, 0.0), &[(0.34, 0.0), (0.3, 0.14), (0.14, 0.38)], 12, &[shade(c, 0.8), shade(c, 0.55)]);
    p.glow.plate(v(0.0, 1.31, 0.0), 0.33, 12, shade(fire_core(), 0.6), shade(c, 0.4));
    p.solid.lathe(v(0.0, 1.27, 0.0), &[(0.335, 0.0), (0.35, 0.05)], 12, &[plush()]);
    for i in 0..12 {
        p.metal.ball(round(i, 12, 0.34) + v(0.0, 1.24, 0.0), Vec3::splat(0.022), 4, gold());
    }
    p.finish(147)
}
/// It has one record, and everybody here knows it by heart.
pub fn gramophone() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x8A4A2E);
    p.solid.block(v(0.0, 0.42, 0.0), v(0.42, 0.34, 0.36), 0.05, I, c);
    p.solid.block(v(0.0, 0.8, 0.0), v(0.47, 0.05, 0.41), 0.03, I, shade(c, 1.35));
    for (x, z) in [(-0.34, -0.28), (0.34, -0.28), (-0.34, 0.28), (0.34, 0.28)] {
        p.solid.taper(v(x, 0.0, z), v(x, 0.1, z), 0.03, 0.05, 6, brass());
    }
    for x in [-0.2, 0.2] {
        p.solid.block(v(x, 0.42, 0.36), v(0.16, 0.24, 0.015), 0.01, I, shade(c, 0.75));
        p.metal.ball(v(x * 0.35, 0.42, 0.385), Vec3::splat(0.028), 6, gold());
    }
    p.metal.tube(&[v(-0.32, 0.84, -0.26), v(-0.34, 1.12, -0.28), v(-0.18, 1.24, -0.16), v(-0.02, 1.26, 0.02)], 0.03, 0.06, 7, brass());
    // The horn opens towards the room, like a flower.
    let mut horn = Shape::default();
    horn.lathe(Vec3::ZERO, &[(0.06, 0.0), (0.1, 0.18), (0.2, 0.36), (0.42, 0.52), (0.4, 0.53), (0.18, 0.36), (0.0, 0.2)], 12, &[brass(), brass(), gold(), gold(), ink(0xC23A5C), ink(0x7A1E3A)]);
    p.solid.add(&horn, v(-0.04, 1.24, 0.0), rx(0.95), 1.0);
    p.metal.tube(&[v(0.44, 0.5, 0.0), v(0.56, 0.5, 0.0), v(0.56, 0.38, 0.0)], 0.02, 0.02, 4, iron());
    p.finish(148)
}
pub fn record() -> Parts {
    let mut p = Parts::default();
    p.solid.taper(Vec3::ZERO, v(0.0, 0.02, 0.0), 0.3, 0.3, 16, ink(0x18141C));
    p.solid.plate(v(0.0, 0.024, 0.0), 0.1, 8, ink(0xF2C24A), ink(0xD8465A));
    p.solid.quad_out([v(0.12, 0.024, -0.012), v(0.28, 0.024, -0.03), v(0.28, 0.024, 0.03), v(0.12, 0.024, 0.012)], Vec3::Y, ink(0x6E6880));
    p
}
/// Somebody in a box who is very glad to see you. His neck begins at 0.62.
pub fn surprise_box() -> Parts {
    let mut p = Parts::default();
    for (i, turn) in (0..4).map(|i| (i, ry(i as f32 * std::f32::consts::FRAC_PI_2))) {
        let c = if i % 2 == 0 { ink(0xE8455F) } else { ink(0x3F9FD0) };
        p.solid.block(turn * v(0.0, 0.3, 0.3), v(0.32, 0.3, 0.03), 0.02, turn, c);
        p.solid.ball(turn * v(0.0, 0.3, 0.33), v(0.1, 0.1, 0.1), 7, ink(0xFFD65A));
        p.solid.block(turn * v(0.31, 0.3, 0.31), v(0.04, 0.32, 0.04), 0.015, I, gold());
    }
    p.solid.block(v(0.0, 0.74, -0.44), v(0.32, 0.03, 0.3), 0.02, rx(-1.0), ink(0xF2C24A));
    p.finish(149)
}
pub fn surprise() -> Parts {
    let mut p = Parts::default();
    // The spring.
    let turns: Vec<Vec3> = (0..25).map(|i| i as f32 / 24.0).map(|t| v((t * 22.0).sin() * 0.13, -0.5 + 0.85 * t, (t * 22.0).cos() * 0.13)).collect();
    p.metal.tube(&turns, 0.024, 0.024, 4, iron());
    let skin = ink(0xF4D3A8);
    p.solid.ball(v(0.0, 0.5, 0.0), v(0.2, 0.21, 0.19), 10, skin);
    p.solid.ball(v(0.0, 0.49, 0.2), Vec3::splat(0.055), 7, ink(0xE8455F));
    for x in [-0.075, 0.075f32] {
        p.solid.ball(v(x, 0.57, 0.165), v(0.03, 0.045, 0.02), 6, ink(0x201820));
        let tip = v(x * 5.0, 0.7, 0.0);
        p.solid.taper(v(x * 1.2, 0.64, 0.0), tip, 0.13, 0.03, 7, if x < 0.0 { ink(0x3F9FD0) } else { ink(0xE8455F) });
        p.solid.ball(tip, Vec3::splat(0.05), 6, ink(0xFFD65A));
    }
    p.solid.tube(&[v(-0.1, 0.43, 0.165), v(0.0, 0.37, 0.19), v(0.1, 0.43, 0.165)], 0.018, 0.018, 4, ink(0xB0243E));
    p.solid.lathe(v(0.0, 0.27, 0.0), &[(0.24, 0.0), (0.22, 0.05), (0.08, 0.07)], 10, &[ink(0xFFF4DC), ink(0x3F9FD0)]);
    p.solid.soft(42.0);
    p
}
/// Pictures of satisfied guests.
pub fn portrait(nr: u8) -> Parts {
    let mut p = Parts::default();
    let one = |p: &mut Parts, x: f32, y: f32, w: f32, h: f32, back: Ink, skin: Ink| {
        p.metal.block(v(x, y, 0.0), v(w, h, 0.03), 0.025, I, gold());
        p.solid.cuboid(v(x, y, 0.025), v(w * 0.8, h * 0.8, 0.012), I, back);
        p.solid.ball(v(x, y - h * 0.05, 0.03), v(w * 0.42, h * 0.42, 0.03), 9, skin);
        for e in [-0.16, 0.16] {
            p.solid.ball(v(x + w * e, y + h * 0.08, 0.055), v(0.028, 0.045, 0.012), 6, ink(0x201820));
        }
        p.solid.tube(&[v(x - w * 0.2, y - h * 0.16, 0.055), v(x, y - h * 0.26, 0.06), v(x + w * 0.2, y - h * 0.16, 0.055)], 0.012, 0.012, 4, red());
    };
    if nr % 2 == 0 {
        one(&mut p, -0.32, 1.5, 0.28, 0.34, ink(0x3E6E8A), ink(0x9CCB6A));
        one(&mut p, 0.36, 1.62, 0.2, 0.24, ink(0x7A4A7A), ink(0xF0CDA0));
    } else {
        one(&mut p, 0.0, 1.55, 0.38, 0.42, ink(0x8A3A4A), ink(0xE8D9B8));
    }
    p
}
/// Round carpets: 0 parlour, 1 study, 2 den, 3 shrine, 4 guard post. They lie on the floor.
pub fn rug(nr: u8) -> Parts {
    let mut p = Parts::default();
    let (a, b, c) = [
        (0xB23A5E, 0xF6DFC0, 0xE8B045),
        (0x2E3F8A, 0xE9C765, 0x4F8FC0),
        (0x9A5B2E, 0xE0B070, 0x3F7F8A),
        (0x5E2A6E, 0xE6B94C, 0xB04A8C),
        (0x7A2E2A, 0xC9A36A, 0x4A4650),
    ][usize::from(nr) % 5];
    let (a, b, c) = (ink(a), ink(b), ink(c));
    let r = 1.35;
    let y = 0.045;
    p.solid.plate(v(0.0, y, 0.0), r, 28, shade(a, 1.15), a);
    p.solid.ring(v(0.0, y + 0.003, 0.0), r * 0.84, r * 0.93, 28, b, b);
    p.solid.ring(v(0.0, y + 0.003, 0.0), r * 0.5, r * 0.55, 28, b, b);
    for i in 0..10 {
        let (m, t) = (round(i, 10, r * 0.68), ry(i as f32 / 10.0 * std::f32::consts::TAU));
        let q = [v(0.0, 0.0, 0.17), v(0.09, 0.0, 0.0), v(0.0, 0.0, -0.17), v(-0.09, 0.0, 0.0)].map(|q| m + t * q + v(0.0, y + 0.003, 0.0));
        p.solid.quad_out(q, Vec3::Y, if i % 2 == 0 { c } else { b });
    }
    for i in 0..5 {
        let (tip, l, k) = (round(i, 5, r * 0.44), round(i * 2 + 9, 10, r * 0.17), round(i * 2 + 1, 10, r * 0.17));
        let up = v(0.0, y + 0.004, 0.0);
        p.solid.tri_out([up, l + up, tip + up], Vec3::Y, b);
        p.solid.tri_out([up, tip + up, k + up], Vec3::Y, shade(b, 0.78));
    }
    for i in 0..36 {
        let (a, b_) = (round(i, 36, r), round(i, 36, r + 0.09));
        crate::floors::thread(&mut p.solid, a + v(0.0, y, 0.0), b_ + v(0.0, y - 0.01, 0.0), 0.014, b);
    }
    p.solid.grain(148, 0.07);
    p
}
