//! Shrine, crypt and cells: solemn, but not sad.

use crate::kit::*;

/// The idol: a fat smiling toad with a lamp in its hands. Looks along +z.
pub fn idol() -> Parts {
    let mut p = Parts::default();
    let jade = ink(0x4E9E86);
    let s = &mut p.solid;
    s.block(v(0.0, 0.14, 0.0), v(0.72, 0.14, 0.66), 0.05, I, ink(0x8E4A63));
    s.block(v(0.0, 0.37, 0.0), v(0.58, 0.1, 0.52), 0.04, I, ink(0xB3627C));
    s.ball(v(0.0, 0.92, -0.04), v(0.52, 0.5, 0.44), 14, jade);
    s.ball(v(0.0, 0.84, 0.16), v(0.36, 0.36, 0.28), 12, ink(0xB9D8A0));
    s.ball(v(0.0, 1.52, 0.02), v(0.44, 0.3, 0.36), 14, shade(jade, 1.08));
    for x in [-1.0f32, 1.0] {
        s.ball(v(x * 0.26, 1.76, 0.1), Vec3::splat(0.14), 9, shade(jade, 1.1));
        p.glow.ball(v(x * 0.27, 1.78, 0.2), v(0.07, 0.05, 0.05), 7, shade(ink(0xFFC24A), 0.7));
        s.ball(v(x * 0.5, 0.62, 0.22), v(0.2, 0.17, 0.3), 9, shade(jade, 0.92));
        s.tube(&[v(x * 0.46, 1.16, 0.1), v(x * 0.52, 0.94, 0.36), v(x * 0.16, 0.94, 0.52)], 0.11, 0.09, 8, jade);
    }
    s.tube(&[v(-0.28, 1.5, 0.33), v(-0.12, 1.43, 0.38), v(0.12, 1.43, 0.38), v(0.28, 1.5, 0.33)], 0.02, 0.02, 4, ink(0x1E3A36));
    p.metal.lathe(v(0.0, 0.92, 0.55), &[(0.0, 0.0), (0.12, 0.03), (0.19, 0.12), (0.16, 0.12), (0.0, 0.06)], 10, &[gold()]);
    p.glow.lathe(
        v(0.0, 1.0, 0.55),
        &[(0.0, 0.0), (0.09, 0.08), (0.05, 0.2), (0.0, 0.34)],
        6,
        &[fire_core(), shade(ink(0xE46CFF), 0.8), shade(ink(0xA050F0), 0.6)],
    );
    p.metal.lathe(v(0.0, 1.78, 0.0), &[(0.24, 0.0), (0.27, 0.13), (0.24, 0.13)], 10, &[gold()]);
    for i in 0..5 {
        p.metal.taper(round(i, 5, 0.255) + v(0.0, 1.9, 0.0), round(i, 5, 0.29) + v(0.0, 2.06, 0.0), 0.05, 0.0, 4, gold());
    }
    p.finish(230)
}
pub fn candles(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 50 + u32::from(nr);
    p.solid.lathe(Vec3::ZERO, &[(0.36, 0.0), (0.3, 0.03), (0.0, 0.05)], 10, &[shade(wax(), 0.85), shade(wax(), 0.95)]);
    for i in 0..5 + u32::from(nr) {
        let at = round(i, 6, if i == 0 { 0.0 } else { 0.21 }) + v(0.0, 0.02, 0.0);
        candle(&mut p, at, 0.12 + 0.34 * chance(seed, i), 0.045 + 0.02 * chance(seed, i + 9));
    }
    if nr == 1 {
        skull(&mut p.solid, v(0.36, 0.14, 0.2), ry(0.6), 0.14);
    }
    p.finish(seed)
}
/// Neatly stacked bones, or what is left of somebody. 0 to 2 small, 3 stacked.
pub fn bones(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let seed = 55 + u32::from(nr);
    if nr >= 3 {
        for (row, many) in [4, 3, 2].into_iter().enumerate() {
            for i in 0..many {
                let x = (i as f32 - (many - 1) as f32 / 2.0) * 0.2;
                long_bone(s, v(x, 0.08 + 0.14 * row as f32, 0.0), ry(1.571), 0.3);
            }
        }
        skull(s, v(0.0, 0.56, 0.05), ry(0.2), 0.17);
        return p.finish(seed);
    }
    for i in 0..6 {
        let turn = ry(chance(seed, i) * 6.28) * rz(0.5 * (chance(seed, i + 9) - 0.3));
        let at = round(i, 6, 0.12 + 0.2 * chance(seed, i + 20)) + v(0.0, 0.07 + 0.1 * chance(seed, i + 30), 0.0);
        long_bone(s, at, turn, 0.15 + 0.08 * chance(seed, i + 40));
    }
    // Ribs like the hull of a small boat.
    for i in 0..4 {
        let z = -0.15 + 0.1 * i as f32;
        for x in [-1.0f32, 1.0] {
            s.tube(&[v(0.0, 0.04, z), v(x * 0.15, 0.1, z), v(x * 0.17, 0.24, z), v(x * 0.06, 0.31, z)], 0.02, 0.012, 4, bone());
        }
    }
    skull(s, v(0.08, 0.32, 0.16), ry(0.5) * rx(0.15), 0.16);
    if nr == 1 {
        s.lathe(v(-0.35, 0.03, 0.2), &[(0.18, 0.0), (0.15, 0.06), (0.06, 0.16), (0.0, 0.19)], 8, &[cloth(1)]);
    } else if nr == 2 {
        s.block(v(-0.3, 0.05, 0.22), v(0.2, 0.02, 0.035), 0.01, ry(0.6), pale_wood());
    }
    p.finish(seed)
}

/// Coffins, open: empty ones and one that is made up as a bed.
pub fn coffin(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = [ink(0x7B4C36), ink(0x5E5C74), ink(0x4C6A5E)][usize::from(nr) % 3];
    // Its outline: narrow feet, wide shoulders.
    let rim = [(-0.24, 0.9), (0.24, 0.9), (0.42, -0.45), (0.28, -0.9), (-0.28, -0.9), (-0.42, -0.45)];
    let box_ = |s: &mut Shape, grow: f32, y0: f32, y1: f32, c: Ink| {
        for i in 0..6 {
            let (a, b) = (rim[i], rim[(i + 1) % 6]);
            let at = |q: (f32, f32), y: f32| v(q.0 * grow, y, q.1 * grow);
            s.quad([at(a, y0), at(b, y0), at(b, y1), at(a, y1)], shade(c, if i % 2 == 0 { 1.0 } else { 0.88 }));
        }
    };
    let lid = |s: &mut Shape, grow: f32, y: f32, c: Ink| {
        for i in 0..6 {
            let (a, b) = (rim[i], rim[(i + 1) % 6]);
            s.tri([v(0.0, y, 0.0), v(a.0 * grow, y, a.1 * grow), v(b.0 * grow, y, b.1 * grow)], c);
        }
    };
    let s = &mut p.solid;
    box_(s, 1.0, 0.0, 0.42, c);
    for i in 0..6 {
        let (a, b) = (rim[i], rim[(i + 1) % 6]);
        let at = |q: (f32, f32), g: f32, y: f32| v(q.0 * g, y, q.1 * g);
        s.quad([at(a, 1.0, 0.42), at(b, 1.0, 0.42), at(b, 0.84, 0.42), at(a, 0.84, 0.42)], shade(c, 1.4));
        s.quad([at(b, 0.84, 0.16), at(a, 0.84, 0.16), at(a, 0.84, 0.42), at(b, 0.84, 0.42)], ink(0x7A2E48));
    }
    lid(s, 0.85, 0.16, ink(0x9A3E5C));
    cushion(s, v(0.0, 0.24, -0.6), v(0.2, 0.08, 0.15), I, paper());
    // The lid leans beside it.
    let mut cover = Shape::default();
    box_(&mut cover, 1.0, 0.0, 0.08, shade(c, 1.1));
    lid(&mut cover, 1.0, 0.08, shade(c, 1.2));
    cover.cuboid(v(0.0, 0.09, -0.35), v(0.04, 0.015, 0.3), I, bone());
    cover.cuboid(v(0.0, 0.09, -0.42), v(0.16, 0.015, 0.04), I, bone());
    s.add(&cover, v(0.55, 0.38, 0.08), ry(0.1) * rz(-1.05), 1.0);
    if nr % 3 == 1 {
        skull(s, v(0.0, 0.3, -0.45), rx(-0.9), 0.14);
        long_bone(s, v(0.0, 0.23, 0.05), ry(0.5), 0.2);
        long_bone(s, v(0.0, 0.25, 0.05), ry(-0.5), 0.2);
    }
    p.finish(240)
}
/// Gravestones, with their backs to the wall.
pub fn grave(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = ink(0x93A6A2);
    let s = &mut p.solid;
    let lean = rz([0.05, -0.09, 0.02][usize::from(nr) % 3]);
    s.block(v(0.0, 0.07, 0.0), v(0.42, 0.08, 0.2), 0.03, I, shade(c, 0.7));
    match nr % 3 {
        0 => {
            s.block(v(0.0, 0.5, 0.0), v(0.3, 0.38, 0.09), 0.04, lean, c);
            s.taper(lean * v(0.0, 0.86, -0.085), lean * v(0.0, 0.86, 0.085), 0.29, 0.29, 14, c);
        }
        1 => {
            s.block(v(0.0, 0.6, 0.0), v(0.1, 0.52, 0.09), 0.035, lean, c);
            s.block(lean * v(0.0, 0.76, 0.0), v(0.32, 0.1, 0.085), 0.035, lean, shade(c, 1.1));
        }
        _ => {
            s.block(v(0.0, 0.55, 0.0), v(0.2, 0.42, 0.16), 0.05, lean, c);
            s.taper(v(0.0, 0.95, 0.0), v(0.0, 1.3, 0.0), 0.24, 0.0, 4, shade(c, 1.1));
        }
    }
    for (y, w) in [(0.66, 0.15f32), (0.56, 0.18), (0.46, 0.12)] {
        s.cuboid(
            lean * v(0.0, y, if nr % 3 == 2 { 0.165 } else { 0.095 }),
            v(w.min(if nr % 3 == 1 { 0.07 } else { w }), 0.014, 0.006),
            lean,
            ink(0x3C4A48),
        );
    }
    s.ball(v(-0.22, 0.13, 0.15), v(0.16, 0.06, 0.09), 7, moss());
    for (i, x) in [0.2, 0.28].into_iter().enumerate() {
        s.taper(v(x, 0.12, 0.24), v(x + 0.03, 0.36, 0.28), 0.012, 0.012, 3, moss());
        s.ball(v(x + 0.03, 0.38, 0.28), Vec3::splat(0.045), 6, cloth(i as u32 * 4));
    }
    p.finish(241 + u32::from(nr))
}
pub fn green_lamp() -> Parts {
    let mut p = Parts::default();
    p.solid.lathe(
        Vec3::ZERO,
        &[(0.24, 0.0), (0.2, 0.12), (0.08, 0.18), (0.07, 0.8), (0.17, 0.9)],
        8,
        &[dark_stone(), stone(), stone(), dark_stone()],
    );
    p.metal.lathe(v(0.0, 0.88, 0.0), &[(0.0, 0.0), (0.18, 0.01), (0.2, 0.06)], 8, &[dark_iron()]);
    for i in 0..4 {
        p.metal.taper(round(i, 4, 0.18) + v(0.0, 0.92, 0.0), round(i, 4, 0.15) + v(0.0, 1.28, 0.0), 0.016, 0.016, 4, dark_iron());
    }
    p.metal.lathe(v(0.0, 1.27, 0.0), &[(0.2, 0.0), (0.16, 0.05), (0.04, 0.17), (0.0, 0.24)], 8, &[dark_iron()]);
    p.glow.lathe(
        v(0.0, 0.92, 0.0),
        &[(0.0, 0.0), (0.1, 0.08), (0.08, 0.2), (0.0, 0.34)],
        7,
        &[ink(0xD8FFD0), shade(soul(), 0.9), shade(soul(), 0.6)],
    );
    p.finish(245)
}

/// Bars along one side of a tile, the length of x.
pub fn bars() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x8087A0);
    for x in [-0.98, 0.98] {
        p.solid.block(v(x, 0.85, 0.0), v(0.09, 0.85, 0.09), 0.03, I, dark_stone());
        p.metal.taper(v(x, 1.7, 0.0), v(x, 1.95, 0.0), 0.08, 0.0, 4, brass());
    }
    for y in [0.16, 1.42] {
        p.metal.block(v(0.0, y, 0.0), v(0.94, 0.045, 0.045), 0.015, I, c);
    }
    for i in 0..6 {
        let x = -0.75 + 0.3 * i as f32;
        p.metal.taper(v(x, 0.03, 0.0), v(x, 1.58, 0.0), 0.034, 0.034, 6, c);
        p.metal.taper(v(x, 1.56, 0.0), v(x, 1.8, 0.0), 0.06, 0.0, 4, shade(c, 1.2));
    }
    p.finish(250)
}
/// The gap in the bars, with its gate standing open inwards (+z).
pub fn cell_gate() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x8087A0);
    for x in [-0.98, 0.98] {
        p.solid.block(v(x, 1.0, 0.0), v(0.11, 1.0, 0.11), 0.03, I, dark_stone());
        p.solid.ball(v(x, 2.08, 0.0), Vec3::splat(0.12), 8, stone());
    }
    p.metal.block(v(0.0, 1.92, 0.0), v(0.94, 0.05, 0.05), 0.015, I, c);
    let (hinge, turn) = (v(-0.86, 0.0, 0.04), ry(-1.35));
    for y in [0.2, 1.5] {
        p.metal.block(hinge + turn * v(0.42, y, 0.0), v(0.42, 0.04, 0.035), 0.012, turn, c);
    }
    for i in 0..5 {
        let at = hinge + turn * v(0.04 + 0.19 * i as f32, 0.0, 0.0);
        p.metal.taper(at + v(0.0, 0.1, 0.0), at + v(0.0, 1.62, 0.0), 0.03, 0.03, 6, c);
    }
    p.metal.block(hinge + turn * v(0.78, 0.9, 0.0), v(0.09, 0.13, 0.07), 0.02, turn, brass());
    p.finish(251)
}
/// Straw to sit on, a bowl; `busy` ones have been counted on for days.
pub fn pallet(nr: u8, busy: bool) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let seed = 256 + u32::from(nr);
    s.lathe(
        Vec3::ZERO,
        &[(0.72, 0.0), (0.66, 0.07), (0.4, 0.1), (0.0, 0.08)],
        10,
        &[shade(straw(), 0.7), shade(straw(), 0.85), shade(straw(), 0.95)],
    );
    litter(s, v(0.0, 0.07, 0.0), 0.68, 34, seed, straw());
    let bowl = v(0.62, 0.0, 0.6);
    s.lathe(
        bowl,
        &[(0.09, 0.0), (0.17, 0.09), (0.14, 0.09), (0.0, 0.06)],
        9,
        &[wood(), pale_wood(), if busy { ink(0xB9C46A) } else { dark_wood() }],
    );
    if busy {
        s.taper(bowl + v(0.02, 0.06, 0.0), bowl + v(0.16, 0.2, 0.05), 0.012, 0.02, 4, pale_wood());
        s.block(v(-0.62, 0.06, 0.58), v(0.1, 0.06, 0.06), 0.02, ry(0.5), ink(0xC98F4E));
    }
    p.metal.tube(&[v(-0.75, 0.05, -0.5), v(-0.5, 0.08, -0.56), v(-0.32, 0.1, -0.4), v(-0.1, 0.1, -0.5)], 0.025, 0.025, 4, iron());
    p.metal.ball(v(-0.8, 0.13, -0.56), Vec3::splat(0.15), 9, dark_iron());
    p.finish(seed)
}
/// Shackles and tally marks on the wall behind it.
pub fn shackles() -> Parts {
    let mut p = Parts::default();
    for x in [-0.34, 0.34f32] {
        p.metal.ball(v(x, 1.62, 0.02), v(0.08, 0.08, 0.04), 8, dark_iron());
        p.metal.tube(&[v(x, 1.6, 0.06), v(x * 1.1, 1.42, 0.08), v(x * 1.05, 1.24, 0.07)], 0.025, 0.025, 4, iron());
        for i in 0..8 {
            let (a, b) = (round(i, 8, 0.1), round(i + 1, 8, 0.1));
            let at = v(x * 1.05, 1.13, 0.08);
            p.metal.taper(at + v(a.x, a.z, 0.0), at + v(b.x, b.z, 0.0), 0.024, 0.024, 4, iron());
        }
    }
    for group in 0..2 {
        for i in 0..4 {
            p.solid.cuboid(v(-0.1 + 0.055 * i as f32, 0.95 - 0.24 * group as f32, 0.012), v(0.01, 0.075, 0.006), rz(0.08), bone());
        }
        p.solid.cuboid(v(-0.02, 0.95 - 0.24 * group as f32, 0.018), v(0.13, 0.01, 0.006), rz(0.5), bone());
    }
    p
}
