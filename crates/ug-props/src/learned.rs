//! Study, guard post and parlour: tables, paper and patience.

use crate::kit::*;

fn pile(s: &mut Shape, at: Vec3, many: u32, seed: u32, size: f32) {
    let mut y = at.y;
    for i in 0..many {
        let high = (0.03 + 0.025 * chance(seed, i)) * size;
        let half = v((0.15 + 0.06 * chance(seed, i + 9)) * size, high, (0.11 + 0.04 * chance(seed, i + 19)) * size);
        let slip = v(chance(seed, i + 29) - 0.5, 0.0, chance(seed, i + 39) - 0.5) * 0.07 * size;
        book(s, v(at.x, y + high, at.z) + slip, ry(chance(seed, i + 49) * 1.4 - 0.7), half, cloth(seed + i * 5));
        y += high * 2.0;
    }
}
fn open_book(s: &mut Shape, at: Vec3, turn: Quat, size: f32) {
    s.block(at, v(0.27, 0.015, 0.18) * size, 0.01, turn, leather());
    for side in [-1.0f32, 1.0] {
        let page = turn * rz(side * 0.16);
        s.block(at + turn * v(side * 0.125, 0.045, 0.0) * size, v(0.12, 0.014, 0.16) * size, 0.008, page, paper());
        for i in 0..4 {
            let line = v(side * 0.125, 0.062, -0.09 + 0.06 * i as f32) * size;
            s.cuboid(at + turn * line, v(0.08, 0.003, 0.007) * size, page, ink(0x5A4A4A));
        }
    }
}
fn quill(s: &mut Shape, at: Vec3, big: f32, c: Ink) {
    s.lathe(at, &[(0.05, 0.0), (0.06, 0.05), (0.03, 0.09), (0.0, 0.08)], 7, &[ink(0x2B2740)]);
    let tip = at + v(0.14, 0.42, -0.06) * big;
    s.taper(at + v(0.0, 0.06, 0.0), tip, 0.008, 0.004, 4, bone());
    s.quad_out(
        [at + v(0.04, 0.16, 0.0), at + v(0.16, 0.24, -0.04), tip + v(0.02, 0.04, 0.0), at + v(0.02, 0.32, -0.04)],
        v(0.3, 0.3, 1.0),
        c,
    );
    s.quad_out(
        [at + v(0.04, 0.16, 0.0), at + v(0.16, 0.24, -0.04), tip + v(0.02, 0.04, 0.0), at + v(0.02, 0.32, -0.04)],
        v(-0.3, -0.3, -1.0),
        c,
    );
}
fn table(s: &mut Shape, half: Vec3, c: Ink) {
    s.block(v(0.0, half.y * 2.0, 0.0), v(half.x, 0.045, half.z), 0.025, I, c);
    s.block(v(0.0, half.y * 2.0 - 0.09, 0.0), v(half.x - 0.08, 0.05, half.z - 0.08), 0.01, I, shade(c, 0.7));
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let at = v(x * (half.x - 0.1), half.y, z * (half.z - 0.1));
            s.block(at, v(0.055, half.y, 0.055), 0.02, I, shade(c, 0.85));
        }
    }
}

/// Desks 0 to 2; the reader stands on the +z side.
pub fn desk(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 100 + u32::from(nr);
    table(&mut p.solid, v(0.78, 0.38, 0.42), if nr == 1 { dark_wood() } else { wood() });
    let y = 0.81;
    open_book(&mut p.solid, v(0.0, y + 0.015, 0.12), rx(0.1), 1.25);
    pile(&mut p.solid, v(-0.55, y, -0.1), 3 + u32::from(nr), seed, 1.15);
    match nr % 3 {
        0 => {
            candle(&mut p, v(0.58, y, -0.18), 0.24, 0.045);
            candle(&mut p, v(0.46, y, -0.28), 0.14, 0.04);
            quill(&mut p.solid, v(0.52, y, 0.12), 1.0, ink(0x6EC6E0));
        }
        1 => {
            // A globe of a world that is not this one.
            p.metal.lathe(v(0.48, y, -0.08), &[(0.14, 0.0), (0.12, 0.03), (0.02, 0.05), (0.02, 0.14)], 9, &[brass()]);
            p.solid.ball(v(0.48, y + 0.32, -0.08), Vec3::splat(0.19), 12, ink(0x3E8FC4));
            for (a, b) in [(0.3, 0.2), (2.0, -0.3), (3.6, 0.5), (5.0, 0.0)] {
                let c = ry(a) * rx(-b) * v(0.0, 0.0, 0.15);
                p.solid.ball(v(0.48, y + 0.32, -0.08) + c, v(0.09, 0.07, 0.09), 7, ink(0x7DBB55));
            }
            candle(&mut p, v(0.2, y, -0.3), 0.2, 0.04);
        }
        _ => {
            // Bottles that must not be shaken.
            for (x, z, c, h) in [(0.36, -0.2, ink(0xE84FA0), 0.2), (0.56, -0.05, ink(0x54E08A), 0.15), (0.6, -0.28, ink(0xF0B43C), 0.26)] {
                p.glow.lathe(
                    v(x, y, z),
                    &[(0.0, 0.0), (0.08, 0.02), (0.09, 0.08), (0.035, h), (0.0, h)],
                    8,
                    &[shade(c, 0.35), shade(c, 0.3), shade(c, 0.2)],
                );
                p.solid.lathe(v(x, y + h, z), &[(0.036, 0.0), (0.045, 0.05), (0.0, 0.07)], 7, &[pale_wood()]);
            }
            skull(&mut p.solid, v(0.3, y + 0.1, 0.02), ry(-0.5), 0.09);
        }
    }
    // A stool for the reader's elbow, papers fallen down.
    for i in 0..3 {
        let at = v(chance(seed, i) - 0.5, 0.035, 0.55 + 0.25 * chance(seed, i + 3));
        p.solid.cuboid(at, v(0.1, 0.004, 0.13), ry(chance(seed, i + 6) * 3.0), paper());
    }
    p.finish(seed)
}
pub fn books(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 110 + u32::from(nr) * 7;
    pile(&mut p.solid, v(0.0, 0.0, 0.0), 7 + u32::from(nr) * 2, seed, 1.35);
    pile(&mut p.solid, v(0.42, 0.0, 0.16), 4, seed + 1, 1.2);
    pile(&mut p.solid, v(-0.34, 0.0, 0.3), 2 + u32::from(nr), seed + 2, 1.1);
    p.finish(seed)
}
/// A bookcase with its back to the wall behind it.
pub fn shelf(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 120 + u32::from(nr);
    let s = &mut p.solid;
    s.block(v(0.0, 1.0, -0.13), v(0.84, 1.0, 0.03), 0.01, I, shade(dark_wood(), 0.7));
    for x in [-0.84, 0.84] {
        s.block(v(x, 1.02, 0.02), v(0.05, 1.02, 0.18), 0.02, I, dark_wood());
    }
    for i in 0..4u32 {
        let y = 0.12 + 0.5 * i as f32;
        s.block(v(0.0, y, 0.02), v(0.82, 0.035, 0.17), 0.015, I, wood());
        let mut x = -0.74;
        let mut k = 0;
        while x < 0.7 {
            let nr = i * 20 + k;
            let (w, h) = (0.035 + 0.035 * chance(seed, nr), 0.13 + 0.07 * chance(seed, nr + 100));
            if chance(seed, nr + 200) > 0.13 && y < 1.6 {
                let lean = if chance(seed, nr + 300) > 0.85 { 0.22 } else { 0.0 };
                s.cuboid(v(x + w, y + 0.04 + h, 0.04), v(w, h, 0.12), rz(lean), cloth(nr * 7 + seed));
                let (a, b) = (v(x + 0.004, y + 0.04 + h * 1.3, 0.163), v(x + w * 2.0 - 0.004, y + 0.075 + h * 1.3, 0.163));
                if nr % 2 == 0 && lean == 0.0 {
                    s.quad([a, v(b.x, a.y, a.z), b, v(a.x, b.y, a.z)], gold());
                }
            }
            x += w * 2.0 + 0.012;
            k += 1;
        }
    }
    skull(s, v(-0.4, 1.8, 0.03), ry(0.3), 0.12);
    pile(s, v(0.35, 1.67, 0.0), 3, seed, 1.1);
    p.finish(seed)
}
/// Hangs in the air by itself.
pub fn floating_candle(nr: u8) -> Parts {
    let mut p = Parts::default();
    let h = 0.16 + 0.07 * f32::from(nr % 3);
    candle(&mut p, Vec3::ZERO, h, 0.05);
    p.solid.ball(v(0.045, -0.02, 0.0), v(0.02, 0.06, 0.02), 5, wax());
    p.solid.soft(42.0);
    p
}

/// The guards' table: a map, mugs, cards.
pub fn guard_table() -> Parts {
    let mut p = Parts::default();
    table(&mut p.solid, v(0.72, 0.35, 0.5), wood());
    let y = 0.75;
    let s = &mut p.solid;
    s.block(v(-0.1, y + 0.005, 0.0), v(0.42, 0.006, 0.3), 0.004, ry(0.12), paper());
    for i in 0..5 {
        let a = v(-0.4 + 0.13 * i as f32, y + 0.016, 0.12 * (i as f32 * 1.9).sin());
        s.cuboid(a, v(0.035, 0.002, 0.012), ry(i as f32), red());
    }
    s.cuboid(v(0.12, y + 0.016, 0.1), v(0.05, 0.002, 0.012), ry(0.8), dark_wood());
    s.cuboid(v(0.12, y + 0.016, 0.1), v(0.05, 0.002, 0.012), ry(-0.8), dark_wood());
    for (x, z) in [(0.52, 0.2), (0.45, -0.28), (-0.55, -0.32)] {
        s.lathe(v(x, y, z), &[(0.08, 0.0), (0.075, 0.17), (0.06, 0.17), (0.0, 0.14)], 8, &[pale_wood(), pale_wood(), ink(0xFFF2D0)]);
        s.tube(&[v(x + 0.07, y + 0.13, z), v(x + 0.14, y + 0.09, z), v(x + 0.07, y + 0.04, z)], 0.015, 0.015, 4, pale_wood());
    }
    candle(&mut p, v(-0.52, y, 0.3), 0.14, 0.05);
    p.finish(130)
}
pub fn stool() -> Parts {
    let mut p = Parts::default();
    p.solid.lathe(
        v(0.0, 0.36, 0.0),
        &[(0.0, 0.0), (0.2, 0.0), (0.23, 0.03), (0.21, 0.08), (0.0, 0.08)],
        10,
        &[dark_wood(), wood(), pale_wood(), wood()],
    );
    for i in 0..3 {
        p.solid.taper(round(i, 3, 0.22), round(i, 3, 0.12) + v(0.0, 0.38, 0.0), 0.035, 0.035, 5, dark_wood());
    }
    p.finish(131)
}
/// Spears and a shield in a barrel, against a wall.
pub fn spears(owner: u8) -> Parts {
    let mut p = Parts::default();
    let c = wood();
    p.solid.lathe(
        Vec3::ZERO,
        &[(0.24, 0.0), (0.31, 0.3), (0.26, 0.6), (0.2, 0.6), (0.0, 0.4)],
        11,
        &[c, shade(c, 1.1), pale_wood(), dark_wood()],
    );
    for y in [0.14, 0.47] {
        p.metal.lathe(v(0.0, y, 0.0), &[(0.295, 0.0), (0.31, 0.03), (0.295, 0.06)], 11, &[dark_iron()]);
    }
    for i in 0..5 {
        let foot = round(i, 5, 0.1) + v(0.0, 0.2, 0.0);
        let head = round(i, 5, 0.34) + v(0.0, 1.7 + 0.2 * chance(7, i), 0.0);
        p.solid.taper(foot, head, 0.025, 0.025, 5, pale_wood());
        let on = (head - foot).normalize_or(Vec3::Y);
        p.metal.taper(head - on * 0.02, head + on * 0.1, 0.03, 0.075, 4, iron());
        p.metal.taper(head + on * 0.1, head + on * 0.36, 0.075, 0.0, 4, iron());
        p.solid.cuboid(head - on * 0.12, v(0.05, 0.09, 0.012), ry(i as f32), livery(owner));
    }
    p.finish(132)
}
pub fn brazier() -> Parts {
    let mut p = Parts::default();
    for i in 0..3 {
        let (a, b) = (round(i, 3, 0.36), round(i, 3, 0.2) + v(0.0, 0.72, 0.0));
        p.metal.taper(a, b, 0.035, 0.035, 5, dark_iron());
    }
    let c = dark_iron();
    p.metal.lathe(
        v(0.0, 0.6, 0.0),
        &[(0.0, 0.0), (0.2, 0.03), (0.35, 0.22), (0.4, 0.24), (0.38, 0.29), (0.3, 0.24)],
        12,
        &[c, shade(c, 1.1), brass(), brass(), shade(c, 0.6)],
    );
    for i in 0..7 {
        let at = round(i, 7, 0.17 * (i % 3) as f32 * 0.8 + 0.05) + v(0.0, 0.84, 0.0);
        p.glow.block(at, v(0.09, 0.06, 0.08), 0.03, ry(i as f32), shade(fire(), 0.35 + 0.3 * chance(5, i)));
    }
    p.finish(133)
}

/// The comfortable chair, with straps. Looks along +z.
pub fn chair() -> Parts {
    let mut p = Parts::default();
    let plush = ink(0xC2476B);
    let s = &mut p.solid;
    s.block(v(0.0, 0.26, 0.0), v(0.52, 0.16, 0.46), 0.05, I, dark_wood());
    cushion(s, v(0.0, 0.5, 0.06), v(0.4, 0.13, 0.38), I, shade(plush, 1.2));
    s.block(v(0.0, 0.98, -0.42), v(0.46, 0.62, 0.12), 0.09, rx(-0.16), plush);
    for x in [-0.5, 0.5] {
        s.block(v(x, 0.58, 0.02), v(0.11, 0.2, 0.42), 0.08, I, plush);
        s.taper(v(x, 0.78, -0.36), v(x, 0.78, 0.46), 0.13, 0.13, 9, shade(plush, 1.1));
        p.metal.ball(v(x, 0.78, 0.47), v(0.08, 0.08, 0.03), 8, gold());
    }
    for x in [-0.44, 0.44] {
        s.ball(v(x, 1.5, -0.5), Vec3::splat(0.13), 8, shade(plush, 1.15));
    }
    for i in 0..5 {
        let at = v(-0.24 + 0.24 * (i % 3) as f32, 0.98 + 0.26 * (i / 3) as f32, -0.29 - 0.04 * (i / 3) as f32);
        p.metal.ball(at + v(if i >= 3 { 0.12 } else { 0.0 }, 0.0, 0.0), Vec3::splat(0.03), 5, gold());
    }
    // The straps, in case one wants to leave before the last form.
    let s = &mut p.solid;
    for x in [-0.5, 0.5] {
        s.block(v(x, 0.8, 0.22), v(0.15, 0.13, 0.05), 0.02, I, leather());
        p.metal.block(v(x, 0.94, 0.22), v(0.05, 0.02, 0.06), 0.01, I, brass());
    }
    s.block(v(0.0, 0.98, -0.26), v(0.47, 0.055, 0.05), 0.02, rx(-0.16), leather());
    p.metal.block(v(0.0, 0.98, -0.2), v(0.08, 0.07, 0.03), 0.015, I, brass());
    // A stool to put the bare feet on.
    s.block(v(0.0, 0.18, 0.78), v(0.26, 0.05, 0.16), 0.03, I, dark_wood());
    cushion(s, v(0.0, 0.27, 0.78), v(0.26, 0.08, 0.17), I, ink(0xF0CDA0));
    p.finish(140)
}
/// The feather, by its middle, so that it can tickle. Hangs on a chain from [`feather_stand`].
pub fn feather() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let c = [ink(0x4FC0E8), ink(0xF27FB0), ink(0xFFE08A)];
    let spine = |t: f32| v(0.75 - 1.5 * t, -0.1 + 0.28 * (t * 2.4).sin(), 0.0);
    for i in 0..10u32 {
        let (a, b) = (i as f32 / 10.0, (i + 1) as f32 / 10.0);
        s.taper(spine(a), spine(b), 0.03 * (1.1 - a), 0.03 * (1.1 - b), 5, bone());
        if i < 2 {
            continue;
        }
        let w = 0.3 * ((a - 0.15) * 3.4).sin().max(0.25);
        for side in [-1.0f32, 1.0] {
            let q = [spine(a), spine(b), spine(b) + v(-0.13, 0.05, side * w), spine(a) + v(-0.1, 0.05, side * w)];
            s.quad_out(q, Vec3::Y, shade(c[(i as usize / 2) % 3], if side > 0.0 { 1.0 } else { 0.88 }));
            s.quad_out(q.map(|p| p - v(0.0, 0.012, 0.0)), Vec3::NEG_Y, shade(c[(i as usize / 2) % 3], 0.6));
        }
    }
    p
}
pub fn feather_stand() -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    s.lathe(Vec3::ZERO, &[(0.36, 0.0), (0.32, 0.1), (0.1, 0.14)], 10, &[dark_wood(), wood()]);
    s.taper(v(0.0, 0.1, 0.0), v(0.0, 1.8, 0.0), 0.07, 0.055, 7, wood());
    s.tube(&[v(0.0, 1.75, 0.0), v(-0.25, 1.95, 0.0), v(-0.7, 1.95, 0.0)], 0.055, 0.04, 6, wood());
    p.metal.lathe(v(0.14, 0.95, 0.0), &[(0.0, -0.02), (0.2, 0.0), (0.2, 0.04), (0.0, 0.06)], 10, &[brass()]);
    p.metal.taper(v(0.14, 0.95, 0.06), v(0.14, 0.95, 0.3), 0.025, 0.025, 5, brass());
    p.metal.taper(v(-0.68, 1.45, 0.0), v(-0.68, 1.93, 0.0), 0.012, 0.012, 4, iron());
    p.finish(141)
}
/// Forms in three copies, higher than the clerk, and the stamp.
pub fn forms(nr: u8) -> Parts {
    let mut p = Parts::default();
    table(&mut p.solid, v(0.8, 0.38, 0.45), dark_wood());
    let s = &mut p.solid;
    let y = 0.8;
    for (x, z, many, seed) in [(-0.5, -0.1, 11, 1), (-0.12, -0.2, 17, 2), (0.24, -0.16, 8, 3)] {
        let mut up = y;
        for i in 0..many + u32::from(nr) * 2 {
            let h = 0.022 + 0.012 * chance(seed, i);
            let slip = v(chance(seed, i + 50) - 0.5, 0.0, chance(seed, i + 70) - 0.5) * 0.05;
            let c = match i % 6 {
                3 => ink(0xF2C6C6),
                5 => ink(0xC6DDF0),
                _ => paper(),
            };
            s.cuboid(
                v(x, up + h, z) + slip,
                v(0.15, h, 0.2),
                ry((chance(seed, i + 90) - 0.5) * 0.35),
                shade(c, 0.88 + 0.14 * (i % 2) as f32),
            );
            up += h * 2.0;
        }
    }
    // The form of the day, with its stamp print, and the stamp itself, larger than needed.
    s.cuboid(v(0.18, y + 0.012, 0.25), v(0.17, 0.004, 0.13), ry(0.1), paper());
    s.plate(v(0.24, y + 0.02, 0.27), 0.055, 10, red(), red());
    s.lathe(
        v(0.56, y, 0.12),
        &[(0.15, 0.0), (0.15, 0.06), (0.06, 0.09), (0.05, 0.26), (0.1, 0.34), (0.08, 0.43), (0.0, 0.46)],
        11,
        &[red(), dark_wood(), wood(), wood(), pale_wood()],
    );
    s.block(v(0.58, y + 0.02, -0.26), v(0.13, 0.03, 0.1), 0.01, I, ink(0x8C2030));
    quill(s, v(-0.34, y, 0.28), 1.1, ink(0xF27FB0));
    for i in 0..6 {
        let at = v(chance(11, i) * 1.7 - 0.85, 0.035 + 0.003 * i as f32, 0.45 + 0.4 * chance(12, i));
        s.cuboid(at, v(0.1, 0.003, 0.14), ry(chance(13, i) * 3.0), paper());
    }
    p.finish(142)
}
