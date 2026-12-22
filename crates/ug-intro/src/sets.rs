//! The scenery of the film: a hill with a door, a corridor, a hall, the cells. Each stands far from the dungeon and from the
//! others, and only the one in the picture is drawn.

use bevy::math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use ug_canvas::{letter, width};
use ug_contract::DoorKind;
use ug_props::{Model, Parts};
use ug_shape::{Ink, chance, ink, mix, shade};
use ug_text::{Lang, text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Hill,
    Corridor,
    Hall,
    Cells,
    Dawn,
}
pub const SETS: [Set; 5] = [Set::Hill, Set::Corridor, Set::Hall, Set::Cells, Set::Dawn];
impl Set {
    /// Where it stands in the world.
    pub fn place(self) -> Vec3 {
        Vec3::Z * [-600.0, -900.0, -1200.0, -1500.0, -2100.0][self as usize]
    }
    /// The floor, from the middle of the set.
    pub fn floor(self, x: f32, z: f32) -> f32 {
        if matches!(self, Set::Hill | Set::Dawn) { ground(x, z) } else { 0.0 }
    }
    pub fn build(self, lang: Lang) -> Parts {
        match self {
            Set::Hill | Set::Dawn => hill(self == Set::Dawn, lang),
            Set::Corridor => corridor(),
            Set::Hall => hall(),
            Set::Cells => cells(),
        }
    }
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn ry(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// One model into another.
pub fn join(all: &mut Parts, o: &Parts, at: Vec3, turn: Quat, size: Vec3) {
    all.solid.put(&o.solid, at, turn, size);
    all.metal.put(&o.metal, at, turn, size);
    all.glow.put(&o.glow, at, turn, size);
    all.water.put(&o.water, at, turn, size);
    all.ghost.put(&o.ghost, at, turn, size);
    all.spark.put(&o.spark, at, turn, size);
}
fn put(all: &mut Parts, model: Model, at: Vec3, degrees: f32, size: f32) {
    join(all, &model.build(), at, ry(degrees), Vec3::splat(size));
}

/// The path to the door winds a little.
pub fn path(z: f32) -> f32 {
    1.5 * (z * 0.17).sin() * smooth((z - 3.0) / 8.0)
}
fn ground(x: f32, z: f32) -> f32 {
    let off = smooth(((x - path(z)).abs() - 1.6) / 6.0);
    let mound = 5.6 * smooth(1.0 - v(x * 0.9, 0.0, z + 8.5).length() / 11.5) * smooth((-0.3 - z + (x.abs() - 1.6).max(0.0) * 1.4) / 1.8);
    let waves = 0.55 * ((x * 0.23 + 1.0).sin() * (z * 0.19).cos() + 0.7) * off;
    mound + waves - 7.0 * smooth((z - 21.0) / 34.0)
}

fn hill(dawn: bool, lang: Lang) -> Parts {
    let mut p = Parts::default();
    let (grass, dry, earth) = (ink(0x4F7A45), ink(0x7F8A4A), ink(0xB08A5C));
    let step = 1.1;
    let at = |i: i32, k: i32| {
        let (x, z) = (i as f32 * step, k as f32 * step);
        // The turf goes over the roof of the porch.
        let roof = if (-1..=1).contains(&i) && (-3..0).contains(&k) { 3.08 } else { f32::MIN };
        v(x, ground(x, z).max(roof), z)
    };
    for i in -46..46 {
        for k in -26..62 {
            // The hole in the hill, where the door stands.
            let porch = (-2..=1).contains(&i) && (-4..0).contains(&k);
            if (-1..=0).contains(&i) && k == -1 {
                continue;
            }
            let seed = ((i + 60) * 200 + k + 60) as u32;
            let mid = (at(i, k) + at(i + 1, k + 1)) / 2.0;
            let far = (mid.x - path(mid.z)).abs();
            let road = if mid.z > -0.5 { 1.0 - smooth((far - 0.75 - 0.35 * chance(seed, 3)) / 0.5) } else { 0.0 };
            let c = mix(mix(grass, dry, chance(seed, 1) * 0.8), earth, road);
            p.solid.quad([at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)], shade(c, 0.8 + 0.35 * chance(seed, 2)));
            if road < 0.2 && !porch && chance(seed, 7) < 0.55 && mid.z < 40.0 {
                let c = shade(mix(grass, dry, chance(seed, 8)), 1.15);
                for j in 0..4 {
                    let o = v(chance(seed, 10 + j) - 0.5, 0.0, chance(seed, 20 + j) - 0.5);
                    let tip = o + v(0.18 * (chance(seed, 30 + j) - 0.5), 0.2 + 0.22 * chance(seed, 40 + j), 0.1);
                    let base = v(mid.x + o.x, ground(mid.x + o.x, mid.z + o.z) - 0.03, mid.z + o.z);
                    p.solid.taper(base, base + (tip - o), 0.035, 0.0, 3, c);
                }
            }
        }
    }
    porch(&mut p);
    sign(&mut p, lang);
    // Stones along the path, trees that have given up, and a fence nobody mends.
    for i in 0..22u32 {
        let z = 1.5 + i as f32 * 1.1;
        let x = path(z) + if i % 2 == 0 { 1.35 } else { -1.35 } + 0.4 * (chance(4, i) - 0.5);
        let r = 0.13 + 0.12 * chance(5, i);
        p.solid.ball(v(x, ground(x, z), z), v(r * 1.3, r, r), 7, shade(ink(0x8E8A98), 0.7 + 0.4 * chance(6, i)));
    }
    for (nr, x, z, high) in [(1u32, 6.6, 2.4, 4.6f32), (2, -7.6, 5.5, 5.4), (3, 9.5, 12.5, 5.0), (4, -10.5, 14.0, 4.4), (5, -4.6, -5.6, 3.2)] {
        tree(&mut p, v(x, ground(x, z) - 0.1, z), high, nr);
    }
    for i in 0..7u32 {
        let z = 5.0 + 1.6 * i as f32;
        let x = path(z) + 2.7;
        let y = ground(x, z);
        let lean = Quat::from_rotation_z(0.3 * (chance(9, i) - 0.5));
        p.solid.block(v(x, y + 0.35, z), v(0.06, 0.45, 0.06), 0.02, lean, ink(0x6E5138));
        if i % 3 != 2 {
            let next = v(path(z + 1.6) + 2.7, 0.0, z + 1.6);
            let to = v(next.x, ground(next.x, next.z) + 0.55 - 0.25 * chance(10, i), next.z);
            p.solid.taper(v(x, y + 0.6, z), to, 0.045, 0.04, 4, ink(0x7C5C40));
        }
    }
    // Trunks and stones round off; the ground keeps its faces.
    p.solid.soft(38.0);
    sky(&mut p, dawn);
    p
}

fn porch(p: &mut Parts) {
    let stone = ink(0x8B8698);
    for x in [-1.3f32, 1.3] {
        for i in 0..5u32 {
            let y = 0.25 + 0.5 * i as f32;
            let wide = 0.34 + 0.05 * chance(20 + i, x.to_bits());
            p.solid.block(v(x, y, -0.1), v(wide, 0.24, 0.42), 0.05, ry(4.0 * (chance(i, 3) - 0.5)), shade(stone, 0.8 + 0.3 * chance(i, x.to_bits())));
        }
        p.solid.block(v(x * 1.08, 1.2, -2.4), v(0.35, 1.4, 2.2), 0.05, Quat::IDENTITY, shade(stone, 0.6));
        // A pot with a dead plant: somebody once tried to make it look nice.
        p.solid.lathe(v(x * 1.42, 0.0, 0.75), &[(0.16, 0.0), (0.24, 0.34), (0.27, 0.36), (0.22, 0.38), (0.0, 0.3)], 9, &[ink(0xB4603A)]);
        for i in 0..4u32 {
            let a = i as f32 * 1.7 + x;
            let tip = v(x * 1.42 + 0.3 * a.sin(), 0.62 + 0.1 * (i % 2) as f32, 0.75 + 0.25 * a.cos());
            p.solid.taper(v(x * 1.42, 0.3, 0.75), tip, 0.02, 0.008, 4, ink(0x8A7A4C));
        }
    }
    p.solid.block(v(0.0, 2.72, -0.05), v(1.85, 0.27, 0.52), 0.07, Quat::from_rotation_z(0.015), shade(stone, 1.05));
    p.solid.block(v(0.0, 2.8, -2.4), v(1.9, 0.25, 2.2), 0.05, Quat::IDENTITY, shade(stone, 0.6));
    p.solid.block(v(0.0, -0.06, 0.55), v(1.15, 0.12, 0.5), 0.04, Quat::IDENTITY, shade(stone, 0.95));
    p.solid.block(v(0.0, -0.1, -2.3), v(1.2, 0.1, 2.4), 0.01, Quat::IDENTITY, shade(stone, 0.7));
    p.solid.cuboid(v(0.0, 1.3, -4.5), v(1.4, 1.5, 0.1), Quat::IDENTITY, ink(0x1A1420));
    // Moss on the lintel.
    for i in 0..11u32 {
        let x = -1.6 + 0.32 * i as f32;
        p.solid.ball(v(x, 2.98, -0.05 + 0.3 * chance(i, 5)), v(0.26, 0.08 + 0.08 * chance(i, 6), 0.3), 7, shade(ink(0x5C8446), 0.8 + 0.4 * chance(i, 7)));
    }
    let mut frame = Model::DoorFrame(DoorKind::Wood).build();
    frame.solid.tint([1.1, 1.05, 1.0, 1.0]);
    join(p, &frame, v(0.0, 0.05, -0.15), Quat::IDENTITY, v(1.02, 1.1, 1.0));
    let mut skull = Parts::default();
    put(&mut skull, Model::Skulls(0), Vec3::ZERO, 0.0, 1.0);
    p.glow.ball(v(1.02, 1.9, 0.42), Vec3::splat(0.07), 7, shade(ink(0xFFB040), 0.7));
    p.metal.block(v(1.02, 2.03, 0.42), v(0.1, 0.02, 0.1), 0.01, Quat::IDENTITY, ink(0x3A3440));
    p.metal.block(v(1.02, 1.79, 0.42), v(0.09, 0.02, 0.09), 0.01, Quat::IDENTITY, ink(0x3A3440));
    p.metal.tube(&[v(1.02, 2.05, 0.42), v(1.02, 2.3, 0.4), v(1.1, 2.36, 0.2)], 0.015, 0.015, 4, ink(0x3A3440));
}

/// Two boards on a crooked post. The letters are those of the game, sawn out and nailed on.
fn sign(p: &mut Parts, lang: Lang) {
    let mut s = Parts::default();
    s.solid.block(v(0.0, 0.8, -0.06), v(0.07, 0.95, 0.06), 0.02, Quat::IDENTITY, ink(0x6B4A30));
    for (nr, y, tilt, c) in [(0, 1.5, 0.05f32, 0xC08A54), (1, 1.06, -0.07, 0xA8744A)] {
        let turn = Quat::from_rotation_z(tilt);
        s.solid.block(v(0.0, y, 0.02), v(0.82, 0.2, 0.035), 0.02, turn, ink(c));
        for x in [-0.72, 0.72] {
            s.metal.ball(v(0.0, y, 0.06) + turn * v(x, 0.12, 0.0), Vec3::splat(0.018), 6, ink(0x55506A));
        }
        let line = text(lang, if nr == 0 { "film.sign.1" } else { "film.sign.2" });
        let dot = (1.36 / width(&line).max(1) as f32).min(0.034);
        let mut pen = -(width(&line) as f32) / 2.0;
        for ch in line.chars() {
            // As ug-canvas sets them: without the empty columns.
            let rows: Vec<u32> = letter(ch).chars().map(|d| d.to_digit(32).unwrap_or(0)).collect();
            let all = rows.iter().fold(0, |a, b| a | b);
            if all == 0 {
                pen += 4.0;
                continue;
            }
            let first = (0..5).find(|c| all >> (4 - c) & 1 == 1).unwrap_or(0);
            for (row, bits) in rows.iter().enumerate() {
                for c in first..5 {
                    if bits >> (4 - c) & 1 == 1 {
                        let o = v((pen + (c - first) as f32 + 0.5) * dot, (3.0 - row as f32) * dot, 0.04);
                        s.solid.block(v(0.0, y, 0.02) + turn * o, v(dot * 0.52, dot * 0.52, 0.012), 0.003, turn, ink(0xFFF0C8));
                    }
                }
            }
            pen += width(&ch.to_string()) as f32 + 1.0;
        }
    }
    let (x, z) = (-1.85, 1.3);
    join(p, &s, v(x, ground(x, z), z), ry(20.0) * Quat::from_rotation_z(-0.07), Vec3::splat(1.0));
}

fn tree(p: &mut Parts, at: Vec3, high: f32, nr: u32) {
    let bark = ink(0x4A3C40);
    let lean = v(chance(nr, 1) - 0.5, 0.0, chance(nr, 2) - 0.5) * high * 0.4;
    let trunk: Vec<Vec3> = (0..5)
        .map(|i| {
            let t = i as f32 / 4.0;
            at + v(0.0, high * t, 0.0) + lean * t * t + v(0.2 * (t * 7.0 + nr as f32).sin(), 0.0, 0.15 * (t * 6.0).cos())
        })
        .collect();
    p.solid.tube(&trunk, high * 0.055, high * 0.014, 7, bark);
    for i in 0..9u32 {
        let t = 0.4 + 0.6 * chance(nr, 10 + i);
        let from = at + v(0.0, high * t, 0.0) + lean * t * t;
        let a = TAU * chance(nr, 30 + i);
        let long = high * (0.18 + 0.2 * chance(nr, 50 + i)) * (1.3 - t);
        let mid = from + v(a.sin() * long * 0.6, long * 0.35, a.cos() * long * 0.6);
        let tip = from + v(a.sin() * long * 1.2, long * (0.5 + 0.6 * chance(nr, 60 + i)), a.cos() * long * 1.2);
        p.solid.tube(&[from, mid, tip], high * 0.018, 0.012, 5, bark);
        let twig = mid + v((a + 1.0).sin() * long * 0.5, long * 0.5, (a + 1.0).cos() * long * 0.5);
        p.solid.taper(mid, twig, 0.03, 0.008, 4, bark);
    }
}

/// Painted all round; the colours shine by themselves, so they are dark.
fn sky(p: &mut Parts, dawn: bool) {
    // Height in degrees and colour; the glow paint makes everything three times as bright.
    let night: [(f32, u32, f32); 6] =
        [(-12.0, 0x1B2440, 0.10), (0.0, 0x34406C, 0.14), (8.0, 0x2C3A74, 0.13), (24.0, 0x1C2A62, 0.11), (50.0, 0x101A48, 0.1), (90.0, 0x0A1034, 0.1)];
    let warm: [(f32, u32, f32); 6] =
        [(-12.0, 0x8A5A6A, 0.2), (0.0, 0xFFC27A, 0.34), (7.0, 0xFF9E78, 0.3), (20.0, 0xB87AA0, 0.24), (45.0, 0x5C6CB4, 0.2), (90.0, 0x3C54A0, 0.18)];
    let cold: [(f32, u32, f32); 6] =
        [(-12.0, 0x4A4664, 0.16), (0.0, 0x8A7AA0, 0.2), (7.0, 0x7C78B0, 0.2), (20.0, 0x5A66AC, 0.18), (45.0, 0x46589E, 0.17), (90.0, 0x3C54A0, 0.18)];
    let far = 150.0;
    let sides = 40;
    let at = |i: u32, up: f32| {
        let (a, u) = (i as f32 / sides as f32 * TAU, up.to_radians());
        v(a.sin() * u.cos(), u.sin(), a.cos() * u.cos()) * far
    };
    let c = |i: u32, row: usize| -> Ink {
        let (_, rgb, by) = night[row];
        if !dawn {
            return shade(ink(rgb), by);
        }
        // The sun comes up on the side of +z.
        let near = smooth((i as f32 / sides as f32 * TAU).cos() * 0.6 + 0.4);
        mix(shade(ink(cold[row].1), cold[row].2), shade(ink(warm[row].1), warm[row].2), near)
    };
    for i in 0..sides {
        for r in 0..5 {
            let (a, b) = (night[r].0, night[r + 1].0);
            p.glow.quad_of([at(i + 1, a), at(i, a), at(i, b), at(i + 1, b)], [c(i + 1, r), c(i, r), c(i, r + 1), c(i + 1, r + 1)]);
        }
    }
    let spot = |a: f32, up: f32, d: f32| {
        let (a, u) = (a.to_radians(), up.to_radians());
        v(a.sin() * u.cos(), u.sin(), a.cos() * u.cos()) * d
    };
    if dawn {
        p.glow.ball(spot(3.0, 1.5, 140.0), Vec3::splat(7.5), 24, shade(ink(0xFFE0A0), 1.3));
    } else {
        p.glow.ball(spot(161.0, 14.0, 140.0), Vec3::splat(6.2), 24, shade(ink(0xE8ECFF), 0.55));
        for i in 0..5u32 {
            let o = v(chance(70, i) - 0.5, chance(71, i) - 0.5, 0.0) * 6.4;
            p.glow.ball(spot(161.0, 14.0, 134.5) + o, Vec3::splat(0.5 + 0.8 * chance(72, i)), 12, shade(ink(0xC0C8EC), 0.5));
        }
        for i in 0..230u32 {
            let up = 4.0 + 70.0 * chance(80, i).powf(1.4);
            let r = 0.12 + 0.22 * chance(82, i).powi(3);
            p.glow.block(spot(360.0 * chance(81, i), up, 146.0), Vec3::splat(r), r * 0.6, ry(45.0), shade(ink(0xDCE6FF), 0.25 + 0.6 * chance(83, i)));
        }
    }
    // Hills behind hills.
    for (ring, d, high, c) in [(0u32, 118.0f32, 17.0f32, if dawn { 0x9A7A98 } else { 0x222C50 }), (1, 92.0, 10.0, if dawn { 0x746490 } else { 0x182040 })] {
        let c = shade(ink(c), if dawn { 0.16 } else { 0.08 });
        for i in 0..48u32 {
            let y = |i: u32| -14.0 + high * (0.6 + 0.4 * (i as f32 * 0.9 + ring as f32).sin() * (i as f32 * 0.37).cos()) + if (20..28).contains(&(i % 48)) { 6.0 } else { 0.0 };
            let q = |i: u32, y: f32| {
                let a = i as f32 / 48.0 * TAU;
                v(a.sin() * d, y, a.cos() * d)
            };
            p.glow.quad([q(i + 1, -30.0), q(i, -30.0), q(i, y(i)), q(i + 1, y((i + 1) % 48))], c);
        }
    }
    if dawn {
        town(p);
    }
}

/// Down in the valley: roofs, a church and windows where the lamps are lit.
fn town(p: &mut Parts) {
    let (wall, roof, lamp) = (shade(ink(0x5A4668), 0.17), shade(ink(0x7C4A5C), 0.17), shade(ink(0xFFD27A), 0.8));
    for i in 0..15u32 {
        let x = -20.0 + 1.9 * i as f32 + chance(90, i);
        let z = 56.0 + 7.0 * chance(91, i);
        let (w, h) = (0.9 + 0.5 * chance(92, i), 1.3 + 1.2 * chance(93, i));
        let base = -7.4;
        p.glow.cuboid(v(x, base + h / 2.0, z), v(w, h / 2.0, w), Quat::IDENTITY, wall);
        p.glow.taper(v(x, base + h, z), v(x, base + h + w * 1.5, z), w * 1.5, 0.0, 4, roof);
        for k in 0..2 {
            if chance(94, i * 2 + k) < 0.7 {
                p.glow.cuboid(v(x - 0.4 + 0.8 * k as f32, base + h * 0.6, z - w - 0.02), v(0.15, 0.2, 0.03), Quat::IDENTITY, lamp);
            }
        }
    }
    p.glow.cuboid(v(-7.0, -4.6, 60.0), v(0.9, 2.8, 0.9), Quat::IDENTITY, wall);
    p.glow.taper(v(-7.0, -1.8, 60.0), v(-7.0, 2.6, 60.0), 1.4, 0.0, 4, roof);
    p.glow.cuboid(v(-7.0, -2.8, 59.08), v(0.25, 0.4, 0.03), Quat::IDENTITY, lamp);
}

/// A wall of rough blocks along x, `long` metres to both sides of the middle, that looks to +z.
fn wall(long: f32, high: f32, seed: u32, c: Ink) -> Parts {
    let mut p = Parts::default();
    p.solid.cuboid(v(0.0, high / 2.0, -0.3), v(long, high / 2.0, 0.1), Quat::IDENTITY, shade(c, 0.35));
    let rows = (high / 0.5).round() as u32;
    let up = high / rows as f32;
    for r in 0..rows {
        let (mut x, mut i) = (-long, 0);
        while x < long - 0.05 {
            let n = seed * 1000 + r * 60 + i;
            let wide = (0.6 + 0.7 * chance(n, 1)).min(long - x);
            let out = 0.07 * chance(n, 2);
            let tone = mix(c, ink(0x7A6A80), 0.5 * chance(n, 3));
            p.solid.block(v(x + wide / 2.0, up * (r as f32 + 0.5), -0.12 + out), v(wide / 2.0 - 0.015, up / 2.0 - 0.015, 0.13), 0.045, Quat::IDENTITY, shade(tone, 0.72 + 0.4 * chance(n, 4)));
            x += wide;
            i += 1;
        }
    }
    p
}
fn slabs(p: &mut Parts, x: (f32, f32), z: (f32, f32), size: f32, seed: u32, c: Ink) {
    let (nx, nz) = (((x.1 - x.0) / size).round() as u32, ((z.1 - z.0) / size).round() as u32);
    for i in 0..nx {
        for k in 0..nz {
            let n = seed + i * 97 + k;
            let at = v(x.0 + size * (i as f32 + 0.5), -0.1 + 0.025 * chance(n, 1), z.0 + size * (k as f32 + 0.5));
            p.solid.block(at, v(size / 2.0 - 0.012, 0.1, size / 2.0 - 0.012), 0.02, Quat::IDENTITY, shade(c, 0.72 + 0.4 * chance(n, 2)));
        }
    }
}

fn corridor() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x8E8798);
    slabs(&mut p, (-1.8, 1.8), (-15.0, 11.0), 0.9, 100, ink(0x847C8C));
    slabs(&mut p, (1.8, 6.3), (1.6, 6.1), 0.9, 500, ink(0x94826A));
    let side = Vec3::ONE;
    join(&mut p, &wall(13.0, 3.0, 1, c), v(-1.8, 0.0, -2.0), ry(90.0), side);
    join(&mut p, &wall(8.4, 3.0, 2, c), v(1.8, 0.0, -6.6), ry(-90.0), side);
    join(&mut p, &wall(2.6, 3.0, 3, c), v(1.8, 0.0, 8.2), ry(-90.0), side);
    // The treasure room to the right.
    join(&mut p, &wall(2.4, 3.0, 4, c), v(4.1, 0.0, 1.6), ry(0.0), side);
    join(&mut p, &wall(2.4, 3.0, 5, c), v(4.1, 0.0, 6.1), ry(180.0), side);
    join(&mut p, &wall(2.4, 3.0, 6, c), v(6.3, 0.0, 3.85), ry(-90.0), side);
    for x in [0.0, 4.4] {
        p.solid.cuboid(v(x, 3.1, -2.0 + x), v(if x > 0.0 { 2.6 } else { 2.0 }, 0.1, if x > 0.0 { 5.0 } else { 13.0 }), Quat::IDENTITY, shade(c, 0.4));
    }
    // Ribs of the vault, every few steps.
    for i in 0..7u32 {
        let z = -13.0 + 3.6 * i as f32;
        for x in [-1.62f32, 1.62] {
            if (1.6..6.0).contains(&z) && x > 0.0 {
                continue;
            }
            p.solid.block(v(x, 1.1, z), v(0.2, 1.1, 0.24), 0.05, Quat::IDENTITY, shade(c, 1.05));
            p.solid.block(v(x, 0.12, z), v(0.27, 0.13, 0.31), 0.04, Quat::IDENTITY, shade(c, 0.9));
            p.solid.block(v(x, 2.24, z), v(0.27, 0.1, 0.31), 0.04, Quat::IDENTITY, shade(c, 1.15));
        }
        let arch: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| v(-1.66 * a.cos(), 2.3 + 0.66 * a.sin(), z)).collect();
        p.solid.tube(&arch, 0.17, 0.17, 6, shade(c, 0.95));
    }
    for z in [3.1f32, 5.0] {
        p.solid.block(v(1.85, 1.3, z - 0.6 + 0.6 * (z - 3.1)), v(0.26, 1.3, 0.2), 0.05, Quat::IDENTITY, shade(c, 1.05));
    }
    p.solid.block(v(1.85, 2.75, 4.0), v(0.27, 0.25, 1.9), 0.05, Quat::IDENTITY, shade(c, 1.1));
    put(&mut p, Model::Heap(5, 0), v(5.0, 0.0, 2.8), 20.0, 1.15);
    put(&mut p, Model::Heap(4, 1), v(4.9, 0.0, 5.0), 80.0, 1.1);
    put(&mut p, Model::Heap(3, 2), v(3.5, 0.0, 2.4), 10.0, 0.9);
    put(&mut p, Model::Heap(2, 0), v(3.4, 0.0, 5.5), 140.0, 0.9);
    put(&mut p, Model::Chest(true), v(5.75, 0.0, 3.95), -90.0, 1.1);
    put(&mut p, Model::Loose(2), v(3.9, 0.0, 4.4), 0.0, 1.0);
    put(&mut p, Model::Loose(1), v(2.6, 0.0, 3.5), 60.0, 1.0);
    // What stands about in a dungeon that has many visitors.
    put(&mut p, Model::Crates(0), v(-1.25, 0.0, -3.9), 90.0, 0.8);
    put(&mut p, Model::Sacks(0), v(-1.3, 0.0, 1.0), 90.0, 0.8);
    put(&mut p, Model::Bones(1), v(1.2, 0.0, -9.6), 30.0, 0.7);
    put(&mut p, Model::Skulls(0), v(-1.3, 0.0, 6.6), 90.0, 0.8);
    p
}

pub const FIRES: [(f32, f32); 4] = [(-4.3, 3.2), (4.3, 3.2), (-4.3, -3.4), (4.3, -3.4)];

fn hall() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x857E98);
    slabs(&mut p, (-10.0, 10.0), (-10.0, 13.0), 1.0, 700, ink(0x7E7690));
    p.solid.ring(v(0.0, 0.02, 0.6), 2.9, 3.2, 40, ink(0x9A6A4A), ink(0x9A6A4A));
    p.solid.ring(v(0.0, 0.02, 0.6), 3.4, 3.5, 40, ink(0x9A6A4A), ink(0x9A6A4A));
    join(&mut p, &wall(10.0, 6.0, 7, c), v(0.0, 0.0, -10.0), ry(0.0), Vec3::ONE);
    join(&mut p, &wall(9.5, 6.0, 8, c), v(-10.0, 0.0, 0.0), ry(90.0), Vec3::ONE);
    join(&mut p, &wall(9.5, 6.0, 9, c), v(10.0, 0.0, 0.0), ry(-90.0), Vec3::ONE);
    // The gate is in the wall of +z.
    for x in [-1.0f32, 1.0] {
        join(&mut p, &wall(4.2, 6.0, 10, c), v(x * 5.6, 0.0, 9.0), ry(180.0), Vec3::ONE);
        p.solid.block(v(x * 1.55, 1.4, 8.9), v(0.32, 1.4, 0.45), 0.06, Quat::IDENTITY, shade(c, 1.15));
        join(&mut p, &wall(2.0, 3.2, 11, c), v(x * 1.5, 0.0, 11.0), ry(-90.0 * x), Vec3::ONE);
    }
    p.solid.block(v(0.0, 3.2, 8.9), v(1.95, 0.45, 0.5), 0.08, Quat::IDENTITY, shade(c, 1.2));
    p.solid.block(v(0.0, 4.9, 9.2), v(2.0, 1.4, 0.3), 0.05, Quat::IDENTITY, shade(c, 0.7));
    put(&mut p, Model::Skulls(1), v(0.0, 3.62, 8.75), 180.0, 0.9);
    p.solid.cuboid(v(0.0, 6.1, 0.0), v(10.0, 0.1, 12.0), Quat::IDENTITY, shade(c, 0.3));
    for (nr, x, z) in [(0, -5.6, 5.4), (1, 5.6, 5.4), (2, -5.6, 0.0), (0, 5.6, 0.0), (1, -5.6, -5.6), (2, 5.6, -5.6)] {
        let base = v(x, 0.0, z);
        p.solid.lathe(base, &[(0.8, 0.0), (0.8, 0.3), (0.58, 0.42), (0.5, 0.6), (0.47, 4.7), (0.6, 4.9), (0.85, 5.2), (0.85, 6.0)], 10, &[shade(c, 0.9), shade(c, 1.0), shade(c, 1.1), c, shade(c, 1.1), shade(c, 1.0)]);
        put(&mut p, Model::Bones(nr), base + v(0.0, 0.0, if z > 1.0 { -1.1 } else { 1.1 }), 40.0 * f32::from(nr), 0.7);
    }
    for (x, z) in FIRES {
        put(&mut p, Model::Brazier, v(x, 0.0, z), 0.0, 1.25);
    }
    // Banners at the far end, with the ring of the house.
    for x in [-3.4f32, 0.0, 3.4] {
        let red = ink(0x8E2C3C);
        for i in 0..6u32 {
            let y = 5.1 - 0.5 * i as f32;
            let sway = 0.05 * (i as f32 * 1.3 + x).sin();
            p.solid.cuboid(v(x, y, -9.72 + sway), v(0.72, 0.26, 0.02), Quat::from_rotation_x(0.12 * (i as f32 + x).cos()), shade(red, 0.8 + 0.07 * i as f32));
        }
        p.solid.block(v(x, 5.4, -9.66), v(0.85, 0.05, 0.05), 0.02, Quat::IDENTITY, ink(0xC89A4A));
        let mut mark = ug_shape::Shape::default();
        mark.ring(Vec3::ZERO, 0.24, 0.36, 20, ink(0xF0B858), ink(0xF0B858));
        p.solid.put(&mark, v(x, 3.9, -9.6), Quat::from_rotation_x(FRAC_PI_2), Vec3::ONE);
    }
    p
}

fn cells() -> Parts {
    let mut p = Parts::default();
    let c = ink(0x7F8598);
    slabs(&mut p, (-5.0, 5.0), (-3.0, 6.0), 1.0, 900, ink(0x767C8E));
    join(&mut p, &wall(5.0, 3.4, 12, c), v(0.0, 0.0, -2.6), ry(0.0), Vec3::ONE);
    join(&mut p, &wall(4.5, 3.4, 13, c), v(-3.6, 0.0, 1.0), ry(90.0), Vec3::ONE);
    join(&mut p, &wall(4.5, 3.4, 14, c), v(3.8, 0.0, 1.0), ry(-90.0), Vec3::ONE);
    p.solid.cuboid(v(0.0, 3.5, 1.0), v(5.0, 0.1, 5.0), Quat::IDENTITY, shade(c, 0.3));
    put(&mut p, Model::Window, v(-0.9, 0.35, -2.35), 0.0, 1.1);
    put(&mut p, Model::Shackles, v(1.5, 0.2, -2.35), 0.0, 1.0);
    put(&mut p, Model::Pallet(0, true), v(0.0, 0.0, -0.4), 25.0, 1.5);
    put(&mut p, Model::StrawPile(0), v(-1.1, 0.0, -1.5), 0.0, 0.9);
    put(&mut p, Model::StrawPile(1), v(0.95, 0.0, -1.5), 70.0, 0.7);
    put(&mut p, Model::Bones(2), v(2.4, 0.0, -1.7), 0.0, 0.8);
    put(&mut p, Model::Bars, v(-2.6, 0.0, 1.9), 0.0, 1.15);
    put(&mut p, Model::CellGate, v(3.1, 0.0, 1.9), 0.0, 1.15);
    put(&mut p, Model::Candles(0), v(-2.5, 0.0, -1.7), 0.0, 1.0);
    // Somebody has counted days on the wall and given up at eleven.
    for i in 0..11u32 {
        let group = (i / 5) as f32;
        let x = 0.35 + 0.09 * (i % 5) as f32 + 0.62 * group;
        let (turn, x) = if i % 5 == 4 { (Quat::from_rotation_z(1.15), 0.5 + 0.62 * group) } else { (Quat::from_rotation_z(0.05 * (chance(8, i) - 0.5)), x) };
        p.solid.cuboid(v(x, 2.35, -2.55), v(0.013, if i % 5 == 4 { 0.26 } else { 0.16 }, 0.06), turn, ink(0xD8D8E0));
    }
    p
}
