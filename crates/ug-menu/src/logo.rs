//! The name of the game: letters bent out of glowing iron, and in the round one the hero who gets away with his map.
//! Each letter is a few strokes that grow thicker and thinner; worked out once for each width.

use ug_canvas::{Area, Canvas, Ink};

#[derive(Clone, Debug, Default)]
pub struct Logo {
    wanted: i32,
    /// Of the letters, without glow and shadow.
    pub high: i32,
    dots: Vec<(i16, i16, Ink)>,
}
/// Room for the glow.
const ROOM: i32 = 12;

/// x, y and half the thickness. The high letters go from 0 to 1.
type Point = (f32, f32, f32);

fn bow(mid: (f32, f32), size: (f32, f32), turn: (f32, f32), thick: (f32, f32, f32)) -> Vec<Point> {
    (0..=24)
        .map(|i| {
            let part = i as f32 / 24.0;
            let a = (turn.0 + (turn.1 - turn.0) * part).to_radians();
            let t = if part < 0.5 { thick.0 + (thick.1 - thick.0) * 2.0 * part } else { thick.1 + (thick.2 - thick.1) * (2.0 * part - 1.0) };
            (mid.0 + size.0 * a.cos(), mid.1 + size.1 * a.sin(), t)
        })
        .collect()
}
/// How wide a letter is, and its strokes.
fn letter(c: char) -> (f32, Vec<Vec<Point>>) {
    match c {
        'L' => (
            0.84,
            vec![
                vec![(0.20, 0.10, 0.13), (0.22, 0.50, 0.105), (0.20, 0.89, 0.115)],
                vec![(0.20, 0.90, 0.10), (0.45, 0.92, 0.085), (0.66, 0.86, 0.10), (0.72, 0.74, 0.03)],
                vec![(0.02, 0.09, 0.03), (0.20, 0.05, 0.07), (0.40, 0.07, 0.03)],
            ],
        ),
        'e' => (
            0.67,
            vec![
                bow((0.32, 0.69), (0.235, 0.25), (-8.0, -320.0), (0.06, 0.115, 0.035)),
                vec![(0.10, 0.72, 0.05), (0.55, 0.655, 0.055)],
            ],
        ),
        't' => (
            0.54,
            vec![
                vec![(0.24, 0.16, 0.05), (0.24, 0.40, 0.10), (0.23, 0.76, 0.105), (0.31, 0.93, 0.09), (0.47, 0.89, 0.03)],
                vec![(0.02, 0.43, 0.03), (0.25, 0.40, 0.07), (0.47, 0.36, 0.035)],
            ],
        ),
        'O' => (1.14, vec![bow(DOOR, DOOR_SIZE, (0.0, 360.0), (0.095, 0.095, 0.095))]),
        'n' => (
            0.79,
            vec![
                vec![(0.06, 0.44, 0.035), (0.17, 0.45, 0.09), (0.17, 0.93, 0.105)],
                vec![
                    (0.20, 0.62, 0.06),
                    (0.32, 0.47, 0.09),
                    (0.48, 0.47, 0.10),
                    (0.57, 0.62, 0.10),
                    (0.56, 0.80, 0.095),
                    (0.62, 0.93, 0.10),
                    (0.70, 0.90, 0.03),
                ],
            ],
        ),
        'G' => (
            1.02,
            vec![
                bow((0.50, 0.50), (0.39, 0.43), (-38.0, -318.0), (0.05, 0.125, 0.10)),
                vec![(0.80, 0.80, 0.10), (0.82, 0.60, 0.10)],
                vec![(0.54, 0.59, 0.035), (0.80, 0.575, 0.075), (0.95, 0.58, 0.035)],
            ],
        ),
        'o' => (0.70, vec![bow((0.33, 0.69), (0.225, 0.25), (0.0, 360.0), (0.11, 0.11, 0.11))]),
        _ => (0.26, Vec::new()),
    }
}
/// The hole of the large O.
const DOOR: (f32, f32) = (0.55, 0.49);
const DOOR_SIZE: (f32, f32) = (0.45, 0.47);

const HERO: [&str; 17] = [
    "......RR.......",
    ".....RRHHH.....",
    "....R.HHHHH....",
    "......HHWWW....",
    "......HHHWH....",
    ".......HHH.....",
    "....BBBBBB..MMM",
    "...BBBBBBBHHMmM",
    "..CBBBBBB.HHmMM",
    ".CC.BBBBB...MmM",
    "CCC.BBBBB......",
    "CC..BBBBBB.....",
    "....BBB.BBB....",
    "...BBB...BB....",
    "..BBB....BBB...",
    ".BB.......BB...",
    ".B........BBB..",
];

impl Logo {
    /// `wide`: of the letters. The left upper corner of the L comes to `x`, `y`.
    pub fn draw(&mut self, c: &mut Canvas, x: i32, y: i32, wide: i32) {
        if self.wanted != wide {
            *self = Logo::make(wide);
        }
        for (dx, dy, ink) in &self.dots {
            c.dot(x + i32::from(*dx), y + i32::from(*dy), *ink);
        }
    }

    fn make(wide: i32) -> Logo {
        // Each a little out of line.
        let lines = [0.0, 0.02, -0.03, 0.0, -0.02, 0.02, 0.0, 0.0, 0.0, 0.03];
        let (mut strokes, mut pen, mut door): (Vec<[Point; 2]>, f32, (f32, f32)) = (Vec::new(), 0.0, DOOR);
        for (c, off) in "Let One Go".chars().zip(lines) {
            let (own, parts) = letter(c);
            if c == 'O' {
                door = (pen + DOOR.0, off + DOOR.1);
            }
            for part in parts {
                strokes.extend(part.windows(2).map(|p| [p[0], p[1]].map(|(x, y, t)| (x + pen, y + off, t))));
            }
            pen += own;
        }
        let k = wide as f32 / pen;
        let (w, h) = (wide + 2 * ROOM, (1.06 * k) as i32 + 2 * ROOM + 4);
        let place = |i: i32| ((i - ROOM) as f32 + 0.5) / k;
        // Dots to the edge of the nearest stroke, below 0 inside.
        let mut field = Vec::with_capacity((w * h) as usize);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = (place(i), place(j));
                let near = strokes.iter().fold(9.0f32, |least, [a, b]| {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy + 1e-9)).clamp(0.0, 1.0);
                    least.min((x - a.0 - dx * t).hypot(y - a.1 - dy * t) - (a.2 + (b.2 - a.2) * t))
                });
                field.push(near * k);
            }
        }
        let at = |i: i32, j: i32| field[(j.clamp(0, h - 1) * w + i.clamp(0, w - 1)) as usize];
        let depth = ((k * 0.07).round() as i32).max(2);
        let bevel = (k * 0.045).max(1.6);
        // The hero stands in the light of his way out.
        let big = ((0.7 * k / 17.0 + 0.2) as i32).max(1);
        let (hx, hy) = (ROOM + (door.0 * k - 7.5 * big as f32) as i32, ROOM + (door.1 * k - 8.0 * big as f32) as i32);
        let hero = |i: i32, j: i32| -> Option<Ink> {
            let (col, row) = ((i - hx).div_euclid(big), (j - hy).div_euclid(big));
            let c = *HERO.get(usize::try_from(row).ok()?)?.as_bytes().get(usize::try_from(col).ok()?)?;
            Some(match c {
                b'R' => [196, 52, 32, 255],
                b'H' => [74, 80, 104, 255],
                b'W' => [28, 18, 24, 255],
                b'B' => [58, 40, 60, 255],
                b'C' => [150, 38, 30, 255],
                b'M' => [255, 250, 226, 255],
                b'm' => [190, 60, 40, 255],
                _ => return None,
            })
        };
        let mut dots = Vec::new();
        for j in 0..h {
            for i in 0..w {
                let d = at(i, j);
                let under = (1..=depth).map(|n| at(i, j - n)).fold(9.0, f32::min);
                let off = ((place(i) - door.0) / DOOR_SIZE.0).hypot((place(j) - door.1) / DOOR_SIZE.1);
                let ink: Ink = if let Some(ink) = hero(i, j) {
                    ink
                } else if d < 0.2 {
                    // Pale gold above, embers below; light from the upper left on the rounded edge.
                    let v = place(j).clamp(0.0, 1.0);
                    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * t);
                    let mid = [246.0, 140.0, 40.0];
                    let face =
                        if v < 0.55 { mix([255.0, 226.0, 128.0], mid, v / 0.55) } else { mix(mid, [176.0, 52.0, 20.0], (v - 0.55) / 0.45) };
                    let edge = (1.0 + (d - 0.2) / bevel).clamp(0.0, 1.0).sqrt();
                    let slope = (at(i + 1, j) - at(i - 1, j)) * 0.275 + (at(i, j + 1) - at(i, j - 1)) * 0.415;
                    let rough = ((i * 7349) ^ (j * 9151)).wrapping_mul(26_544).rem_euclid(251) as f32 / 251.0 - 0.5;
                    let [r, g, b] = face.map(|c| (c - slope * 95.0 * edge + rough * 12.0).clamp(0.0, 255.0) as u8);
                    [r, g, b, 255]
                } else if d < 1.6 {
                    [24, 9, 8, 255]
                } else if under < 0.2 {
                    [104, 40, 16, 255]
                } else if under < 1.6 {
                    [24, 9, 8, 255]
                } else if off < 1.0 {
                    let light = 1.0 - off;
                    [(190.0 + 80.0 * light).min(255.0) as u8, (78.0 + 130.0 * light) as u8, (22.0 + 60.0 * light) as u8, 255]
                } else {
                    let glow = (1.0 - (d - 1.0) / 11.0).clamp(0.0, 1.0).powi(2);
                    if glow <= 0.01 {
                        continue;
                    }
                    [255, 110, 26, (107.0 * glow) as u8]
                };
                dots.push(((i - ROOM) as i16, (j - ROOM) as i16, ink));
            }
        }
        Logo { wanted: wide, high: h - 2 * ROOM, dots }
    }
}

/// Dark from the left edge, so that the buttons can be read over the picture, and a little from the others: all eyes on the fire.
pub fn curtain(c: &mut Canvas, wide: i32) {
    let (w, h) = (c.width as i32, c.height as i32);
    let ink = |part: f32, most: f32| [12, 6, 10, (most * part * part * (3.0 - 2.0 * part)) as u8];
    for x in 0..wide {
        c.rect(Area::new(x, 0, 1, h), ink(1.0 - x as f32 / wide as f32, 238.0));
    }
    let (above, below, right) = (h / 4, h * 2 / 5, w / 5);
    for n in 0..above {
        c.rect(Area::new(0, n, w, 1), ink(1.0 - n as f32 / above as f32, 190.0));
    }
    for n in 0..below {
        c.rect(Area::new(0, h - 1 - n, w, 1), ink(1.0 - n as f32 / below as f32, 215.0));
    }
    for n in 0..right {
        c.rect(Area::new(w - 1 - n, 0, 1, h), ink(1.0 - n as f32 / right as f32, 170.0));
    }
}
