//! What all sounds are made of: noise, tones, a filter, a room, and the bytes of a WAV file. No engine in here.

use std::f32::consts::TAU;

/// Samples a second of effects and voices; music is dull and warm anyway and makes do with half of it.
pub const RATE: u32 = 44_100;
pub const MUSIC: u32 = 22_050;

pub type Wave = Vec<f32>;

/// Xorshift: always the same sounds.
#[derive(Clone, Debug)]
pub struct Chance(u32);
impl Chance {
    pub fn new(seed: u32) -> Chance {
        Chance(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    /// -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

pub fn make(seconds: f32, mut at: impl FnMut(f32) -> f32) -> Wave {
    (0..(seconds * RATE as f32) as usize).map(|i| at(i as f32 / RATE as f32)).collect()
}
pub fn sine(hz: f32, t: f32) -> f32 {
    (TAU * (hz * t).fract()).sin()
}
/// Dies away from 1, `speed` times a second to a third.
pub fn fade(t: f32, speed: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (-t * speed).exp() }
}
/// Up in `rise` seconds, down in the last `fall` of `length`.
pub fn swell(t: f32, length: f32, rise: f32, fall: f32) -> f32 {
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    smooth(t / rise.max(0.001)) * smooth((length - t) / fall.max(0.001))
}

/// A state variable filter that may be moved while it runs.
#[derive(Clone, Debug)]
pub struct Filter {
    rate: f32,
    one: f32,
    two: f32,
}
pub struct Parts {
    pub low: f32,
    /// 1 at its middle, however sharp it is.
    pub band: f32,
    pub high: f32,
}
impl Filter {
    pub fn new(rate: u32) -> Filter {
        Filter { rate: rate as f32, one: 0.0, two: 0.0 }
    }
    pub fn step(&mut self, x: f32, hz: f32, sharp: f32) -> Parts {
        let g = (std::f32::consts::PI * (hz / self.rate).clamp(0.0001, 0.45)).tan();
        let k = 1.0 / sharp.max(0.3);
        let a = 1.0 / (1.0 + g * (g + k));
        let rest = x - self.two;
        let band = a * self.one + g * a * rest;
        let low = self.two + g * a * self.one + g * g * a * rest;
        self.one = 2.0 * band - self.one;
        self.two = 2.0 * low - self.two;
        Parts { low, band: band * k, high: x - k * band - low }
    }
}

/// Noise in a band, dying away.
pub fn puff(seed: u32, seconds: f32, from: f32, to: f32, sharp: f32, speed: f32) -> Wave {
    let (mut dice, mut filter) = (Chance::new(seed), Filter::new(RATE));
    make(seconds, |t| {
        let hz = from * (to / from).powf(t / seconds);
        filter.step(dice.noise(), hz, sharp).band * fade(t, speed) * (t * 900.0).min(1.0)
    })
}
/// A body that is struck: tones (hertz, strength, how fast it dies).
pub fn body(seconds: f32, tones: &[(f32, f32, f32)]) -> Wave {
    make(seconds, |t| tones.iter().map(|(hz, strong, speed)| sine(*hz, t) * strong * fade(t, *speed)).sum())
}
/// A blow on something big: a tone that falls.
pub fn thump(seconds: f32, from: f32, to: f32, speed: f32) -> Wave {
    let mut turn = 0.0f32;
    make(seconds, |t| {
        turn = (turn + (to + (from - to) * fade(t, speed * 3.0)) / RATE as f32).fract();
        (TAU * turn).sin() * fade(t, speed) * (t * 700.0).min(1.0)
    })
}

/// Adds `what` at a time in seconds; the wave grows when needed.
pub fn lay(on: &mut Wave, what: &[f32], at: f32, strong: f32) {
    let from = (at.max(0.0) * RATE as f32) as usize;
    if on.len() < from + what.len() {
        on.resize(from + what.len(), 0.0);
    }
    on[from..].iter_mut().zip(what).for_each(|(a, b)| *a += b * strong);
}
pub fn all(parts: &[(f32, f32, Wave)]) -> Wave {
    let mut out = Wave::new();
    parts.iter().for_each(|(at, strong, wave)| lay(&mut out, wave, *at, *strong));
    out
}

/// A stone room round it: four echoes that feed themselves, two that blur. `tail` seconds longer.
pub fn room(wave: &[f32], rate: u32, wet: f32, tail: f32) -> Wave {
    let k = rate as f32 / 44_100.0;
    let mut out = wave.to_vec();
    out.resize(wave.len() + (tail * rate as f32) as usize, 0.0);
    let mut echo = vec![0.0f32; out.len()];
    for (length, back) in [(1557.0, 0.84f32), (1617.0, 0.83), (1789.0, 0.81), (1931.0, 0.8)] {
        let mut line = vec![0.0f32; (length * k) as usize];
        let (mut at, mut dull) = (0, 0.0f32);
        for (e, x) in echo.iter_mut().zip(&out) {
            let heard = line[at];
            dull += (heard - dull) * 0.45;
            line[at] = x + dull * back;
            at = (at + 1) % line.len();
            *e += heard * 0.25;
        }
    }
    for length in [556.0, 225.0] {
        let mut line = vec![0.0f32; (length * k) as usize];
        let mut at = 0;
        for e in &mut echo {
            let heard = line[at];
            let into = *e + heard * 0.5;
            line[at] = into;
            *e = heard - into * 0.5;
            at = (at + 1) % line.len();
        }
    }
    out.iter_mut().zip(&echo).for_each(|(a, e)| *a += e * wet);
    out
}

/// Even loudness, soft top, no clicks at both ends.
pub fn finish(mut wave: Wave, peak: f32) -> Wave {
    let mean = wave.iter().sum::<f32>() / wave.len().max(1) as f32;
    let top = wave.iter().fold(0.0001f32, |a, s| a.max((s - mean).abs()));
    let n = wave.len();
    for (i, s) in wave.iter_mut().enumerate() {
        let edge = (i as f32 / 40.0).min((n - 1 - i) as f32 / 400.0).min(1.0);
        *s = ((*s - mean) / top * 1.35).tanh() / 0.874 * peak * edge;
    }
    wave
}

/// A WAV file with one channel of 16 bits.
pub fn wav(wave: &[f32], rate: u32) -> Vec<u8> {
    let size = wave.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + size).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&size.to_le_bytes());
    for s in wave {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    out
}
