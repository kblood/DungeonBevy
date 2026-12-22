//! Painted grain for stone and earth, and the crackle of lava and light on water. Computed at the start, seamless.

use crate::look::{hash, mix, smooth};

/// Bright and dark spots of several sizes that repeat after `period` cells. 0 to 1.
fn cloud(x: f32, y: f32, period: i32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (a, b) = (smooth(0.0, 1.0, x - x0), smooth(0.0, 1.0, y - y0));
    let at = |i: i32, j: i32| hash((x0 as i32 + i).rem_euclid(period), seed, (y0 as i32 + j).rem_euclid(period));
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * a;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * a;
    top + (low - top) * b
}
/// How far a place is from the border between two cells of a random net; 0 on the border.
fn cells(x: f32, y: f32, period: i32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second) = (9.0_f32, 9.0_f32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (a, b) = ((x0 + i).rem_euclid(period), (y0 + j).rem_euclid(period));
            let (px, py) = ((x0 + i) as f32 + hash(a, seed, b), (y0 + j) as f32 + hash(a, seed + 1, b));
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < first {
                (first, second) = (d, first);
            } else {
                second = second.min(d);
            }
        }
    }
    second - first
}

/// Dots along a side of a picture.
pub const SIZE: usize = 128;

pub fn stone(u: f32, v: f32) -> [f32; 3] {
    let big = cloud(u * 4.0, v * 4.0, 4, 1);
    let mid = cloud(u * 13.0, v * 13.0, 13, 2);
    let fine = cloud(u * 47.0, v * 47.0, 47, 3);
    let crack = smooth(0.0, 0.07, cells(u * 5.0 + big * 0.5 - 0.25, v * 5.0 + mid * 0.2, 5, 4));
    let pit = if fine > 0.88 { 0.72 } else { 1.0 };
    let v = (0.62 + 0.2 * big + 0.16 * mid + 0.16 * fine) * pit * (0.72 + 0.28 * crack);
    // Light spots warmer, dark spots cooler.
    [v * 1.02, v * 0.99, v * (1.05 - 0.10 * big)]
}
pub fn lava(u: f32, v: f32) -> [f32; 3] {
    let bend = cloud(u * 6.0, v * 6.0, 6, 11) * 0.7;
    let vein = 1.0 - smooth(0.0, 0.2, cells(u * 4.0 + bend, v * 4.0 + bend * 0.6, 4, 12));
    let warm = cloud(u * 9.0, v * 9.0, 9, 13);
    let plate = [0.20 + 0.28 * warm, 0.07 + 0.13 * warm, 0.04, 1.0];
    let c = mix(plate, [1.0, 1.0, 0.85, 1.0], vein);
    [c[0], c[1], c[2]]
}
pub fn water(u: f32, v: f32) -> [f32; 3] {
    let v = 0.72 + 0.28 * cloud(u * 7.0, v * 7.0, 7, 21) * (0.6 + 0.4 * cloud(u * 17.0, v * 17.0, 17, 22));
    [v, v, v]
}
/// Bright lines on black, as light through ripples draws them.
pub fn glint(u: f32, v: f32) -> [f32; 3] {
    let bend = cloud(u * 5.0, v * 5.0, 5, 31);
    let line = 1.0 - smooth(0.0, 0.30, cells(u * 6.0 + bend * 1.6, v * 6.0 + bend * 1.2, 6, 32));
    let v = line * line * line * (0.1 + 0.9 * cloud(u * 3.0, v * 3.0, 3, 33));
    [v, v, v]
}

/// The picture and all smaller ones after it, down to one dot; returns also how many there are. Numbers are linear light,
/// the bytes sRGB.
pub fn picture(of: impl Fn(f32, f32) -> [f32; 3]) -> (Vec<u8>, u32) {
    let mut level: Vec<[f32; 3]> = (0..SIZE * SIZE).map(|i| of((i % SIZE) as f32 / SIZE as f32, (i / SIZE) as f32 / SIZE as f32)).collect();
    let (mut bytes, mut size, mut count) = (Vec::new(), SIZE, 0);
    loop {
        for dot in &level {
            for v in dot {
                let v = v.clamp(0.0, 1.0);
                let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                bytes.push((s * 255.0 + 0.5) as u8);
            }
            bytes.push(255);
        }
        count += 1;
        if size == 1 {
            return (bytes, count);
        }
        let half = size / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [y * size + x, y * size + x + 1, (y + 1) * size + x, (y + 1) * size + x + 1];
                std::array::from_fn(|k| four.iter().map(|n| level[*n][k]).sum::<f32>() / 4.0)
            })
            .collect();
        size = half;
    }
}
