//! A thin floor for each kind of room, so that one can tell rooms apart from far above. One tile, three variants.

use crate::kit::*;
use ug_contract::RoomKind;

/// Highest point of a floor: under this, feet and marks do not show a gap.
const TOP: f32 = 0.03;
const BED: f32 = 0.012;

fn sheet(s: &mut Shape, c: Ink) {
    let q = 1.0;
    s.quad([v(-q, BED, q), v(q, BED, q), v(q, BED, -q), v(-q, BED, -q)], c);
}
/// A stone with sloping rims.
fn slab(s: &mut Shape, x: f32, z: f32, hx: f32, hz: f32, c: Ink) {
    let rim = 0.03;
    let (lo, hi) = (
        [v(x - hx, BED, z + hz), v(x + hx, BED, z + hz), v(x + hx, BED, z - hz), v(x - hx, BED, z - hz)],
        [
            v(x - hx + rim, TOP, z + hz - rim),
            v(x + hx - rim, TOP, z + hz - rim),
            v(x + hx - rim, TOP, z - hz + rim),
            v(x - hx + rim, TOP, z - hz + rim),
        ],
    );
    s.quad(hi, c);
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.quad([lo[i], lo[j], hi[j], hi[i]], shade(c, 1.15));
    }
}
/// `n` by `n` stones; `pick` gives the colour.
fn stones(s: &mut Shape, n: u32, grout: Ink, pick: impl Fn(u32, u32) -> Ink) {
    sheet(s, grout);
    let half = 1.0 / n as f32;
    for a in 0..n {
        for b in 0..n {
            let at = |i: u32| -1.0 + half + 2.0 * half * i as f32;
            slab(s, at(a), at(b), half - 0.014, half - 0.014, pick(a, b));
        }
    }
}
fn diamond(s: &mut Shape, x: f32, z: f32, r: f32, y: f32, c: Ink) {
    s.quad([v(x, y, z + r), v(x + r, y, z), v(x, y, z - r), v(x - r, y, z)], c);
}

pub fn floor(kind: RoomKind, nr: u8) -> Parts {
    let mut p = Parts::default();
    let s = &mut p.solid;
    let seed = kind as u32 * 97 + u32::from(nr);
    let vary = |i: u32, by: f32| 1.0 - by + 2.0 * by * chance(seed, i);
    match kind {
        RoomKind::Vault => {
            let blue = ink(0x465288);
            stones(s, 2, ink(0x8A6528), |a, b| shade(blue, vary(a * 2 + b, 0.1)));
            diamond(&mut p.metal, 0.0, 0.0, 0.2, TOP + 0.002, gold());
            for i in 0..4 {
                let c = round(i, 4, 0.5) + round(i + 1, 4, 0.5);
                diamond(&mut p.metal, c.x, c.z, 0.06, TOP + 0.002, brass());
            }
        }
        RoomKind::Den => {
            // Woven mats over trodden earth, with a stripe.
            sheet(s, ink(0x6A4B34));
            let warm = [ink(0xB98452), ink(0xA66F43), ink(0xC29562)];
            for i in 0..8u32 {
                let x = -0.875 + 0.25 * i as f32;
                let c = if i == 1 || i == 6 { cloth(u32::from(nr)) } else { warm[(i as usize + usize::from(nr)) % 3] };
                for j in 0..4u32 {
                    let z = -0.75 + 0.5 * j as f32;
                    slab(s, x, z, 0.12, 0.245, shade(c, if (i + j) % 2 == 0 { 1.0 } else { 0.84 }));
                }
            }
        }
        RoomKind::Larder => {
            stones(s, 3, ink(0x57793A), |a, b| shade(ink(0x9C8A5E), vary(a * 3 + b, 0.12)));
            for i in 0..5 + u32::from(nr) * 2 {
                let at = v(chance(seed, i + 50) * 1.8 - 0.9, 0.0, chance(seed, i + 70) * 1.8 - 0.9);
                for b in 0..3 {
                    let lean = round(b, 3, 0.05);
                    s.taper(at + lean * 0.3, at + lean + v(0.0, 0.11, 0.0), 0.018, 0.0, 3, ink(0x8CC152));
                }
            }
        }
        RoomKind::DrillYard => {
            let sand = ink(0xD9B36C);
            sheet(s, sand);
            // Raked rings round a different middle on each variant.
            let m = [v(0.0, 0.0, 0.0), v(-1.0, 0.0, -1.0), v(1.0, 0.0, 0.0)][usize::from(nr) % 3];
            for i in 0..7 {
                let r = 0.18 + i as f32 * 0.26;
                for k in 0..24 {
                    let (a, b) = (round(k, 24, 1.0), round(k + 1, 24, 1.0));
                    let q = [a * r, a * (r + 0.09), b * (r + 0.09), b * r].map(|c| c + m + v(0.0, TOP - 0.008, 0.0));
                    if q.iter().all(|c| c.x.abs() <= 1.001 && c.z.abs() <= 1.001) {
                        s.quad(q, shade(sand, if i % 2 == 0 { 0.8 } else { 1.13 }));
                    }
                }
            }
        }
        RoomKind::Study => {
            let (a_, b_) = (ink(0x5B4F9A), ink(0x3F8F95));
            stones(s, 4, ink(0x2E2A4C), |a, b| shade(if (a + b) % 2 == 0 { a_ } else { b_ }, vary(a * 4 + b, 0.07)));
            if nr == 0 {
                diamond(s, 0.0, 0.0, 0.3, TOP + 0.002, ink(0xF1D77A));
                diamond(s, 0.0, 0.0, 0.17, TOP + 0.004, a_);
            }
        }
        RoomKind::Forge => {
            stones(s, 2, ink(0x2A2320), |a, b| shade(ink(0x5D5557), vary(a * 2 + b, 0.1)));
            for x in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    for i in 0..4 {
                        let c = v(x * 0.5, TOP, z * 0.5) + round(i, 4, 0.36) + round(i + 1, 4, 0.36);
                        p.metal.plate(c + v(0.0, 0.004, 0.0), 0.04, 6, iron(), dark_iron());
                    }
                }
            }
            // Embers under the plates.
            let hot = shade(fire(), 0.45);
            let y = BED + 0.004;
            p.glow.quad([v(-0.9, y, 0.012), v(0.9, y, 0.012), v(0.9, y, -0.012), v(-0.9, y, -0.012)], hot);
            if nr == 1 {
                p.glow.quad([v(-0.012, y, 0.9), v(0.012, y, 0.9), v(0.012, y, -0.9), v(-0.012, y, -0.9)], hot);
            }
        }
        RoomKind::GuardPost => {
            sheet(s, ink(0x4A2A22));
            for row in 0..5u32 {
                let z = -0.8 + 0.4 * row as f32;
                let cut = [0.1, -0.35, 0.45][(row as usize + usize::from(nr)) % 3];
                let c = shade(ink(0xA5563B), vary(row, 0.1));
                slab(s, (cut - 1.0) / 2.0, z, (cut + 1.0) / 2.0 - 0.012, 0.188, c);
                slab(s, (cut + 1.0) / 2.0, z, (1.0 - cut) / 2.0 - 0.012, 0.188, shade(c, 0.87));
            }
        }
        RoomKind::Pool => {
            stones(s, 5, ink(0x1F5E68), |a, b| {
                let c = [ink(0x3FA7A6), ink(0x2F7F98), ink(0x7CCFBE)][((a * 3 + b * 5 + u32::from(nr)) % 7 % 3) as usize];
                shade(c, vary(a * 5 + b, 0.08))
            });
            let y = 0.14;
            p.water.quad([v(-1.0, y, 1.0), v(1.0, y, 1.0), v(1.0, y, -1.0), v(-1.0, y, -1.0)], [0.12, 0.62, 0.66, 0.8]);
        }
        RoomKind::WebNest => {
            stones(s, 2, ink(0x2C2636), |a, b| shade(ink(0x5A4F6A), vary(a * 2 + b, 0.16)));
            // Threads from the middle, with sagging rings between them.
            let silk = ink(0xDAD4E8);
            let y = TOP + 0.006;
            let spokes = 8;
            for i in 0..spokes {
                let far = round(i, spokes, 1.0);
                let reach = 0.98 / far.x.abs().max(far.z.abs());
                thread(s, v(0.0, y, 0.0), far * reach + v(0.0, y, 0.0), 0.012, silk);
                for r in [0.26, 0.5, 0.74, 0.94] {
                    let (a, b) = (round(i, spokes, r), round(i + 1, spokes, r));
                    let m = (a + b) * 0.44;
                    let up = v(0.0, y, 0.0);
                    thread(s, a + up, m + up, 0.009, silk);
                    thread(s, m + up, b + up, 0.009, silk);
                }
            }
        }
        RoomKind::Shrine => {
            stones(s, 2, ink(0x2B1626), |a, b| shade(ink(0x7A3550), vary(a * 2 + b, 0.1)));
            let y = TOP + 0.003;
            if nr != 2 {
                p.metal.ring(v(0.0, y, 0.0), 0.62, 0.7, 20, brass(), gold());
                for i in 0..5 {
                    let (a, b) = (round(i, 5, 0.62), round(i + 2, 5, 0.62));
                    thread(&mut p.metal, a + v(0.0, y, 0.0), b + v(0.0, y, 0.0), 0.02, brass());
                }
            }
        }
        RoomKind::Crypt => {
            stones(s, 2, ink(0x22332F), |a, b| shade(ink(0x59706C), vary(a * 2 + b, 0.13)));
            for i in 0..3 {
                let a = v(chance(seed, i) * 1.6 - 0.8, TOP + 0.003, chance(seed, i + 9) * 1.6 - 0.8);
                let b = a + round(i * 3 + u32::from(nr), 8, 0.24);
                thread(s, a, b, 0.014, ink(0x24322F));
                thread(s, b, b + round(i * 3 + u32::from(nr) + 1, 8, 0.2), 0.01, ink(0x24322F));
            }
            diamond(s, 0.0, 0.0, 0.1, TOP + 0.002, ink(0x8FD0A8));
        }
        RoomKind::Cells => {
            stones(s, 3, ink(0x31343F), |a, b| shade(ink(0x747C8C), vary(a * 3 + b, 0.16)));
            litter(s, v(0.2, 0.02, -0.1), 0.8, 7 + 4 * u32::from(nr), seed, straw());
        }
        RoomKind::Parlour => {
            // Far too friendly.
            stones(s, 2, ink(0xB8862F), |a, b| if (a + b) % 2 == 0 { ink(0xE88CA0) } else { ink(0xF6DFC0) });
            for (x, z) in [(-0.5, -0.5), (0.5, 0.5)] {
                diamond(s, x, z, 0.2, TOP + 0.002, ink(0xF6DFC0));
            }
            for (x, z) in [(-0.5, 0.5), (0.5, -0.5)] {
                diamond(s, x, z, 0.2, TOP + 0.002, ink(0xC75C78));
            }
        }
        RoomKind::Core => {
            stones(s, 3, ink(0x3A1E1A), |a, b| shade(ink(0x9A6A54), vary(a * 3 + b, 0.13)));
        }
        RoomKind::Gate => {
            stones(s, 3, ink(0x221C3C), |a, b| shade(ink(0x5E5A86), vary(a * 3 + b, 0.17)));
        }
    }
    p.solid.grain(seed, 0.05);
    p
}

/// A flat strip that looks up.
pub fn thread(s: &mut Shape, a: Vec3, b: Vec3, half: f32, c: Ink) {
    let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X) * half;
    s.quad_out([a - side, b - side, b + side, a + side], Vec3::Y, c);
}
