//! Den, larder and drill yard.

use crate::kit::*;

/// Beds, 0 to 4: nest, hammock, straw bed, hollow log, a drawer that is too small. `used` ones show who lives there.
pub fn bed(nr: u8, used: bool) -> Parts {
    let mut p = Parts::default();
    let seed = 40 + u32::from(nr);
    let blanket = cloth(u32::from(nr) * 2 + 1);
    let s = &mut p.solid;
    match nr % 5 {
        0 => {
            for i in 0..26 {
                let at = round(i, 26, 0.62 + 0.1 * chance(seed, i)) + v(0.0, 0.08 + 0.22 * chance(seed, i + 50), 0.0);
                let turn = ry(i as f32 / 26.0 * std::f32::consts::TAU + 0.5 * (chance(seed, i + 9) - 0.5))
                    * rz(0.5 * (chance(seed, i + 30) - 0.5));
                let c = if i % 3 == 0 { dark_wood() } else { shade(wood(), 0.8 + 0.5 * chance(seed, i)) };
                s.taper(at - turn * v(0.3, 0.0, 0.0), at + turn * v(0.3, 0.0, 0.0), 0.035, 0.02, 4, c);
            }
            s.lathe(
                Vec3::ZERO,
                &[(0.72, 0.0), (0.74, 0.18), (0.58, 0.22), (0.3, 0.1), (0.0, 0.08)],
                12,
                &[dark_wood(), wood(), straw(), shade(straw(), 0.85)],
            );
            for i in 0..5 {
                let at = round(i, 5, 0.5) + v(0.0, 0.2, 0.0);
                s.cuboid(at, v(0.13, 0.012, 0.04), ry(i as f32 * 1.7), ink(0xF4F0E4));
            }
        }
        1 => {
            for x in [-0.88, 0.88f32] {
                s.taper(v(x, 0.0, 0.0), v(x * 1.06, 1.15, 0.0), 0.08, 0.055, 7, wood());
                s.taper(v(x, 0.0, -0.3), v(x, 0.55, 0.0), 0.05, 0.05, 5, dark_wood());
                s.ball(v(x * 1.06, 1.17, 0.0), Vec3::splat(0.09), 7, red());
            }
            // Cloth that sags between the posts, in stripes.
            let at = |i: u32, z: f32| {
                let t = i as f32 / 10.0 * 2.0 - 1.0;
                let wide = 0.42 * (1.0 - t * t * 0.75).max(0.08);
                v(t * 0.86, 0.36 + 0.56 * t * t + 0.18 * z * z * (1.0 - t * t), z * wide)
            };
            for i in 0..10 {
                let c = if i % 2 == 0 { blanket } else { paper() };
                for (a, b) in [(-1.0, -0.4), (-0.4, 0.4), (0.4, 1.0)] {
                    let q = [at(i, b), at(i + 1, b), at(i + 1, a), at(i, a)];
                    s.quad(q, c);
                    s.quad([q[3], q[2], q[1], q[0]].map(|c| c - v(0.0, 0.015, 0.0)), shade(c, 0.6));
                }
            }
        }
        2 => {
            for z in [-0.42, 0.42] {
                plank(s, v(-0.82, 0.14, z), v(0.82, 0.14, z), 0.04, 0.12, wood());
            }
            for x in [-0.84, 0.84] {
                s.block(v(x, 0.24, 0.0), v(0.05, if x < 0.0 { 0.32 } else { 0.2 }, 0.48), 0.03, I, dark_wood());
            }
            cushion(s, v(0.0, 0.2, 0.0), v(0.78, 0.14, 0.4), I, straw());
            litter(s, v(0.1, 0.28, 0.0), 0.36, 16, seed, straw());
            cushion(s, v(-0.55, 0.36, 0.0), v(0.2, 0.09, 0.3), I, paper());
            s.block(v(0.32, 0.3, 0.0), v(0.44, 0.07, 0.44), 0.05, I, blanket);
            s.block(v(-0.08, 0.375, 0.0), v(0.09, 0.02, 0.44), 0.015, I, shade(blanket, 1.5));
        }
        3 => {
            // Half a log, soft with moss inside.
            let bark = ink(0x7A5236);
            for i in 0..9 {
                let a = |k: u32| std::f32::consts::PI * (1.0 + k as f32 / 9.0);
                let at = |k: u32, x: f32, r: f32| v(x, 0.46 + a(k).sin() * r, a(k).cos() * r);
                let c = shade(bark, 0.8 + 0.35 * chance(seed, i));
                s.quad([at(i, 0.9, 0.48), at(i + 1, 0.9, 0.48), at(i + 1, -0.9, 0.48), at(i, -0.9, 0.48)], c);
                s.quad([at(i, -0.9, 0.38), at(i + 1, -0.9, 0.38), at(i + 1, 0.9, 0.38), at(i, 0.9, 0.38)], pale_wood());
                for x in [-0.9, 0.9f32] {
                    s.quad_out([at(i, x, 0.38), at(i + 1, x, 0.38), at(i + 1, x, 0.48), at(i, x, 0.48)], v(x, 0.0, 0.0), pale_wood());
                }
            }
            for z in [-0.43, 0.43] {
                s.block(v(0.0, 0.47, z), v(0.9, 0.02, 0.05), 0.015, I, pale_wood());
            }
            cushion(s, v(0.0, 0.24, 0.0), v(0.84, 0.12, 0.33), I, moss());
            cushion(s, v(-0.6, 0.38, 0.0), v(0.18, 0.09, 0.24), I, ink(0xE9C6D2));
            mushroom(s, v(0.72, 0.3, 0.42), 0.28, 0.13, ink(0xE8864A));
        }
        _ => {
            s.block(v(0.0, 0.2, 0.0), v(0.78, 0.2, 0.46), 0.03, I, wood());
            s.block(v(0.0, 0.385, 0.0), v(0.7, 0.02, 0.38), 0.01, I, dark_wood());
            p.metal.ball(v(0.0, 0.22, 0.5), Vec3::splat(0.07), 8, brass());
            for (i, x) in [-0.45, 0.0, 0.45f32].into_iter().enumerate() {
                cushion(s, v(x, 0.42, 0.0), v(0.27, 0.12, 0.36), I, cloth(i as u32 + 2));
            }
        }
    }
    if used {
        // Slippers, a bone for later, a mug, and a doll nobody may mention.
        let s = &mut p.solid;
        for (x, turn) in [(-0.1, 0.2), (0.08, -0.1)] {
            s.block(v(x, 0.05, 0.78), v(0.055, 0.045, 0.12), 0.03, ry(turn), blanket);
        }
        long_bone(s, v(0.55, 0.06, 0.72), ry(0.5 + f32::from(nr)), 0.17);
        s.lathe(v(-0.62, 0.0, 0.72), &[(0.08, 0.0), (0.09, 0.17), (0.07, 0.17), (0.0, 0.1)], 8, &[pale_wood(), pale_wood(), dark_wood()]);
        let doll = v(-0.66, 0.36, -0.3);
        s.ball(doll, v(0.09, 0.12, 0.07), 7, red());
        s.ball(doll + v(0.0, 0.17, 0.0), Vec3::splat(0.075), 7, ink(0xF0CDA0));
        s.block(v(0.36, 0.45, 0.05), v(0.32, 0.035, 0.4), 0.03, ry(0.25) * rz(0.12), shade(blanket, 1.25));
    }
    p.finish(seed)
}

/// A bed of growing mushrooms.
pub fn mushrooms(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 60 + u32::from(nr);
    let caps = [ink(0xE05A3C), ink(0xE8A23C), ink(0xB765C9), ink(0x4DA8C0)];
    let s = &mut p.solid;
    s.lathe(
        Vec3::ZERO,
        &[(0.8, 0.0), (0.82, 0.16), (0.72, 0.2), (0.4, 0.27), (0.0, 0.3)],
        11,
        &[dark_wood(), wood(), ink(0x4B3524), ink(0x5C432B)],
    );
    for i in 0..11 {
        let c = round(i, 11, 0.8);
        s.block(
            c + v(0.0, 0.14, 0.0),
            v(0.1, 0.15, 0.05),
            0.03,
            ry(i as f32 / 11.0 * std::f32::consts::TAU),
            shade(wood(), 0.8 + 0.4 * chance(seed, i)),
        );
    }
    for i in 0..6 {
        let at = if i == 0 { v(0.0, 0.24, 0.0) } else { round(i, 5, 0.42 + 0.1 * chance(seed, i)) + v(0.0, 0.2, 0.0) };
        let big = if i == 0 { 1.0 } else { 0.42 + 0.35 * chance(seed, i + 5) };
        mushroom(s, at, 0.55 * big, 0.36 * big, caps[(u32::from(nr) + i / 3) as usize % 4]);
    }
    // One in each bed glows a little.
    p.glow.ball(v(0.56, 0.36, 0.1), v(0.09, 0.07, 0.09), 7, shade(ink(0x7CF0B0), 0.35));
    p.finish(seed)
}
/// A frame with roots and strings of onions hanging down.
pub fn roots(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.8, 0.8] {
        s.taper(v(x, 0.0, 0.0), v(x, 1.75, 0.0), 0.06, 0.05, 6, wood());
        plank(s, v(x, 0.03, -0.28), v(x, 0.03, 0.28), 0.05, 0.03, dark_wood());
    }
    plank(s, v(-0.95, 1.72, 0.0), v(0.95, 1.72, 0.0), 0.05, 0.045, dark_wood());
    let kinds = [ink(0xE98A3A), ink(0xD9517A), ink(0xF0DDA8), ink(0x9C5FB0)];
    for i in 0..6u32 {
        let x = -0.62 + 0.25 * i as f32;
        let c = kinds[(i + u32::from(nr)) as usize % 4];
        let y = 1.45 - 0.16 * (i % 3) as f32;
        s.taper(v(x, y, 0.0), v(x, 1.7, 0.0), 0.012, 0.012, 3, straw());
        if i % 2 == 0 {
            s.lathe(
                v(x, y - 0.55, 0.0),
                &[(0.0, 0.0), (0.05, 0.16), (0.1, 0.42), (0.07, 0.54), (0.0, 0.56)],
                7,
                &[shade(c, 0.85), c, c, shade(c, 1.2)],
            );
            for k in 0..3 {
                s.taper(v(x, y, 0.0), v(x, y + 0.04, 0.0) + round(k, 3, 0.12), 0.02, 0.035, 4, ink(0x7DB54A));
            }
        } else {
            for k in 0..4 {
                s.ball(
                    v(x + 0.03 * (k % 2) as f32, y - 0.13 * k as f32, 0.05 * (k % 2) as f32),
                    v(0.085, 0.075, 0.085),
                    7,
                    shade(c, 0.9 + 0.08 * k as f32),
                );
            }
        }
    }
    p.finish(70 + u32::from(nr))
}
/// The pot, with a soup that looks back.
pub fn pot() -> Parts {
    let mut p = Parts::default();
    for i in 0..5 {
        let at = round(i, 5, 0.42);
        p.solid.taper(at + v(0.0, 0.07, 0.0), v(0.0, 0.14, 0.0), 0.075, 0.06, 6, dark_wood());
        p.glow.lathe(
            at * 0.62 + v(0.0, 0.1, 0.0),
            &[(0.0, 0.0), (0.11, 0.1), (0.0, 0.36)],
            5,
            &[shade(fire_core(), 0.8), shade(fire(), 0.7)],
        );
    }
    for i in 0..9 {
        p.solid.block(round(i, 9, 0.66) + v(0.0, 0.08, 0.0), v(0.14, 0.09, 0.11), 0.04, ry(i as f32 * 0.7), stone());
    }
    let c = dark_iron();
    p.metal.lathe(
        v(0.0, 0.3, 0.0),
        &[(0.0, 0.0), (0.38, 0.06), (0.6, 0.3), (0.62, 0.52), (0.5, 0.7), (0.58, 0.76), (0.5, 0.78), (0.46, 0.66)],
        14,
        &[c, c, shade(c, 1.15), c, shade(c, 1.3), shade(c, 1.4), shade(c, 0.7)],
    );
    let soup = ink(0x9CCB3A);
    p.solid.plate(v(0.0, 0.98, 0.0), 0.5, 14, shade(soup, 1.25), soup);
    for (x, z, r) in [(0.2, 0.1, 0.1), (-0.2, 0.2, 0.07), (0.0, -0.24, 0.08)] {
        p.solid.ball(v(x, 0.98, z), v(r, r * 0.8, r), 7, shade(soup, 1.45));
    }
    for x in [-0.17, 0.02] {
        p.solid.ball(v(x, 1.0, 0.02), Vec3::splat(0.075), 7, paper());
        p.solid.ball(v(x, 1.05, 0.06), Vec3::splat(0.035), 5, ink(0x201820));
    }
    p.solid.taper(v(-0.1, 0.95, -0.2), v(-0.42, 1.75, -0.4), 0.035, 0.045, 6, pale_wood());
    for x in [-0.64, 0.64] {
        p.metal.tube(&[v(x, 0.72, -0.12), v(x * 1.18, 0.66, 0.0), v(x, 0.72, 0.12)], 0.035, 0.035, 5, iron());
    }
    let mut p = p;
    p.solid.soft(42.0);
    p.metal.soft(42.0);
    p
}
/// A meal, 0 to 4: pies with faces, a mushroom with a bite out, a roast of something vegetable.
pub fn meal(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let crust = ink(0xDE9A48);
    s.lathe(Vec3::ZERO, &[(0.2, 0.0), (0.34, 0.05), (0.32, 0.07), (0.0, 0.05)], 12, &[pale_wood(), shade(pale_wood(), 1.2), wood()]);
    let eyes = |s: &mut Shape, y: f32, z: f32, apart: f32| {
        for x in [-apart, apart] {
            s.ball(v(x, y, z), Vec3::splat(0.045), 6, paper());
            s.ball(v(x, y + 0.02, z + 0.03), Vec3::splat(0.022), 5, ink(0x201820));
        }
    };
    match nr % 4 {
        0 => {
            s.lathe(
                v(0.0, 0.05, 0.0),
                &[(0.21, 0.0), (0.28, 0.15), (0.31, 0.17), (0.26, 0.23), (0.14, 0.29), (0.0, 0.31)],
                12,
                &[crust, shade(crust, 1.15), crust, shade(crust, 1.1), shade(crust, 1.2)],
            );
            for i in 0..12 {
                s.ball(round(i, 12, 0.29) + v(0.0, 0.22, 0.0), Vec3::splat(0.045), 5, shade(crust, 0.85));
            }
            for i in 0..3 {
                s.cuboid(round(i, 3, 0.09) + v(0.0, 0.345, 0.0), v(0.02, 0.012, 0.06), ry(i as f32 * 2.094), ink(0x8C2F2A));
            }
            eyes(s, 0.3, 0.17, 0.07);
        }
        1 => {
            mushroom(s, v(0.0, 0.04, 0.0), 0.42, 0.32, ink(0xE2523C));
            eyes(s, 0.2, 0.12, 0.05);
        }
        2 => {
            // A turnip in the pose of a roast bird.
            let c = ink(0xD98842);
            s.ball(v(0.0, 0.22, 0.0), v(0.25, 0.18, 0.3), 11, c);
            for x in [-0.2, 0.2f32] {
                s.taper(v(x, 0.2, 0.1), v(x * 1.3, 0.34, 0.33), 0.09, 0.04, 7, shade(c, 1.1));
                s.ball(v(x * 1.34, 0.36, 0.37), Vec3::splat(0.05), 6, bone());
            }
            for i in 0..6 {
                s.ball(round(i, 6, 0.3) + v(0.0, 0.07, 0.0), Vec3::splat(0.055), 6, if i % 2 == 0 { moss() } else { red() });
            }
        }
        _ => {
            for (y, r, c) in [(0.05, 0.27, ink(0xC97B4E)), (0.16, 0.22, ink(0xF0C9A0)), (0.27, 0.16, ink(0xC97B4E))] {
                s.lathe(
                    v(0.0, y, 0.0),
                    &[(r * 0.9, 0.0), (r, 0.03), (r, 0.08), (r * 0.85, 0.11), (0.0, 0.11)],
                    11,
                    &[c, c, shade(c, 1.1), shade(c, 1.15)],
                );
            }
            s.ball(v(0.0, 0.42, 0.0), Vec3::splat(0.06), 7, red());
            eyes(s, 0.22, 0.2, 0.07);
        }
    }
    p.solid.soft(42.0);
    p
}

/// Who gets beaten in the yard: a straw man, a target on a swivel, a sack with a rude face.
pub fn dummy(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let sack = ink(0xD0A565);
    for i in 0..2 {
        plank(s, ry(i as f32 * 1.571) * v(-0.45, 0.05, 0.0), ry(i as f32 * 1.571) * v(0.45, 0.05, 0.0), 0.07, 0.05, dark_wood());
    }
    let dark = ink(0x33241E);
    match nr % 3 {
        0 => {
            s.taper(v(0.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 0.06, 0.06, 6, wood());
            s.taper(v(-0.66, 1.18, 0.0), v(0.66, 1.18, 0.0), 0.05, 0.05, 6, wood());
            s.lathe(
                v(0.0, 0.62, 0.0),
                &[(0.1, 0.0), (0.27, 0.06), (0.24, 0.3), (0.31, 0.58), (0.2, 0.74), (0.08, 0.76)],
                9,
                &[straw(), sack, shade(sack, 1.08), sack, red()],
            );
            for x in [-0.62, 0.62f32] {
                for k in 0..5 {
                    let out = round(k, 5, 0.12);
                    s.taper(v(x * 0.9, 1.18, 0.0), v(x * 1.2, 1.18 + out.z, out.x), 0.035, 0.012, 4, straw());
                }
            }
            s.ball(v(0.0, 1.6, 0.0), v(0.21, 0.23, 0.2), 10, sack);
            // A pot for a helmet.
            p.metal.lathe(v(0.0, 1.66, 0.0), &[(0.27, 0.0), (0.25, 0.04), (0.23, 0.14), (0.0, 0.24)], 10, &[iron()]);
            for x in [-0.08, 0.08] {
                for a in [-0.8, 0.8] {
                    s.cuboid(v(x, 1.6, 0.195), v(0.05, 0.011, 0.02), rz(a), dark);
                }
            }
            s.cuboid(v(0.0, 1.49, 0.185), v(0.08, 0.011, 0.02), rz(0.2), dark);
        }
        1 => {
            s.taper(v(0.0, 0.0, 0.0), v(0.0, 1.62, 0.0), 0.075, 0.06, 7, wood());
            s.taper(v(-0.75, 1.3, 0.0), v(0.62, 1.3, 0.0), 0.055, 0.055, 6, dark_wood());
            for (r, z, c) in [(0.4, 0.03, paper()), (0.3, 0.045, red()), (0.2, 0.06, paper()), (0.1, 0.075, red())] {
                s.taper(v(0.0, 1.2, 0.02), v(0.0, 1.2, 0.06 + z), r, r, 14, c);
            }
            p.metal.taper(v(-0.75, 0.86, 0.0), v(-0.75, 1.28, 0.0), 0.015, 0.015, 4, iron());
            p.metal.ball(v(-0.75, 0.78, 0.0), Vec3::splat(0.13), 8, dark_iron());
            s.block(v(0.68, 1.3, 0.0), v(0.05, 0.22, 0.2), 0.03, I, cloth(1));
            for (x, y) in [(0.13, 1.28), (-0.2, 1.05)] {
                s.taper(v(x, y, 0.12), v(x * 1.3, y + 0.05, 0.5), 0.012, 0.012, 4, pale_wood());
            }
        }
        _ => {
            for x in [-0.6, 0.6] {
                plank(s, v(x, 0.0, 0.0), v(x * 0.72, 1.95, 0.0), 0.06, 0.05, wood());
            }
            plank(s, v(-0.6, 1.92, 0.0), v(0.6, 1.92, 0.0), 0.06, 0.05, dark_wood());
            p.metal.taper(v(0.0, 1.5, 0.0), v(0.0, 1.9, 0.0), 0.02, 0.02, 4, iron());
            s.lathe(
                v(0.0, 0.5, 0.0),
                &[(0.0, 0.0), (0.24, 0.05), (0.31, 0.3), (0.27, 0.72), (0.14, 0.94), (0.06, 1.0), (0.1, 1.06), (0.0, 1.04)],
                10,
                &[leather(), leather(), shade(leather(), 1.15), leather(), leather(), shade(leather(), 1.3)],
            );
            for x in [-0.1, 0.1] {
                s.ball(v(x, 1.1, 0.25), v(0.05, 0.05, 0.03), 6, paper());
            }
            s.tube(&[v(-0.13, 0.95, 0.27), v(0.0, 0.89, 0.29), v(0.13, 0.95, 0.27)], 0.018, 0.018, 4, dark);
            s.cuboid(v(0.18, 0.75, 0.26), v(0.09, 0.08, 0.02), ry(0.5) * rz(0.3), cloth(0));
        }
    }
    p.finish(80 + u32::from(nr))
}
/// Weapons against the wall behind it.
pub fn rack(nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    for x in [-0.72, 0.72] {
        s.block(v(x, 0.6, 0.0), v(0.05, 0.6, 0.06), 0.02, I, dark_wood());
    }
    for y in [0.35, 1.0] {
        s.block(v(0.0, y, 0.03), v(0.8, 0.045, 0.05), 0.02, I, wood());
    }
    for i in 0..5u32 {
        let x = -0.54 + 0.27 * i as f32;
        let turn = rx(-0.08) * rz(0.05 * (chance(3, i) - 0.5));
        let up = |y: f32| v(x, 0.0, 0.12) + turn * v(0.0, y, 0.0);
        match (i + u32::from(nr)) % 4 {
            0 => {
                p.solid.taper(up(0.05), up(1.45), 0.028, 0.028, 5, pale_wood());
                p.metal.lathe(up(1.4), &[(0.02, 0.0), (0.08, 0.08), (0.0, 0.36)], 4, &[iron()]);
            }
            1 => {
                p.metal.block(up(0.55), v(0.05, 0.5, 0.014), 0.012, turn, iron());
                p.metal.block(up(1.06), v(0.14, 0.03, 0.03), 0.015, turn, brass());
                p.solid.taper(up(1.08), up(1.27), 0.03, 0.03, 5, leather());
                p.metal.ball(up(1.31), Vec3::splat(0.045), 6, brass());
            }
            2 => {
                p.solid.taper(up(0.05), up(1.25), 0.03, 0.03, 5, wood());
                p.metal.block(up(1.12) + v(0.1, 0.0, 0.0), v(0.1, 0.15, 0.018), 0.016, turn, iron());
            }
            _ => {
                p.solid.taper(up(0.05), up(1.0), 0.03, 0.04, 5, dark_wood());
                p.solid.ball(up(1.12), Vec3::splat(0.12), 8, shade(wood(), 1.1));
                for k in 0..6 {
                    let out = round(k, 6, 0.11);
                    p.metal.taper(up(1.12) + out, up(1.12) + out * 1.8, 0.022, 0.0, 4, iron());
                }
            }
        }
    }
    // A round shield in the middle, so that it reads from afar.
    let c = cloth(u32::from(nr));
    p.solid.taper(v(0.0, 0.68, 0.17), v(0.0, 0.68, 0.23), 0.3, 0.26, 12, c);
    p.solid.cuboid(v(0.0, 0.68, 0.22), v(0.05, 0.27, 0.02), I, paper());
    p.metal.ball(v(0.0, 0.68, 0.24), v(0.09, 0.09, 0.05), 8, brass());
    p.finish(90)
}
/// Barrels and crates of the larder, against the wall behind them.
pub fn stores(nr: u8) -> Parts {
    let mut p = Parts::default();
    let c = wood();
    let barrel = |p: &mut Parts, at: Vec3, k: f32, full: Ink| {
        p.solid.lathe(
            at,
            &[(0.24 * k, 0.0), (0.32 * k, 0.32 * k), (0.25 * k, 0.66 * k), (0.2 * k, 0.66 * k), (0.0, 0.62 * k)],
            11,
            &[c, shade(c, 1.12), pale_wood(), full],
        );
        for y in [0.13, 0.48] {
            p.metal.lathe(at + v(0.0, y * k, 0.0), &[(0.295 * k, 0.0), (0.315 * k, 0.03), (0.295 * k, 0.07)], 11, &[dark_iron()]);
        }
    };
    if nr % 2 == 0 {
        barrel(&mut p, v(-0.38, 0.0, 0.0), 1.15, ink(0x7A2E48));
        barrel(&mut p, v(0.32, 0.0, 0.1), 0.95, moss());
        p.solid.taper(v(-0.38, 0.25, 0.3), v(-0.38, 0.22, 0.46), 0.03, 0.035, 6, pale_wood());
    } else {
        for i in 0..4 {
            let y = 0.08 + 0.13 * i as f32;
            for z in [-0.28, 0.28] {
                p.solid.block(v(-0.2, y, z), v(0.44, 0.05, 0.03), 0.015, I, shade(c, 0.85 + 0.1 * i as f32));
            }
            for x in [-0.61, 0.21] {
                p.solid.block(v(x, y, 0.0), v(0.03, 0.05, 0.28), 0.015, I, shade(c, 0.8 + 0.1 * i as f32));
            }
        }
        // Turnips, apples and one that has eyes.
        for i in 0..11 {
            let at = v(-0.5 + 0.62 * chance(5, i), 0.46 + 0.1 * chance(6, i), -0.18 + 0.36 * chance(7, i));
            p.solid.ball(at, Vec3::splat(0.11), 8, [red(), ink(0xE9A13B), ink(0xE4C7E0)][i as usize % 3]);
        }
        for x in [-0.25, -0.13] {
            p.solid.ball(v(x, 0.62, 0.22), Vec3::splat(0.035), 6, paper());
        }
        barrel(&mut p, v(0.58, 0.0, 0.05), 0.8, ink(0xE9C27A));
    }
    p.finish(75 + u32::from(nr))
}
/// A heap of straw that nobody has made a bed of yet.
pub fn straw_pile(nr: u8) -> Parts {
    let mut p = Parts::default();
    let seed = 47 + u32::from(nr);
    p.solid.lathe(
        Vec3::ZERO,
        &[(0.62, 0.0), (0.55, 0.1), (0.3, 0.2), (0.0, 0.22)],
        10,
        &[shade(straw(), 0.72), shade(straw(), 0.88), straw()],
    );
    litter(&mut p.solid, v(0.0, 0.1, 0.0), 0.62, 26, seed, straw());
    p.finish(seed)
}
