//! Writes every sound of the game as a WAV file, to be measured or heard: `listen <folder>`. Needs neither Bevy nor a sound device:
//! `rustc --edition 2024 -O crates/ug-sound/examples/listen.rs`.
#![allow(dead_code)]

#[path = "../src/bank.rs"]
mod bank;
#[path = "../src/dsp.rs"]
mod dsp;
#[path = "../src/effects.rs"]
mod effects;
#[path = "../src/music.rs"]
mod music;
#[path = "../src/voices.rs"]
mod voices;

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "test-results/sounds".into());
    std::fs::create_dir_all(&folder).expect("a folder to write to");
    let mut takes = std::collections::HashMap::new();
    let begun = std::time::Instant::now();
    bank::make_all(|cue, file| {
        let nr = takes.entry(cue).or_insert(0);
        *nr += 1;
        let name = format!("{cue:?}").replace(['(', ')'], "-");
        std::fs::write(format!("{folder}/{}-{nr}.wav", name.trim_end_matches('-')), file).is_ok()
    });
    println!("{} sounds in {:.1} s", takes.values().sum::<i32>(), begun.elapsed().as_secs_f32());
}
