//! Numbers that float beside the mouse: small blocks in the plane z = 0, which the camera sees from +z.

use crate::outlines::alpha;
use bevy::math::Vec3;
use ug_shape::{Ink, Shape, ink};

/// Rows from the top, three bits each, the left one first.
fn glyph(c: char) -> [u8; 5] {
    match c {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b011, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        'x' => [0b000, 0b101, 0b010, 0b101, 0b000],
        _ => [0; 5],
    }
}
/// `$` is a coin. Letters are one metre high, begin at x = 0 and stand on y = 0, on a dark label.
pub fn sign(text: &str, c: Ink) -> Shape {
    const DOT: f32 = 0.2;
    let mut s = Shape::default();
    let wide = text.chars().map(advance).sum::<f32>() - DOT;
    let quad = |s: &mut Shape, x0: f32, x1: f32, y0: f32, y1: f32, z: f32, c: Ink| {
        s.quad([Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)], c);
    };
    // Drawn first, so the letters lie over it: both are see-through and belong to one mesh.
    let dark = alpha(ink(0x120C18), 0.72);
    quad(&mut s, -0.28, wide + 0.28, -0.18, 1.18, 0.0, dark);
    quad(&mut s, -0.38, -0.28, -0.08, 1.08, 0.0, dark);
    quad(&mut s, wide + 0.28, wide + 0.38, -0.08, 1.08, 0.0, dark);
    let mut x = 0.0;
    for letter in text.chars() {
        if letter == '$' {
            let coin = |s: &mut Shape, r: f32, z: f32, c: Ink| {
                let middle = Vec3::new(x + 0.4, 0.5, z);
                s.taper(middle, middle + Vec3::Z * 0.01, r, r, 16, c);
            };
            coin(&mut s, 0.42, 0.01, ink(0xC98A1E));
            coin(&mut s, 0.33, 0.03, ink(0xFFD257));
            quad(&mut s, x + 0.34, x + 0.46, 0.3, 0.7, 0.05, ink(0xB87414));
        }
        for (row, bits) in glyph(letter).into_iter().enumerate() {
            for column in (0..3_u8).filter(|i| bits & (0b100_u8 >> *i) != 0) {
                let (left, up) = (x + f32::from(column) * DOT, 1.0 - (row + 1) as f32 * DOT);
                quad(&mut s, left, left + DOT, up, up + DOT, 0.02, c);
            }
        }
        x += advance(letter);
    }
    s
}
fn advance(c: char) -> f32 {
    if c == '$' { 1.05 } else { 0.8 }
}
