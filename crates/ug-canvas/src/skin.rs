//! The look of all boards: dark wood and leather, brass, and parchment for whatever comes from the town.

use crate::{Area, Canvas, DARK, Ink, Picture, icon, width};

pub const WOOD: Ink = [58, 38, 27, 250];
pub const LEATHER: Ink = [38, 23, 21, 255];
pub const BRASS: Ink = [196, 146, 66, 255];
pub const BRASS_LIGHT: Ink = [255, 222, 140, 255];
pub const BRASS_DARK: Ink = [104, 68, 30, 255];
pub const PARCHMENT: Ink = [226, 200, 150, 255];
/// Letters on wood, and quieter ones.
pub const CREAM: Ink = [247, 232, 200, 255];
pub const SAND: Ink = [198, 168, 124, 255];
/// Letters on parchment.
pub const SEPIA: Ink = [62, 34, 20, 255];
pub const RUST: Ink = [158, 44, 24, 255];
pub const GOOD: Ink = [142, 216, 112, 255];
pub const BAD: Ink = [255, 118, 92, 255];
pub const MANA: Ink = [104, 146, 255, 255];
pub const GOLD: Ink = [255, 202, 84, 255];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    /// The mouse is on it.
    Lit,
    /// Chosen.
    On,
    /// Can't be used now.
    Off,
}

fn grain(x: i32, y: i32, seed: i32) -> i32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(974_711)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 255) as i32
}
pub fn shade(c: Ink, by: i32) -> Ink {
    let f = |v: u8| (i32::from(v) + by).clamp(0, 255) as u8;
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}
pub fn mix(a: Ink, b: Ink, part: i32, of: i32) -> Ink {
    let f = |k: usize| (i32::from(a[k]) + (i32::from(b[k]) - i32::from(a[k])) * part / of.max(1)).clamp(0, 255) as u8;
    [f(0), f(1), f(2), f(3)]
}

/// Lays a surface dot by dot; the four corner dots stay free.
fn cover(c: &mut Canvas, a: Area, ink: impl Fn(i32, i32) -> Ink) {
    let part = c.touch(a);
    for y in part.y..part.y + part.h {
        for x in part.x..part.x + part.w {
            let (i, j) = (x - a.x, y - a.y);
            if (i == 0 || i == a.w - 1) && (j == 0 || j == a.h - 1) {
                continue;
            }
            let at = (y as usize * c.width + x as usize) * 4;
            c.dots[at..at + 4].copy_from_slice(&ink(i, j));
        }
    }
}

pub fn wood(c: &mut Canvas, a: Area) {
    cover(c, a, |x, y| {
        // Planks lie, 13 dots high, each with its own tone and long streaks of grain.
        let (plank, in_plank) = ((y + a.y).div_euclid(13), (y + a.y).rem_euclid(13));
        let streak = grain((x + plank * 37) / 9, y, 3) - 128;
        let tone = grain(0, plank, 11) / 18 - 7 + streak / 16 + grain(x, y, 5) / 64;
        shade(WOOD, if in_plank == 0 { -20 } else { tone + if in_plank == 1 { 8 } else { 0 } })
    });
}

/// A wooden board with a brass edge and a rivet in each corner.
pub fn board(c: &mut Canvas, a: Area) {
    wood(c, a);
    rim(c, a);
}
pub fn rim(c: &mut Canvas, a: Area) {
    let ring = |c: &mut Canvas, by: i32, top: Ink, low: Ink| {
        let (x, y, w, h) = (a.x + by, a.y + by, a.w - 2 * by, a.h - 2 * by);
        c.rect(Area::new(x + 1, y, w - 2, 1), top);
        c.rect(Area::new(x, y + 1, 1, h - 2), top);
        c.rect(Area::new(x + 1, y + h - 1, w - 2, 1), low);
        c.rect(Area::new(x + w - 1, y + 1, 1, h - 2), low);
    };
    ring(c, 0, [18, 10, 8, 255], [10, 6, 5, 255]);
    ring(c, 1, BRASS, BRASS_DARK);
    ring(c, 2, [30, 18, 12, 255], [84, 56, 36, 255]);
    if a.w > 24 && a.h > 18 {
        for (x, y) in [(3, 3), (a.w - 6, 3), (3, a.h - 6), (a.w - 6, a.h - 6)] {
            c.rect(Area::new(a.x + x, a.y + y, 3, 3), BRASS);
            c.dot(a.x + x, a.y + y, BRASS_LIGHT);
            c.dot(a.x + x + 2, a.y + y + 2, BRASS_DARK);
        }
    }
}

/// A sunken field on a board.
pub fn leather(c: &mut Canvas, a: Area) {
    cover(c, a, |x, y| {
        let edge = if y == 0 || x == 0 {
            -20
        } else if y == a.h - 1 || x == a.w - 1 {
            26
        } else {
            0
        };
        shade(LEATHER, edge + grain(x / 2, y / 2, 7) / 40 + grain(x, y, 9) / 60 - 4)
    });
}

pub fn parchment(c: &mut Canvas, a: Area) {
    cover(c, a, |x, y| {
        let rim = x.min(y).min(a.w - 1 - x).min(a.h - 1 - y);
        if rim == 0 && grain(x / 2, y / 2, 21) > 170 {
            return [92, 58, 32, 255];
        }
        let burnt = match rim {
            0 => -84,
            1 => -42,
            2..=4 => -16 + rim * 3,
            _ => 0,
        };
        shade(PARCHMENT, burnt + grain(x / 5, y / 4, 23) / 26 + grain(x, y, 25) / 50 - 8)
    });
}

/// A raised plate that can be pushed.
pub fn plate(c: &mut Canvas, a: Area, state: State) {
    let (face, edge) = match state {
        State::Idle => ([86, 57, 38, 255], BRASS),
        State::Lit => ([116, 78, 50, 255], BRASS_LIGHT),
        State::On => ([142, 88, 34, 255], BRASS_LIGHT),
        State::Off => ([48, 35, 30, 255], [92, 72, 52, 255]),
    };
    cover(c, a, |x, y| {
        if x == 0 || y == 0 || x == a.w - 1 || y == a.h - 1 {
            return [16, 9, 7, 255];
        }
        if y == 1 || x == 1 {
            return edge;
        }
        if y == a.h - 2 || x == a.w - 2 {
            return mix(edge, [20, 12, 8, 255], 6, 10);
        }
        shade(face, 12 - 26 * y / a.h.max(1) + grain(x, y / 2, 31) / 44)
    });
    if state == State::On {
        c.frame(Area::new(a.x - 1, a.y - 1, a.w + 2, a.h + 2), [255, 206, 104, 130]);
    }
}

/// `share` in thousandths.
pub fn bar(c: &mut Canvas, a: Area, share: i32, ink: Ink) {
    c.rect(a, [16, 10, 9, 255]);
    c.rect(Area::new(a.x + 1, a.y + a.h - 1, a.w - 1, 1), [96, 68, 44, 255]);
    let (room, high) = (a.w - 2, a.h - 2);
    let long = room * share.clamp(0, 1000) / 1000;
    for y in 0..high {
        c.rect(Area::new(a.x + 1, a.y + 1 + y, long, 1), shade(ink, if y == 0 { 42 } else { -46 * y / high.max(1) }));
    }
    if share > 0 && long == 0 {
        c.rect(Area::new(a.x + 1, a.y + 1, 1, high), ink);
    }
}

/// The same picture for something that is not yet known: only its shape in grey.
pub fn grey(m: &Picture) -> Picture {
    let mut out = m.clone();
    for d in out.dots.chunks_exact_mut(4) {
        let v = ((u32::from(d[0]) * 3 + u32::from(d[1]) * 5 + u32::from(d[2]) * 2) / 10) as i32;
        let v = 44 + v * 2 / 5;
        (d[0], d[1], d[2]) = ((v + 6) as u8, v as u8, (v - 8).max(0) as u8);
    }
    out
}

/// Whole pictures, twice as large.
pub fn twice(m: &Picture) -> Picture {
    let mut out = Picture::new(m.wide * 2, m.high * 2);
    for y in 0..out.high {
        for x in 0..out.wide {
            let from = (y / 2 * m.wide + x / 2) * 4;
            let to = (y * out.wide + x) * 4;
            out.dots[to..to + 4].copy_from_slice(&m.dots[from..from + 4]);
        }
    }
    out
}

pub fn put(c: &mut Canvas, x: i32, y: i32, name: &str) {
    c.picture(x, y, &icon(name));
}
/// An icon drawn half as large, 10 by 10, for lists.
pub fn put_small(c: &mut Canvas, x: i32, y: i32, name: &str) {
    let m = icon(name);
    let mut small = Picture::new(m.wide / 2, m.high / 2);
    for j in 0..small.high {
        for i in 0..small.wide {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let at = ((j * 2 + dy) * m.wide + i * 2 + dx) * 4;
                let d = &m.dots[at..at + 4];
                let cover = u32::from(d[3]);
                for k in 0..3 {
                    sum[k] += u32::from(d[k]) * cover;
                }
                sum[3] += cover;
            }
            if sum[3] >= 255 * 2 {
                small.set(i as i32, j as i32, [(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, 255]);
            }
        }
    }
    c.picture(x, y, &small);
}

pub fn text_mid(c: &mut Canvas, mid: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(mid - width(text) * scale / 2, y, text, scale, ink);
}
pub fn text_right(c: &mut Canvas, right: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(right - width(text) * scale, y, text, scale, ink);
}
/// Letters with a soft shadow, for wood.
pub fn carved(c: &mut Canvas, x: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(x, y + scale, text, scale, [DARK[0], DARK[1], DARK[2], 190]);
    c.text(x, y, text, scale, ink);
}
