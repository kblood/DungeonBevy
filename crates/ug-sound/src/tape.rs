//! What a player would have heard, written down: `--smoke --tape` puts `tape.wav` (both ears) and `tape.csv` (what was begun when)
//! beside the pictures. No sound device is touched, so it can be measured on any computer, also where nobody may be disturbed.

use crate::{
    bank::{self, Cue},
    dsp::{Chance, RATE},
    score::Layer,
};
use bevy::prelude::*;
use std::{collections::HashMap, fmt::Write as _, path::PathBuf};

/// A clip and how many of its samples pass in one of the tape's.
type Clip = (Vec<f32>, f32);

#[derive(Resource)]
pub(crate) struct Tape {
    clips: HashMap<Cue, Vec<Clip>>,
    ears: Vec<[f32; 2]>,
    /// What is still heard, and until when.
    pub playing: Vec<(Cue, f64)>,
    log: String,
    out: PathBuf,
}

impl Tape {
    /// If this run is asked for one.
    pub fn wanted() -> Option<Tape> {
        let args: Vec<String> = std::env::args().collect();
        if !args.iter().any(|a| a == "--tape") {
            return None;
        }
        let out = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).map_or_else(|| "test-results".into(), PathBuf::from);
        let mut clips: HashMap<Cue, Vec<Clip>> = HashMap::new();
        bank::make_all(|cue, file| {
            let rate = u32::from_le_bytes([file[24], file[25], file[26], file[27]]);
            let wave = file[44..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_768.0).collect();
            clips.entry(cue).or_default().push((wave, rate as f32 / RATE as f32));
            true
        });
        Some(Tape { clips, ears: Vec::new(), playing: Vec::new(), log: "second,sound,loud,pan,at once\n".into(), out })
    }

    /// The same sums as the player's: rodio's for the place of a sound, with ears one to each side of it and the sound one in front.
    pub fn sound(&mut self, cue: Cue, dice: &mut Chance, loud: f32, speed: f32, pan: Option<f32>, now: f64) -> bool {
        let Some(takes) = self.clips.get(&cue) else { return false };
        let (wave, step) = &takes[dice.below(takes.len())];
        let step = step * speed.clamp(0.4, 2.5);
        let ears = pan.map_or([loud; 2], |pan| {
            let far = [(pan + 1.0).hypot(1.0), (pan - 1.0).hypot(1.0)];
            [0, 1].map(|n| loud * 2.2 * (((far[1 - n] - far[n]) / 2.0 + 1.0) / 4.0 + 0.5).min(1.0) * far[n].powi(-2).min(1.0))
        });
        let from = (now * f64::from(RATE)) as usize;
        let long = (wave.len() as f32 / step) as usize;
        if self.ears.len() < from + long {
            self.ears.resize(from + long, [0.0; 2]);
        }
        for i in 0..long {
            let s = wave[((i as f32 * step) as usize).min(wave.len() - 1)];
            self.ears[from + i][0] += s * ears[0];
            self.ears[from + i][1] += s * ears[1];
        }
        self.playing.retain(|p| p.1 > now);
        self.playing.push((cue, now + long as f64 / f64::from(RATE)));
        let _ = writeln!(self.log, "{now:.2},{cue:?},{loud:.3},{:.2},{}", pan.unwrap_or(0.0), self.playing.len());
        true
    }

    /// The part of a music layer between two frames.
    pub fn layer(&mut self, layer: Layer, loud: f32, now: f64, passed: f64) {
        let cue = if layer == Layer::Bed { Cue::Bed } else { Cue::Tension };
        let Some((wave, step)) = self.clips.get(&cue).and_then(|c| c.first()) else { return };
        let [from, to] = [now, now + passed].map(|t| (t * f64::from(RATE)) as usize);
        if self.ears.len() < to {
            self.ears.resize(to, [0.0; 2]);
        }
        for i in from..to {
            let s = wave[(i as f64 * f64::from(*step)) as usize % wave.len()] * loud;
            self.ears[i][0] += s;
            self.ears[i][1] += s;
        }
    }
}

/// When the program ends. Louder than full is cut off, as the device does; the log says how much of it there was.
pub(crate) fn keep(mut exits: MessageReader<AppExit>, tape: Res<Tape>) {
    if exits.read().next().is_none() {
        return;
    }
    let size = tape.ears.len() as u32 * 4;
    let mut file = b"RIFF".to_vec();
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    file.extend(RATE.to_le_bytes());
    file.extend((RATE * 4).to_le_bytes());
    file.extend(b"\x04\0\x10\0data");
    file.extend(size.to_le_bytes());
    file.extend(tape.ears.iter().flatten().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()));
    let over = tape.ears.iter().filter(|e| e[0].abs().max(e[1].abs()) > 1.0).count();
    let most = tape.ears.iter().flatten().fold(0.0f32, |a, s| a.max(s.abs()));
    println!("tape: {:.1} s, highest {most:.2}, {over} samples too loud", tape.ears.len() as f32 / RATE as f32);
    let _ = std::fs::write(tape.out.join("tape.wav"), file);
    let _ = std::fs::write(tape.out.join("tape.csv"), &tape.log);
}
