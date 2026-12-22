//! Drill yard: who gets beaten, and what with.

use crate::kit::*;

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
