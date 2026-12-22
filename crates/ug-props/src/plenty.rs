//! What fills larder, yard, forge, guard post and vault: things in heaps, on racks and on hooks.

use crate::kit::*;

/// Hams, sausages and garlic on hooks under a beam on the wall behind.
pub fn hams(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    s.block(v(0.0, 1.84, 0.06), v(0.92, 0.05, 0.06), 0.02, I, dark_wood());
    for i in 0..6u32 {
        let x = -0.75 + 0.3 * i as f32;
        let k = 0.9 + 0.3 * chance(17 + u32::from(nr), i);
        s.taper(v(x, 1.62, 0.12), v(x, 1.82, 0.1), 0.012, 0.012, 3, straw());
        match (i + u32::from(nr)) % 3 {
            0 => {
                let c = ink(0xD9705A);
                s.lathe(
                    v(x, 1.64 - 0.52 * k, 0.13),
                    &[(0.0, 0.0), (0.12 * k, 0.07), (0.14 * k, 0.2 * k), (0.05, 0.42 * k), (0.03, 0.5 * k), (0.045, 0.53 * k), (0.0, 0.54 * k)],
                    8,
                    &[shade(c, 0.8), c, shade(c, 1.15), ink(0xF0C9A0), bone(), bone()],
                );
            }
            1 => {
                for n in 0..4 {
                    let at = v(x + 0.03 * (n % 2) as f32, 1.55 - 0.17 * n as f32, 0.12);
                    s.lathe(at - v(0.0, 0.09, 0.0), &[(0.0, 0.0), (0.05, 0.03), (0.055, 0.13), (0.0, 0.17)], 6, &[ink(0xA8432F), ink(0xC25A3A)]);
                }
            }
            _ => {
                for n in 0..5u32 {
                    let at = v(x + 0.06 * ((n % 2) as f32 - 0.5), 1.58 - 0.1 * n as f32, 0.13);
                    s.ball(at, v(0.065, 0.06, 0.065), 6, if nr % 2 == 0 { ink(0xF3EBD8) } else { ink(0xC98AB0) });
                }
            }
        }
    }
    p.finish(76)
}
/// Shelves with cheeses, loaves and jars, back against the wall.
pub fn pantry(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.82, 0.82] {
        s.block(v(x, 0.8, 0.0), v(0.045, 0.8, 0.2), 0.02, I, dark_wood());
    }
    for row in 0..3u32 {
        let y = 0.2 + 0.55 * row as f32;
        s.block(v(0.0, y, 0.0), v(0.8, 0.03, 0.21), 0.012, I, wood());
        let mut x = -0.62;
        for i in 0..4u32 {
            let c = [ink(0xF5B93A), ink(0xD9913C), ink(0xF0DDA8)][(i + row) as usize % 3];
            match (i + row * 2 + u32::from(nr)) % 4 {
                0 => s.lathe(v(x, y + 0.03, 0.02), &[(0.17, 0.0), (0.18, 0.08), (0.16, 0.15), (0.0, 0.16)], 10, &[shade(c, 0.9), c, shade(c, 1.2)]),
                1 => {
                    for k in 0..3 {
                        let at = v(x - 0.09 + 0.18 * (k % 2) as f32, y + 0.1 + 0.11 * (k / 2) as f32, 0.02);
                        s.ball(at + v(0.05 * (k / 2) as f32, 0.0, 0.0), v(0.1, 0.075, 0.16), 7, ink(0xC9843F));
                    }
                }
                2 => {
                    for (k, dx) in [-0.1, 0.1f32].into_iter().enumerate() {
                        let jam = [ink(0xC0304A), ink(0x8FBF3F), ink(0x7A4AB0)][(k + i as usize) % 3];
                        s.lathe(v(x + dx, y + 0.03, 0.04), &[(0.07, 0.0), (0.085, 0.13), (0.06, 0.18), (0.075, 0.2), (0.0, 0.25)], 7, &[jam, jam, paper(), cloth(k as u32)]);
                    }
                }
                _ => {
                    for k in 0..4 {
                        s.ball(v(x - 0.1 + 0.07 * k as f32, y + 0.1 + 0.05 * (k % 2) as f32, 0.03), Vec3::splat(0.07), 6, if k % 2 == 0 { red() } else { moss() });
                    }
                }
            }
            x += 0.41;
        }
    }
    p.finish(77)
}
/// Sacks that stand together; what is in them shows.
pub fn sacks(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 78 + u32::from(nr);
    for i in 0..3 + u32::from(nr % 2) {
        let at = round(i, 3 + u32::from(nr % 2), 0.3);
        let k = 0.85 + 0.4 * chance(seed, i);
        let c = shade([ink(0xC9A06A), ink(0xB08A5E), ink(0xD8BC8A)][i as usize % 3], 1.0);
        let full = [ink(0xF2D27A), ink(0xB5723C), ink(0x9CCB4A), ink(0xE9E2D0)][(i + u32::from(nr)) as usize % 4];
        p.solid.lathe(
            at,
            &[(0.2 * k, 0.0), (0.27 * k, 0.16 * k), (0.23 * k, 0.4 * k), (0.25 * k, 0.5 * k), (0.2 * k, 0.51 * k), (0.12 * k, 0.55 * k), (0.0, 0.58 * k)],
            9,
            &[shade(c, 0.85), c, c, shade(c, 1.25), full, shade(full, 1.15)],
        );
    }
    for i in 0..6 {
        let at = round(i, 6, 0.62 + 0.14 * chance(seed, i + 9));
        p.solid.ball(at + v(0.0, 0.05, 0.0), v(0.07, 0.055, 0.06), 6, [ink(0xB5723C), ink(0x9CCB4A), ink(0xE58A3A)][(i % 3) as usize]);
    }
    p.finish(seed)
}

/// A straw target full of arrows, its back to the wall.
pub fn target(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.4, 0.4] {
        plank(s, v(x, 0.0, 0.22), v(x * 0.6, 1.75, -0.08), 0.05, 0.04, dark_wood());
    }
    let lean = rx(-0.12);
    let at = v(0.0, 0.98, 0.06);
    let out = |z: f32| at + lean * v(0.0, 0.0, z);
    s.taper(out(-0.1), out(0.08), 0.62, 0.62, 16, straw());
    for (i, (r, c)) in [(0.56, paper()), (0.42, red()), (0.28, paper()), (0.13, red())].into_iter().enumerate() {
        s.taper(out(0.06), out(0.09 + 0.008 * i as f32), r, r, 16, c);
    }
    for i in 0..4 + u32::from(nr) {
        let hit = lean * v((chance(81 + u32::from(nr), i) - 0.5) * 0.8, (chance(82, i) - 0.5) * 0.8, 0.1);
        let tail = at + hit + v(0.04, 0.05 + 0.05 * chance(83, i), 0.42);
        s.taper(at + hit, tail, 0.012, 0.012, 4, pale_wood());
        s.cuboid(tail, v(0.045, 0.006, 0.07), ry(0.1), cloth(i));
        s.cuboid(tail, v(0.006, 0.045, 0.07), ry(0.1), cloth(i));
    }
    p.finish(84)
}
/// Between the fighters: a scarred post, bales of straw, weights, a barrel of wooden swords.
pub fn yard_piece(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    match nr % 4 {
        0 => {
            s.lathe(Vec3::ZERO, &[(0.3, 0.0), (0.26, 0.1), (0.16, 0.12), (0.15, 1.45), (0.12, 1.55), (0.0, 1.57)], 9, &[dark_wood(), dark_wood(), wood(), pale_wood()]);
            for i in 0..7 {
                s.lathe(v(0.0, 0.62 + 0.055 * i as f32, 0.0), &[(0.155, 0.0), (0.19, 0.027), (0.155, 0.055)], 9, &[ink(0xE4CFA0)]);
            }
            for i in 0..5 {
                let turn = ry(i as f32 * 1.9);
                s.block(turn * v(0.0, 1.12 + 0.07 * i as f32, 0.145), v(0.09, 0.015, 0.03), 0.01, turn * rz(0.3), ink(0x3A2418));
            }
            for (y, a) in [(1.22, 0.6f32), (0.5, 2.6)] {
                let turn = ry(a);
                s.taper(turn * v(0.0, y, 0.1), turn * v(0.0, y, 0.6), 0.05, 0.04, 6, pale_wood());
            }
        }
        1 => {
            for (at, turn) in [(v(0.0, 0.21, -0.18), 0.1), (v(0.08, 0.21, 0.3), -0.15), (v(0.02, 0.62, 0.04), 0.7)] {
                s.block(at, v(0.42, 0.2, 0.22), 0.05, ry(turn), straw());
                for x in [-0.2, 0.2] {
                    s.cuboid(at + ry(turn) * v(x, 0.0, 0.0), v(0.018, 0.206, 0.226), ry(turn), ink(0x8A3A2A));
                }
            }
            litter(s, Vec3::ZERO, 0.8, 16, 85, straw());
        }
        2 => {
            for (z, r, long) in [(-0.22, 0.24, 0.42), (0.3, 0.17, 0.32)] {
                p.metal.taper(v(-long, r, z), v(long, r, z), 0.035, 0.035, 6, iron());
                for x in [-long, long] {
                    p.solid.ball(v(x, r, z), Vec3::splat(r), 9, dark_stone());
                }
            }
            p.solid.block(v(0.55, 0.14, -0.28), v(0.16, 0.14, 0.16), 0.04, ry(0.4), stone());
            p.metal.ring(v(0.55, 0.285, -0.28), 0.05, 0.08, 8, iron(), iron());
        }
        _ => {
            s.lathe(Vec3::ZERO, &[(0.25, 0.0), (0.33, 0.33), (0.27, 0.66), (0.22, 0.66), (0.0, 0.5)], 11, &[wood(), shade(wood(), 1.12), pale_wood(), dark_wood()]);
            for y in [0.15, 0.5] {
                p.metal.lathe(v(0.0, y, 0.0), &[(0.31, 0.0), (0.325, 0.03), (0.31, 0.06)], 11, &[dark_iron()]);
            }
            for i in 0..5 {
                let (foot, head) = (round(i, 5, 0.1) + v(0.0, 0.4, 0.0), round(i, 5, 0.32) + v(0.0, 1.05 + 0.15 * chance(86, i), 0.0));
                let c = if i % 2 == 0 { pale_wood() } else { iron() };
                p.solid.taper(foot, head, 0.035, 0.03, 4, c);
                let on = (head - foot).normalize_or(Vec3::Y);
                p.solid.cuboid(head - on * 0.16, v(0.12, 0.02, 0.025), ry(i as f32 * 1.26), dark_wood());
                p.solid.ball(head, Vec3::splat(0.04), 5, red());
            }
        }
    }
    p.finish(87)
}

/// Forge: 0 bars fresh from the fire, 1 a suit of armour on its stand, 2 a trough with blades in it, 3 iron in stacks.
pub fn forge_piece(nr: u8) -> Parts {
    let mut p = Parts::default();
    match nr % 4 {
        0 | 3 => {
            p.solid.block(v(0.0, 0.05, 0.0), v(0.5, 0.05, 0.42), 0.03, I, dark_wood());
            for (row, many) in [4u32, 3, 2].into_iter().enumerate() {
                for i in 0..many {
                    let x = (i as f32 - (many - 1) as f32 / 2.0) * 0.23;
                    let at = v(x, 0.16 + 0.115 * row as f32, 0.0);
                    if nr % 4 == 0 && row == 2 {
                        p.glow.block(at, v(0.1, 0.055, 0.32), 0.03, I, shade(fire(), 0.55));
                    } else {
                        let c = if nr % 4 == 0 { ink(0x8A6A66) } else { [iron(), brass(), ink(0xB87048)][i as usize % 3] };
                        p.metal.block(at, v(0.1, 0.055, 0.32), 0.03, I, c);
                    }
                }
            }
        }
        1 => {
            let c = ink(0xB4BCCE);
            p.solid.lathe(Vec3::ZERO, &[(0.3, 0.0), (0.27, 0.07), (0.05, 0.1), (0.045, 0.8)], 8, &[dark_wood(), wood()]);
            p.metal.lathe(
                v(0.0, 0.62, 0.0),
                &[(0.3, 0.0), (0.2, 0.17), (0.29, 0.45), (0.26, 0.6), (0.1, 0.68)],
                10,
                &[shade(c, 0.75), c, shade(c, 1.15), shade(c, 1.25)],
            );
            for x in [-0.32, 0.32] {
                p.metal.ball(v(x, 1.2, 0.0), v(0.15, 0.13, 0.16), 8, shade(c, 1.1));
                p.metal.taper(v(x * 1.05, 1.1, 0.0), v(x * 1.3, 0.72, 0.08), 0.075, 0.06, 7, shade(c, 0.85));
            }
            p.metal.ball(v(0.0, 1.5, 0.0), v(0.16, 0.2, 0.18), 10, c);
            p.solid.cuboid(v(0.0, 1.52, 0.165), v(0.11, 0.02, 0.03), I, ink(0x14121C));
            p.solid.block(v(0.0, 1.72, -0.06), v(0.02, 0.1, 0.18), 0.015, I, red());
        }
        _ => {
            for z in [-0.26, 0.26] {
                p.solid.block(v(0.0, 0.24, z), v(0.6, 0.2, 0.05), 0.02, I, wood());
            }
            for x in [-0.6, 0.6] {
                p.solid.block(v(x, 0.24, 0.0), v(0.05, 0.22, 0.3), 0.02, I, dark_wood());
                p.metal.cuboid(v(x * 0.7, 0.24, 0.0), v(0.03, 0.205, 0.325), I, dark_iron());
            }
            p.solid.cuboid(v(0.0, 0.36, 0.0), v(0.56, 0.01, 0.22), I, ink(0x3FA0C0));
            for (x, a, hot) in [(-0.3, 0.35f32, true), (-0.02, 0.25, false), (0.26, 0.4, false)] {
                let turn = rz(a) * rx(0.3);
                let up = |y: f32| v(x, 0.34, 0.02) + turn * v(0.0, y, 0.0);
                let blade = if hot { &mut p.glow } else { &mut p.metal };
                blade.block(up(0.2), v(0.05, 0.24, 0.014), 0.012, turn, if hot { shade(fire(), 0.5) } else { iron() });
                p.metal.block(up(0.46), v(0.13, 0.025, 0.03), 0.012, turn, brass());
                p.solid.taper(up(0.47), up(0.66), 0.03, 0.03, 5, leather());
            }
        }
    }
    p.finish(204)
}

/// Crossed swords behind the shield of the house, on the wall behind.
pub fn arms(owner: u8) -> Parts {
    let mut p = Parts::default();
    for side in [-1.0f32, 1.0] {
        let turn = rz(side * 0.75);
        let m = v(0.0, 1.5, 0.03);
        p.metal.block(m + turn * v(0.0, 0.16, 0.0), v(0.04, 0.52, 0.012), 0.01, turn, iron());
        p.metal.block(m + turn * v(0.0, -0.38, 0.0), v(0.13, 0.025, 0.025), 0.012, turn, brass());
        p.solid.taper(m + turn * v(0.0, -0.4, 0.0), m + turn * v(0.0, -0.58, 0.0), 0.028, 0.028, 5, leather());
    }
    let c = livery(owner);
    p.solid.taper(v(0.0, 1.5, 0.04), v(0.0, 1.5, 0.13), 0.34, 0.28, 14, c);
    p.metal.lathe(v(0.0, 1.5, 0.0), &[(0.0, 0.0)], 3, &[brass()]);
    for i in 0..14 {
        let (a, b) = (round(i, 14, 0.33), round(i + 1, 14, 0.33));
        p.metal.taper(v(a.x, 1.5 + a.z, 0.07), v(b.x, 1.5 + b.z, 0.07), 0.028, 0.028, 4, brass());
    }
    p.metal.ball(v(0.0, 1.5, 0.13), v(0.1, 0.1, 0.05), 8, gold());
    p
}
/// Crates and kegs, 0 to 2; one carries a lantern.
pub fn crates(nr: u8) -> Parts {
    let mut p = Parts::default();
    let one = |s: &mut Shape, at: Vec3, r: f32, turn: f32| {
        let turn = ry(turn);
        let c = wood();
        s.block(at + v(0.0, r, 0.0), Vec3::splat(r * 0.94), 0.02, turn, shade(c, 0.78));
        for x in [-1.0, 1.0] {
            for y in [0.12, 1.88] {
                s.cuboid(at + v(0.0, r * y, 0.0) + turn * v(0.0, 0.0, x * r * 0.94), v(r, r * 0.13, r * 0.08), turn, shade(c, 1.15));
                s.cuboid(at + v(0.0, r * y, 0.0) + turn * v(x * r * 0.94, 0.0, 0.0), v(r * 0.08, r * 0.13, r), turn, shade(c, 1.15));
            }
            s.cuboid(at + v(0.0, r, 0.0) + turn * v(0.0, 0.0, x * r * 0.95), v(r * 1.1, r * 0.1, r * 0.05), turn * rz(0.75), c);
        }
    };
    let s = &mut p.solid;
    one(s, v(-0.22, 0.0, -0.05), 0.3, 0.15);
    if nr % 3 != 1 {
        one(s, v(-0.18, 0.6, -0.04), 0.22, 0.6);
    }
    s.lathe(v(0.36, 0.0, 0.05), &[(0.2, 0.0), (0.27, 0.27), (0.21, 0.55), (0.0, 0.55)], 10, &[wood(), shade(wood(), 1.12), pale_wood()]);
    for y in [0.12, 0.4] {
        p.metal.lathe(v(0.36, y, 0.05), &[(0.25, 0.0), (0.268, 0.025), (0.25, 0.05)], 10, &[dark_iron()]);
    }
    if nr % 3 == 1 {
        // The lantern on the crate.
        let at = v(-0.22, 0.6, -0.05);
        p.metal.lathe(at, &[(0.1, 0.0), (0.1, 0.03), (0.0, 0.03)], 8, &[dark_iron()]);
        p.glow.lathe(at + v(0.0, 0.04, 0.0), &[(0.06, 0.0), (0.075, 0.09), (0.05, 0.18)], 7, &[shade(fire_core(), 0.75)]);
        p.metal.lathe(at + v(0.0, 0.2, 0.0), &[(0.1, 0.0), (0.03, 0.08), (0.0, 0.1)], 8, &[dark_iron()]);
    }
    p.finish(134)
}
/// The alarm bell's frame; the [`bell`] swings in it.
pub fn bell_frame() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.42, 0.42] {
        s.block(v(x, 0.9, 0.0), v(0.055, 0.9, 0.07), 0.02, I, dark_wood());
        s.block(v(x, 0.05, 0.0), v(0.08, 0.05, 0.32), 0.02, I, wood());
    }
    s.block(v(0.0, 1.78, 0.0), v(0.54, 0.055, 0.08), 0.02, I, wood());
    s.quad_out([v(-0.62, 1.84, 0.28), v(0.62, 1.84, 0.28), v(0.62, 2.1, 0.0), v(-0.62, 2.1, 0.0)], v(0.0, 1.0, 0.6), shade(red(), 0.45));
    s.quad_out([v(-0.62, 1.84, -0.28), v(0.62, 1.84, -0.28), v(0.62, 2.1, 0.0), v(-0.62, 2.1, 0.0)], v(0.0, 1.0, -0.6), shade(red(), 0.45));
    p.finish(135)
}
/// By its hook.
pub fn bell() -> Parts {
    let mut p = Parts::default();
    let g = ink(0xF2B040);
    p.metal.lathe(
        v(0.0, -0.62, 0.0),
        &[(0.24, 0.02), (0.29, 0.0), (0.27, 0.08), (0.18, 0.22), (0.15, 0.38), (0.06, 0.48), (0.0, 0.5)],
        12,
        &[shade(g, 0.6), shade(g, 1.2), g, shade(g, 1.1), shade(g, 1.25)],
    );
    p.metal.taper(v(0.0, -0.14, 0.0), Vec3::ZERO, 0.03, 0.03, 5, iron());
    p.solid.taper(v(0.0, -0.72, 0.0), v(0.0, -0.4, 0.0), 0.015, 0.015, 4, straw());
    p.solid.ball(v(0.0, -0.76, 0.0), Vec3::splat(0.05), 6, red());
    p.metal.soft(42.0);
    p
}

/// Bars and rows of coins, for the edge of a full vault.
pub fn bullion(nr: u8) -> Parts {
    let mut p = Parts::default();
    let g = gold();
    if nr % 2 == 0 {
        for (row, many) in [4u32, 3, 2, 1].into_iter().enumerate() {
            for i in 0..many {
                let x = (i as f32 - (many - 1) as f32 / 2.0) * 0.26;
                p.metal.block(v(x, 0.065 + 0.125 * row as f32, 0.0), v(0.115, 0.06, 0.28), 0.03, I, shade(g, 0.85 + 0.1 * (i % 3) as f32));
            }
        }
    } else {
        for i in 0..11u32 {
            let at = v(-0.55 + 0.22 * (i % 6) as f32, 0.0, -0.12 + 0.24 * (i / 6) as f32);
            let high = 0.14 + 0.42 * chance(91, i);
            p.metal.lathe(at, &[(0.092, 0.0), (0.092, high), (0.0, high)], 8, &[shade(g, 0.8), shade(g, 1.2)]);
            for k in 0..(high / 0.09) as u32 {
                p.metal.lathe(at + v(0.0, 0.05 + 0.09 * k as f32, 0.0), &[(0.095, 0.0), (0.095, 0.02)], 8, &[shade(g, 0.55)]);
            }
        }
    }
    p.metal.dusk(0.0, 0.25, 0.7);
    gilded(&mut p, 0.30);
    p
}
