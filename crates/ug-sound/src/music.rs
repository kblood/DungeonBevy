//! A quiet tune that never ends the same way: two layers that go round (strings, and drums for a fight) and single bells and plucked
//! strings that lib.rs lays over them by chance. All in D minor; the bells have only the five tones that fit every chord.

use crate::dsp::*;

fn hz(half_tones: i32) -> f32 {
    // From the low D.
    73.416 * 2f32.powf(half_tones as f32 / 12.0)
}

/// Adds a note into a wave that goes round: what rings on past the end is heard at the start.
fn note(on: &mut [f32], at: f32, long: f32, strong: f32, mut sound: impl FnMut(f32) -> f32) {
    let (n, from) = (on.len(), (at * MUSIC as f32) as usize);
    for i in 0..(long * MUSIC as f32) as usize {
        on[(from + i) % n] += sound(i as f32 / MUSIC as f32) * strong;
    }
}

/// Three slightly different saws, rounded by a slow filter: a few low strings together.
fn strings(on: &mut [f32], at: f32, long: f32, tone: f32, strong: f32, seed: u32) {
    let mut dice = Chance::new(seed);
    let mut turns = [dice.unit(), dice.unit(), dice.unit()];
    let mut filter = Filter::new(MUSIC);
    let wobble = dice.between(4.4, 5.6);
    note(on, at, long, strong, |t| {
        let bend = 1.0 + 0.0025 * sine(wobble, t);
        let mut saw = 0.0;
        for (turn, off) in turns.iter_mut().zip([0.9965, 1.0, 1.0041]) {
            *turn = (*turn + tone * off * bend / MUSIC as f32).fract();
            saw += *turn * 2.0 - 1.0;
        }
        let breath = swell(t, long, long * 0.35, long * 0.45);
        filter.step(saw * 0.33, 280.0 + 620.0 * breath, 0.7).low * breath
    });
}

/// The room of a wave that goes round: played twice, the second time is kept.
fn round_room(wave: &[f32], wet: f32) -> Wave {
    let twice: Wave = wave.iter().chain(wave).copied().collect();
    room(&twice, MUSIC, wet, 0.0).split_off(wave.len())
}

/// Without fading the ends: they join.
fn level(mut wave: Wave, peak: f32) -> Wave {
    let top = wave.iter().fold(0.0001f32, |a, s| a.max(s.abs()));
    wave.iter_mut().for_each(|s| *s *= peak / top);
    wave
}

/// 32 seconds: a drone, and chords that breathe over it.
pub fn bed() -> Wave {
    let mut out = vec![0.0; 32 * MUSIC as usize];
    for i in 0..4 {
        strings(&mut out, i as f32 * 8.0, 10.0, hz(0), 0.5, 30 + i);
        strings(&mut out, i as f32 * 8.0 + 4.0, 9.0, hz(7), 0.28, 40 + i);
    }
    // Dm, C, Bb, Am; the drone below keeps them at home.
    let chords: [&[i32]; 4] = [&[12, 15, 19, 24], &[10, 14, 17, 22], &[8, 12, 15, 20], &[7, 10, 14, 19]];
    for (i, chord) in chords.iter().enumerate() {
        for (j, tone) in chord.iter().enumerate() {
            strings(&mut out, i as f32 * 8.0 + j as f32 * 0.5, 9.5, hz(*tone), 0.26 - 0.03 * j as f32, (60 + i * 7 + j) as u32);
        }
    }
    // A slow line on top, like a cello far away.
    for (at, long, tone) in
        [(1.0, 5.0, 24), (5.5, 3.5, 27), (9.0, 6.0, 26), (15.5, 2.5, 22), (17.0, 6.0, 24), (23.0, 3.0, 20), (25.5, 6.0, 19)]
    {
        strings(&mut out, at, long, hz(tone), 0.3, 100 + tone as u32);
    }
    level(round_room(&out, 0.5), 0.68)
}

/// 16 seconds at 90 beats: skins, a low figure that does not let go, iron on the last beat.
pub fn tension() -> Wave {
    let beat = 60.0 / 90.0;
    let mut out = vec![0.0; (24.0 * beat * MUSIC as f32) as usize];
    for bar in 0..6 {
        let start = bar as f32 * 4.0 * beat;
        for (at, strong, low) in [
            (0.0, 1.0, 48.0),
            (0.75, 0.5, 58.0),
            (1.5, 0.8, 52.0),
            (2.0, 0.55, 58.0),
            (2.5, 0.9, 48.0),
            (3.0, 0.5, 62.0),
            (3.5, 0.65, 62.0),
        ] {
            let mut turn = 0.0f32;
            note(&mut out, start + at * beat, 0.5, strong, |t| {
                turn += (low + 70.0 * fade(t, 30.0)) / MUSIC as f32;
                sine(1.0, turn) * fade(t, 9.0) * (t * 500.0).min(1.0)
            });
            let (mut dice, mut filter) = (Chance::new(200 + bar * 9), Filter::new(MUSIC));
            note(&mut out, start + at * beat, 0.08, strong * 0.35, |t| filter.step(dice.noise(), 900.0, 1.0).band * fade(t, 45.0));
        }
        let figure = [0, 0, 12, 0, 15, 12, 10, 7];
        for (i, tone) in figure.into_iter().enumerate() {
            let tone = if bar % 3 == 2 { tone - 2 } else { tone };
            strings(&mut out, start + i as f32 * 0.5 * beat, 0.36, hz(tone), 0.55, 300 + (bar * 8) + i as u32);
        }
        if bar % 2 == 1 {
            note(&mut out, start + 3.0 * beat, 1.6, 0.12, |t| {
                (sine(521.0, t) + 0.7 * sine(863.0, t) + 0.5 * sine(1427.0, t)) * fade(t, 4.0)
            });
        }
    }
    level(round_room(&out, 0.3), 0.68)
}

/// A small old bell; its pitch comes from the speed at which it is played. This is the D above the middle C.
pub fn bell() -> Wave {
    let tone = hz(24);
    let long = 3.2;
    let wave: Wave = (0..(long * MUSIC as f32) as usize)
        .map(|i| {
            let t = i as f32 / MUSIC as f32;
            [(1.0, 1.0, 1.3), (2.003, 0.5, 2.0), (2.41, 0.3, 2.6), (3.01, 0.25, 3.4), (4.52, 0.15, 5.0), (6.8, 0.08, 9.0)]
                .iter()
                .map(|(k, strong, speed)| sine(tone * k, t) * strong * fade(t, *speed))
                .sum::<f32>()
                * (t * 300.0).min(1.0)
        })
        .collect();
    finish(room(&wave, MUSIC, 0.6, 0.8), 0.6)
}
/// A plucked gut string (Karplus and Strong), the same D.
pub fn pluck() -> Wave {
    let mut dice = Chance::new(77);
    let mut line: Vec<f32> = (0..(MUSIC as f32 / hz(24)) as usize).map(|_| dice.noise()).collect();
    let n = line.len();
    // A thumb, not a nail: the noise it begins with is rounded first.
    for _ in 0..3 {
        for i in 0..n {
            line[i] = (line[i] + line[(i + 1) % n]) * 0.5;
        }
    }
    let mut out = Vec::with_capacity(2 * MUSIC as usize);
    for i in 0..2 * MUSIC as usize {
        let (a, b) = (line[i % n], line[(i + 1) % n]);
        out.push(a);
        line[i % n] = (a + b) * 0.4985;
    }
    finish(room(&out, MUSIC, 0.5, 0.6), 0.6)
}
/// Speeds of the bell and the string that fit: the five tones D F G A C over two octaves.
pub const TONES: [f32; 10] = [0.5, 0.5946, 0.6674, 0.7492, 0.8909, 1.0, 1.1892, 1.3348, 1.4983, 1.7818];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops_join_without_a_click() {
        for wave in [bed(), tension()] {
            let step = |a: f32, b: f32| (a - b).abs();
            let usual = wave.windows(2).map(|w| step(w[0], w[1])).fold(0.0, f32::max);
            assert!(step(wave[0], wave[wave.len() - 1]) <= usual);
        }
    }
}
