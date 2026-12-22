//! The name of the game in big glowing letters, each a little out of line. Worked out once for each text and size.

use ug_canvas::{Area, Canvas, Ink, WHITE, width};

#[derive(Clone, Debug, Default)]
pub struct Logo {
    text: String,
    scale: i32,
    pub wide: i32,
    pub high: i32,
    dots: Vec<(i16, i16, Ink)>,
}
const ROOM: i32 = 9;

impl Logo {
    pub fn draw(&mut self, c: &mut Canvas, x: i32, y: i32, text: &str, scale: i32) {
        if self.text != text || self.scale != scale {
            *self = Logo::make(text, scale);
        }
        for (dx, dy, ink) in &self.dots {
            c.dot(x + i32::from(*dx), y + i32::from(*dy), *ink);
        }
    }

    fn make(text: &str, scale: i32) -> Logo {
        let (wide, high) = (width(text) * scale + 2 * ROOM, 11 * scale + 2 * ROOM);
        let mut plain = Canvas::new(wide as usize, high as usize);
        let mut pen = ROOM;
        for (i, letter) in text.chars().enumerate() {
            let one = letter.to_string();
            let off = [0, 1, 0, -1, 1, 0, -1][i % 7] * scale / 3;
            plain.text(pen, ROOM + 2 * scale + off, &one, scale, WHITE);
            pen += (width(&one) + 1) * scale;
        }
        let full = |x: i32, y: i32| plain.whole().holds(x, y) && plain.dots[((y * wide + x) * 4 + 3) as usize] > 0;
        let mut dots = Vec::new();
        for y in 0..high {
            for x in 0..wide {
                let ink: Ink = if full(x, y) {
                    // From pale gold above to embers below, with a light upper edge.
                    let part = ((y - ROOM - 2 * scale) as f32 / (7 * scale) as f32).clamp(0.0, 1.0);
                    let mix = |a: f32, b: f32| (a + (b - a) * part) as u8;
                    if !full(x, y - 1) || !full(x - 1, y) {
                        [255, 246, mix(214.0, 150.0), 255]
                    } else if !full(x, y + 1) || !full(x + 1, y) {
                        [mix(190.0, 132.0), mix(108.0, 36.0), 24, 255]
                    } else {
                        [255, mix(214.0, 112.0), mix(110.0, 34.0), 255]
                    }
                } else {
                    let near = (-ROOM..=ROOM)
                        .flat_map(|j| (-ROOM..=ROOM).map(move |i| (i, j)))
                        .filter(|(i, j)| full(x + i, y + j))
                        .map(|(i, j)| i * i + j * j)
                        .min();
                    match near {
                        Some(0..=4) => [30, 12, 8, 255],
                        Some(d) if d < ROOM * ROOM => {
                            let far = (d as f32).sqrt() / ROOM as f32;
                            [255, 118, 30, (104.0 * (1.0 - far) * (1.0 - far)) as u8 + 1]
                        }
                        _ => continue,
                    }
                };
                dots.push((x as i16 - ROOM as i16, y as i16 - ROOM as i16, ink));
            }
        }
        Logo { text: text.to_owned(), scale, wide: wide - 2 * ROOM, high: high - 2 * ROOM, dots }
    }
}

/// Dark from the left edge, so that the buttons can be read over the picture.
pub fn curtain(c: &mut Canvas, wide: i32) {
    let high = c.height as i32;
    for x in 0..wide {
        let part = 1.0 - x as f32 / wide as f32;
        c.rect(Area::new(x, 0, 1, high), [12, 6, 10, (215.0 * part * part * (3.0 - 2.0 * part)) as u8]);
    }
}
