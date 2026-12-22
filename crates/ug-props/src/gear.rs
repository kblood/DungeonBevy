//! Doors, traps and their blueprints.

use crate::kit::*;
use ug_contract::{Device, DoorKind, TrapKind};

/// Doors stand across x: posts at both sides, one leaf hinged at each.
pub const HINGE: f32 = 0.8;

pub fn door_frame(kind: DoorKind) -> Parts {
    let mut p = Parts::default();
    let (post, beam) = match kind {
        DoorKind::Wood => (dark_wood(), wood()),
        DoorKind::Iron => (dark_stone(), stone()),
        DoorKind::Rune => (ink(0x4A3E78), ink(0x6E5CB0)),
    };
    let s = &mut p.solid;
    for x in [-0.91, 0.91] {
        s.block(v(x, 1.02, 0.0), v(0.1, 1.02, 0.2), 0.04, I, post);
        s.block(v(x, 0.12, 0.0), v(0.13, 0.12, 0.25), 0.04, I, shade(post, 0.85));
    }
    s.block(v(0.0, 2.1, 0.0), v(1.02, 0.14, 0.22), 0.05, I, beam);
    match kind {
        DoorKind::Wood => {
            lantern(&mut p, ink(0xFFB850));
            for x in [-0.6, 0.0, 0.6] {
                p.metal.ball(v(x, 2.1, 0.22), v(0.05, 0.05, 0.03), 7, dark_iron());
                p.metal.ball(v(x, 2.1, -0.22), v(0.05, 0.05, 0.03), 7, dark_iron());
            }
        }
        DoorKind::Iron => {
            s.block(v(0.0, 2.18, 0.0), v(0.2, 0.2, 0.26), 0.05, I, shade(beam, 1.1));
            lantern(&mut p, ink(0xFF7038));
            for x in [-0.6, 0.6] {
                for z in [-0.12, 0.12] {
                    p.metal.taper(v(x, 2.2, z), v(x, 2.5, z), 0.06, 0.0, 4, dark_iron());
                }
            }
        }
        DoorKind::Rune => {
            for x in [-0.62, -0.3, 0.3, 0.62] {
                for z in [-0.225, 0.225] {
                    p.glow.cuboid(v(x, 2.1, z), v(0.018, 0.075, 0.01), rz(x), shade(ink(0x9A6CFF), 0.8));
                    p.glow.cuboid(v(x + 0.05, 2.12, z), v(0.05, 0.016, 0.01), rz(x), shade(ink(0x9A6CFF), 0.8));
                }
            }
            p.glow.lathe(
                v(0.0, 2.22, 0.0),
                &[(0.0, 0.0), (0.12, 0.13), (0.0, 0.34)],
                6,
                &[shade(ink(0xC8A0FF), 0.8), shade(ink(0x8C5CFF), 0.7)],
            );
        }
    }
    p.finish(300)
}
/// One on each side of the door, on its right post.
fn lantern(p: &mut Parts, light: Ink) {
    for side in [-1.0f32, 1.0] {
        let at = v(0.9 * side, 1.52, 0.34 * side);
        p.metal.tube(&[v(0.9 * side, 1.86, 0.18 * side), v(0.9 * side, 1.92, 0.3 * side), v(0.9 * side, 1.72, 0.34 * side)], 0.02, 0.02, 4, dark_iron());
        p.metal.taper(at + v(0.0, 0.11, 0.0), at + v(0.0, 0.21, 0.0), 0.12, 0.02, 6, dark_iron());
        p.metal.taper(at - v(0.0, 0.16, 0.0), at - v(0.0, 0.11, 0.0), 0.07, 0.1, 6, dark_iron());
        p.glow.taper(at - v(0.0, 0.11, 0.0), at + v(0.0, 0.11, 0.0), 0.07, 0.09, 6, shade(light, 0.75));
    }
}
/// The left leaf, from its hinge at x 0 to +x. The right one is the same, turned round.
pub fn door_leaf(kind: DoorKind) -> Parts {
    let mut p = Parts::default();
    let half = HINGE / 2.0;
    match kind {
        DoorKind::Wood => {
            for i in 0..3u32 {
                let x = HINGE * (i as f32 + 0.5) / 3.0;
                let c = shade(ink(0xB87840), 0.86 + 0.14 * i as f32);
                p.solid.block(v(x, 0.98, 0.0), v(HINGE / 6.0 - 0.006, 0.94, 0.05), 0.02, I, c);
            }
            for y in [0.42, 1.52] {
                p.metal.block(v(half, y, 0.0), v(half - 0.02, 0.06, 0.07), 0.015, I, dark_iron());
                for x in [0.13, 0.4, 0.67] {
                    p.metal.ball(v(x, y, 0.07), v(0.03, 0.03, 0.02), 6, iron());
                    p.metal.ball(v(x, y, -0.07), v(0.03, 0.03, 0.02), 6, iron());
                }
            }
            p.metal.tube(&[v(0.68, 1.06, 0.07), v(0.62, 0.98, 0.11), v(0.68, 0.9, 0.07)], 0.018, 0.018, 4, brass());
        }
        DoorKind::Iron => {
            let c = ink(0x8790A6);
            p.metal.block(v(half, 0.98, 0.0), v(half - 0.01, 0.94, 0.06), 0.03, I, shade(c, 0.75));
            for y in [0.3, 0.98, 1.66] {
                p.metal.block(v(half, y, 0.0), v(half - 0.02, 0.09, 0.09), 0.025, I, c);
                for x in [0.12, 0.4, 0.68] {
                    for z in [-0.09, 0.09] {
                        p.metal.ball(v(x, y, z), v(0.035, 0.035, 0.025), 6, shade(c, 1.4));
                    }
                }
            }
            p.metal.block(v(half, 1.32, 0.0), v(0.17, 0.09, 0.075), 0.02, I, dark_iron());
            for i in 0..3 {
                p.solid.cuboid(v(half - 0.09 + 0.09 * i as f32, 1.32, 0.0), v(0.022, 0.065, 0.08), I, ink(0x1C1A24));
            }
        }
        DoorKind::Rune => {
            let c = ink(0x54459A);
            p.solid.block(v(half, 0.98, 0.0), v(half - 0.01, 0.94, 0.06), 0.04, I, c);
            p.solid.block(v(half, 0.98, 0.0), v(half - 0.1, 0.8, 0.075), 0.03, I, shade(c, 1.3));
            let lit = shade(ink(0x9A6CFF), 0.75);
            for z in [-0.08, 0.08] {
                for i in 0..4 {
                    let y = 0.42 + 0.36 * i as f32;
                    p.glow.cuboid(v(half, y, z), v(0.016, 0.12, 0.008), I, lit);
                    let a = [0.7, -0.6, 0.9, -0.8][i];
                    p.glow.cuboid(v(half + 0.05, y + 0.04, z), v(0.09, 0.014, 0.008), rz(a), lit);
                    p.glow.cuboid(v(half - 0.06, y - 0.04, z), v(0.07, 0.014, 0.008), rz(-a), lit);
                }
            }
        }
    }
    p.solid.dusk(0.0, 0.8, 0.65);
    p.solid.soft(42.0);
    p.metal.soft(42.0);
    p
}
/// What blows left on a leaf, 1 to 3: gashes with raw edges, on both sides.
pub fn wound(kind: DoorKind, bad: u8) -> Parts {
    let mut p = Parts::default();
    let (z, raw) = match kind {
        DoorKind::Wood => (0.078, ink(0xF2C088)),
        DoorKind::Iron => (0.1, ink(0xE8EEF8)),
        DoorKind::Rune => (0.088, ink(0xD8C4FF)),
    };
    for i in 0..u32::from(bad) * 3 {
        let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let at = v(0.18 + 0.46 * chance(330, i), 0.35 + 1.25 * chance(331, i), 0.0);
        let turn = rz(0.5 + 0.9 * chance(332, i));
        let long = 0.16 + 0.12 * chance(333, i);
        for (wide, out, c) in [(0.05, 0.0, raw), (0.03, 0.004, ink(0x140E12))] {
            let q = [v(-long, 0.0, 0.0), v(-0.1 * long, -wide, 0.0), v(long, 0.01, 0.0), v(0.15 * long, wide, 0.0)];
            let long_ago = if out > 0.0 { 0.86 } else { 1.0 };
            p.solid.quad_out(q.map(|q| at + turn * (q * long_ago) + v(0.0, 0.0, side * (z + out))), v(0.0, 0.0, side), c);
        }
        if kind == DoorKind::Wood {
            // A splinter stands out of it.
            p.solid.taper(at + v(0.0, 0.0, side * 0.06), at + turn * v(0.12, 0.05, 0.0) + v(0.0, 0.0, side * 0.19), 0.02, 0.0, 4, raw);
        }
    }
    p
}
/// Two small stones that shine while the trap is ready. Dark they stay behind in their settings.
pub fn eyes(lit: bool) -> Parts {
    let mut p = Parts::default();
    for i in 0..4 {
        let at = round(i, 4, 1.16) + v(0.0, 0.05, 0.0);
        let at = ry(std::f32::consts::FRAC_PI_4) * at;
        if lit {
            p.glow.ball(at + v(0.0, 0.055, 0.0), v(0.062, 0.05, 0.062), 6, shade(ink(0x4FF0B4), 0.6));
        } else {
            p.solid.block(at, v(0.1, 0.05, 0.1), 0.03, I, stone());
            p.solid.ball(at + v(0.0, 0.05, 0.0), v(0.055, 0.035, 0.055), 6, ink(0x1E2A28));
        }
    }
    p
}
/// A lock that nobody can overlook, on both sides.
pub fn lock() -> Parts {
    let mut p = Parts::default();
    for z in [-0.17, 0.17f32] {
        p.metal.block(v(0.0, 0.92, z), v(0.27, 0.24, 0.07), 0.05, I, gold());
        let hoop: Vec<Vec3> = (0..9).map(|i| (i as f32 / 8.0 - 0.5) * 3.14).map(|a| v(a.sin() * 0.18, 1.2 + a.cos() * 0.2, z)).collect();
        p.metal.tube(&hoop, 0.045, 0.045, 6, iron());
        let out = z.signum() * 0.075;
        p.solid.ball(v(0.0, 0.97, z + out), v(0.055, 0.055, 0.015), 8, ink(0x2A1A10));
        p.solid.cuboid(v(0.0, 0.87, z + out), v(0.022, 0.08, 0.012), I, ink(0x2A1A10));
    }
    for y in [0.7, 1.16] {
        p.metal.block(v(0.0, y, 0.0), v(0.78, 0.035, 0.12), 0.015, rz(if y < 1.0 { 0.32 } else { -0.32 }), dark_iron());
    }
    p.metal.soft(42.0);
    p
}

/// The part of a trap that stays where it is. Its passage runs along z.
pub fn trap_base(kind: TrapKind) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    match kind {
        TrapKind::Gong => {
            for x in [-0.72, 0.72] {
                s.block(v(x, 0.95, 0.0), v(0.07, 0.95, 0.08), 0.03, I, ink(0xB23A30));
                s.block(v(x, 0.06, 0.0), v(0.12, 0.06, 0.34), 0.03, I, dark_wood());
            }
            s.block(v(0.0, 1.88, 0.0), v(0.95, 0.07, 0.1), 0.03, I, ink(0xB23A30));
            for x in [-0.98, 0.98f32] {
                s.block(v(x, 1.94, 0.0), v(0.09, 0.05, 0.08), 0.03, rz(x * 0.5), gold());
            }
            s.block(v(0.0, 0.03, 0.0), v(0.5, 0.03, 0.5), 0.02, I, stone());
        }
        TrapKind::Dart => {
            // Two carved heads that blow from the sides, a plate to step on between them.
            for x in [-0.78, 0.78f32] {
                let turn = ry(if x < 0.0 { 1.571 } else { -1.571 });
                s.block(v(x, 0.5, 0.0), v(0.18, 0.5, 0.26), 0.06, I, stone());
                s.block(v(x, 1.08, 0.0), v(0.21, 0.12, 0.3), 0.05, I, ink(0x5C8A5A));
                for z in [-0.12, 0.12] {
                    s.ball(v(x, 0.82, 0.0) + turn * v(z, 0.0, 0.18), Vec3::splat(0.055), 6, ink(0xFFD84A));
                    s.ball(v(x, 0.82, 0.0) + turn * v(z, 0.0, 0.215), Vec3::splat(0.03), 5, ink(0x201018));
                }
                p.metal.taper(
                    v(x, 0.55, 0.0) + turn * v(0.0, 0.0, 0.14),
                    v(x, 0.55, 0.0) + turn * v(0.0, 0.0, 0.25),
                    0.11,
                    0.13,
                    9,
                    brass(),
                );
                s.taper(
                    v(x, 0.55, 0.0) + turn * v(0.0, 0.0, 0.2),
                    v(x, 0.55, 0.0) + turn * v(0.0, 0.0, 0.256),
                    0.09,
                    0.09,
                    9,
                    ink(0x201018),
                );
            }
            s.block(v(0.0, 0.03, 0.0), v(0.44, 0.035, 0.6), 0.02, I, ink(0x9A8F6E));
            for z in [-0.35, 0.0, 0.35] {
                p.metal.ball(v(0.0, 0.065, z), v(0.05, 0.02, 0.05), 6, brass());
            }
        }
        TrapKind::Gas => {
            s.lathe(
                Vec3::ZERO,
                &[(0.78, 0.0), (0.74, 0.08), (0.56, 0.1), (0.52, 0.04), (0.0, 0.04)],
                12,
                &[dark_stone(), stone(), dark_stone(), ink(0x24301E)],
            );
            for i in 0..4 {
                let at = round(i, 4, 0.66);
                p.metal.tube(
                    &[at + v(0.0, 0.04, 0.0), at + v(0.0, 0.34, 0.0), at * 0.82 + v(0.0, 0.42, 0.0)],
                    0.07,
                    0.07,
                    7,
                    ink(0x7FA04A),
                );
                p.metal.lathe(at + v(0.0, 0.2, 0.0), &[(0.07, 0.0), (0.1, 0.02), (0.1, 0.06), (0.07, 0.08)], 7, &[brass()]);
            }
        }
        TrapKind::Frost => {
            let ice = ink(0x9ADCF6);
            s.lathe(Vec3::ZERO, &[(0.82, 0.0), (0.76, 0.05), (0.0, 0.055)], 12, &[ink(0x5E86A8), ink(0xB8DDEE)]);
            p.glow.ring(v(0.0, 0.062, 0.0), 0.56, 0.62, 18, shade(ink(0x6CC8FF), 0.5), shade(ink(0x6CC8FF), 0.5));
            for i in 0..6 {
                let (a, b) = (round(i, 6, 0.3), round(i, 6, 0.55));
                p.glow.cuboid(
                    (a + b) / 2.0 + v(0.0, 0.062, 0.0),
                    v(0.015, 0.004, 0.13),
                    ry(i as f32 / 6.0 * 6.283),
                    shade(ink(0x6CC8FF), 0.5),
                );
                s.lathe(
                    round(i, 6, 0.72) + v(0.0, 0.04, 0.0),
                    &[(0.07, 0.0), (0.08, 0.1), (0.0, 0.22 + 0.1 * (i % 2) as f32)],
                    5,
                    &[ice, shade(ice, 1.2)],
                );
            }
        }
        TrapKind::Boulder => {
            for x in [-0.74, 0.74] {
                s.block(v(x, 0.3, 0.0), v(0.14, 0.3, 0.5), 0.05, I, dark_stone());
                s.block(v(x * 0.9, 0.42, 0.55), v(0.07, 0.42, 0.07), 0.03, rx(-0.3), wood());
            }
            for z in [-0.4, 0.4] {
                plank(s, v(-0.8, 0.1, z), v(0.8, 0.1, z), 0.09, 0.05, dark_wood());
            }
            p.metal.tube(&[v(0.74, 0.6, 0.2), v(0.92, 0.75, 0.2), v(0.92, 1.0, 0.2)], 0.035, 0.03, 5, iron());
            s.ball(v(0.92, 1.04, 0.2), Vec3::splat(0.08), 8, red());
        }
        TrapKind::Snap => {
            p.metal.lathe(Vec3::ZERO, &[(0.62, 0.0), (0.62, 0.05), (0.52, 0.06), (0.5, 0.02)], 14, &[dark_iron()]);
            p.metal.plate(v(0.0, 0.05, 0.0), 0.2, 10, shade(red(), 1.2), red());
            for x in [-0.72, 0.72] {
                p.metal.block(v(x, 0.05, 0.0), v(0.16, 0.05, 0.09), 0.02, I, iron());
            }
            // The bait.
            s.lathe(v(0.0, 0.06, 0.0), &[(0.13, 0.0), (0.13, 0.12), (0.0, 0.13)], 3, &[ink(0xFFC93C), ink(0xFFE07A)]);
        }
    }
    p.finish(310 + kind as u32)
}
/// Where the moving part turns or slides from, and the part itself, made round that place.
pub fn trap_move(kind: TrapKind) -> (Vec3, Parts) {
    let mut p = Parts::default();
    let at = match kind {
        TrapKind::Gong => {
            // Hangs from its beam.
            let y = -0.86;
            for x in [-0.32, 0.32] {
                p.solid.taper(v(x, 0.0, 0.0), v(x, y + 0.42, 0.0), 0.014, 0.014, 4, straw());
            }
            let g = ink(0xF0A93A);
            for (r, half, c) in [(0.56, 0.035, shade(g, 0.7)), (0.5, 0.05, g), (0.2, 0.085, shade(g, 1.25))] {
                p.metal.taper(v(0.0, y, -half), v(0.0, y, half), r, r, 18, c);
            }
            v(0.0, 1.84, 0.0)
        }
        TrapKind::Dart => {
            for side in [-1.0f32, 1.0] {
                let tip = v(side * 0.36, 0.0, 0.0);
                p.metal.taper(v(side * 0.52, 0.0, 0.0), tip, 0.05, 0.0, 5, iron());
                p.solid.taper(v(side * 0.8, 0.0, 0.0), v(side * 0.52, 0.0, 0.0), 0.02, 0.02, 5, pale_wood());
            }
            v(0.0, 0.55, 0.0)
        }
        TrapKind::Gas => {
            let c = ink(0xA6C93E);
            p.solid.lathe(
                Vec3::ZERO,
                &[(0.2, 0.0), (0.42, 0.14), (0.47, 0.34), (0.36, 0.58), (0.14, 0.7), (0.1, 0.8), (0.16, 0.84), (0.0, 0.78)],
                13,
                &[shade(c, 0.7), c, c, shade(c, 1.15), shade(c, 1.2), ink(0xE26A9A), ink(0x4A2A3A)],
            );
            for i in 0..9 {
                let h = 0.2 + 0.36 * chance(8, i);
                let r = 0.44 - 0.12 * ((h - 0.3).abs() * 2.6);
                p.solid.ball(round(i, 9, r) + v(0.0, h, 0.0), v(0.08, 0.08, 0.08), 6, shade(ink(0x6E8E2C), 1.0));
            }
            v(0.0, 0.05, 0.0)
        }
        TrapKind::Frost => {
            let ice = ink(0xA8E6FF);
            for i in 0..5 {
                let out = if i == 0 { Vec3::ZERO } else { round(i, 4, 0.2) };
                let h = if i == 0 { 1.15 } else { 0.62 + 0.1 * i as f32 };
                let r = if i == 0 { 0.17 } else { 0.11 };
                let turn = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + out * 1.5).normalize());
                let mut one = Shape::default();
                one.lathe(Vec3::ZERO, &[(r * 0.7, 0.0), (r, h * 0.62), (0.0, h)], 6, &[shade(ice, 0.75), shade(ice, 1.3)]);
                p.metal.add(&one, out, turn, 1.0);
            }
            p.glow.ball(v(0.0, 0.14, 0.0), v(0.24, 0.1, 0.24), 8, shade(ink(0x5CB8FF), 0.5));
            v(0.0, 0.05, 0.0)
        }
        TrapKind::Boulder => {
            let c = ink(0xA39A94);
            p.solid.ball(Vec3::ZERO, Vec3::splat(0.6), 14, c);
            p.solid.bend(|q| q * (1.0 + 0.055 * (q.x * 9.0).sin() * (q.y * 8.0).cos() + 0.04 * (q.z * 11.0).sin()));
            p.solid.grain(77, 0.16);
            // It is quite happy about its work.
            let dark = ink(0x3A3236);
            for x in [-0.2, 0.2] {
                p.solid.ball(v(x, 0.16, 0.55), v(0.075, 0.1, 0.05), 7, dark);
            }
            p.solid.tube(&[v(-0.24, -0.1, 0.55), v(0.0, -0.2, 0.6), v(0.24, -0.1, 0.55)], 0.03, 0.03, 5, dark);
            v(0.0, 0.76, 0.0)
        }
        TrapKind::Snap => {
            // One jaw, open and flat on the +z side; the other is the same turned round. Teeth up.
            let c = iron();
            for i in 0..9 {
                let a = |k: u32| (k as f32 / 9.0 - 0.5) * 2.9;
                let on = |k: u32| v(a(k).sin() * 0.56, 0.0, a(k).cos() * 0.56);
                p.metal.taper(on(i), on(i + 1), 0.04, 0.04, 5, c);
                let m = (on(i) + on(i + 1)) / 2.0;
                p.metal.taper(m, m + v(0.0, 0.2, 0.0) - m * 0.12, 0.05, 0.0, 4, shade(c, 1.3));
            }
            v(0.0, 0.08, 0.0)
        }
    };
    p.solid.soft(42.0);
    p.metal.soft(42.0);
    (at, p)
}

/// The whole device as a drawing in blue light.
pub fn drawing(what: Device) -> Parts {
    let mut all = Shape::default();
    let mut take = |p: Parts, at: Vec3, turn: Quat| {
        for s in [&p.solid, &p.metal, &p.glow] {
            all.add(s, at, turn, 1.0);
        }
    };
    match what {
        Device::Door(kind) => {
            take(door_frame(kind), Vec3::ZERO, I);
            take(door_leaf(kind), v(-HINGE, 0.0, 0.0), I);
            take(door_leaf(kind), v(HINGE, 0.0, 0.0), ry(std::f32::consts::PI));
        }
        Device::Trap(kind) => {
            take(trap_base(kind), Vec3::ZERO, I);
            let (at, p) = trap_move(kind);
            if kind == TrapKind::Snap {
                take(trap_move(kind).1, at, ry(std::f32::consts::PI));
            }
            take(p, at, I);
        }
    }
    // Light on the upper sides, so that the shape stays readable without real light.
    for (c, n) in all.colours.iter_mut().zip(&all.normals) {
        let light = 0.35 + 0.65 * (n[1] * 0.6 + n[2] * 0.25 + 0.4).clamp(0.0, 1.0);
        *c = [0.14 * light, 0.5 * light, 1.0 * light, 0.34];
    }
    Parts { ghost: all, ..Parts::default() }
}
/// Corners of the building place, with the four pegs of its string.
pub fn site() -> Parts {
    let mut p = Parts::default();
    for i in 0..4 {
        let turn = ry(i as f32 * std::f32::consts::FRAC_PI_2);
        p.solid.taper(turn * v(0.9, 0.0, 0.9), turn * v(0.9, 0.3, 0.9), 0.04, 0.05, 5, pale_wood());
        p.solid.taper(turn * v(-0.9, 0.24, 0.9), turn * v(0.9, 0.24, 0.9), 0.01, 0.01, 3, paper());
        p.solid.cuboid(turn * v(0.35, 0.18, 0.9), v(0.05, 0.06, 0.006), turn, red());
    }
    p
}
/// One twelfth of the work: grey, or lit when it is done. Blue is forging, amber is setting up.
pub fn tick(state: u8) -> Parts {
    let mut p = Parts::default();
    let half = v(0.12, 0.035, 0.05);
    match state {
        0 => p.solid.block(v(0.0, 0.04, 0.0), half, 0.02, I, dark_stone()),
        1 => p.glow.block(v(0.0, 0.045, 0.0), half, 0.02, I, shade(ink(0x4FB4FF), 0.6)),
        _ => p.glow.block(v(0.0, 0.05, 0.0), half, 0.02, I, shade(ink(0xFFB43C), 0.75)),
    }
    p
}
