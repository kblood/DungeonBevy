//! The player of the music: two layers whose loudness follows the game, and bells and strings laid over them by chance.

use crate::{Bank, Cue, blows, dsp::Chance, loudness, music::TONES, tape::Tape};
use bevy::{audio::Volume, prelude::*};
use ug_view::{Game, Mode, Options};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    Bed,
    Tension,
}

#[derive(Resource)]
pub(crate) struct Score {
    dice: Chance,
    begun: bool,
    /// 0 to 1.
    fight: f32,
    bed: f32,
    tension: f32,
    /// The next note, its place in [`TONES`], and how many are left of this phrase.
    next: f64,
    tone: usize,
    left: u32,
    plucked: bool,
}
impl Default for Score {
    fn default() -> Self {
        Score { dice: Chance::new(92), begun: false, fight: 0.0, bed: 0.0, tension: 0.0, next: 4.0, tone: 5, left: 0, plucked: false }
    }
}

pub(crate) fn conduct(
    mut commands: Commands,
    bank: Res<Bank>,
    mut score: ResMut<Score>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    time: Res<Time<Real>>,
    mut layers: Query<(&Layer, &mut AudioSink)>,
    mut tape: Option<ResMut<Tape>>,
) {
    let score = &mut *score;
    let (now, passed) = (time.elapsed_secs_f64(), time.delta_secs().min(0.1));
    if tape.is_some() {
        score.begun = true;
    } else if !score.begun
        && let (Some(bed), Some(tension)) = (bank.clip(Cue::Bed, &mut score.dice), bank.clip(Cue::Tension, &mut score.dice))
    {
        score.begun = true;
        for (layer, clip) in [(Layer::Bed, bed), (Layer::Tension, tension)] {
            commands.spawn((AudioPlayer::new(clip), PlaybackSettings::LOOP.with_volume(Volume::SILENT), layer));
        }
    }

    // A fight is felt at once and forgotten slowly.
    // The menu over a shared game stops no fight.
    let playing = *mode == Mode::Play || *mode == Mode::Paused && game.shared();
    let more = if playing { blows(&game) as f32 * 0.06 } else { 0.0 };
    score.fight = (score.fight + more - passed * if playing { 0.09 } else { 0.4 }).clamp(0.0, 1.0);
    let music = loudness(options.music);
    let want = match *mode {
        Mode::Paused => 0.45,
        _ => 1.0 - 0.35 * score.fight,
    };
    let ease = (passed * 1.2).min(1.0);
    score.bed += (want - score.bed) * ease;
    score.tension += ((score.fight * 1.6 - 0.25).clamp(0.0, 1.0) - score.tension) * ease;
    let loud = |layer: Layer| music * if layer == Layer::Bed { score.bed * 0.6 } else { score.tension * 0.68 };
    for (layer, mut sink) in &mut layers {
        sink.set_volume(Volume::Linear(loud(*layer)));
    }
    if let Some(tape) = &mut tape {
        for layer in [Layer::Bed, Layer::Tension] {
            tape.layer(layer, loud(layer), now, time.delta_secs_f64());
        }
    }

    // Short phrases that walk up and down the five tones, with long rests between.
    if now < score.next || !score.begun {
        return;
    }
    if score.left == 0 {
        score.left = 2 + score.dice.below(5) as u32;
        score.plucked = score.dice.unit() < 0.55;
        score.tone = score.dice.below(TONES.len());
    }
    let step = [-2isize, -1, -1, 1, 1, 2, 3][score.dice.below(7)];
    score.tone = score.tone.saturating_add_signed(step).min(TONES.len() - 1);
    score.left -= 1;
    let beat = if score.plucked { 0.5 } else { 1.0 };
    let gap = if score.left == 0 { score.dice.between(4.0, 9.0) } else { beat * [1.0, 1.0, 2.0, 1.5][score.dice.below(4)] };
    score.next = now + f64::from(gap);
    let cue = if score.plucked { Cue::Pluck } else { Cue::Bell };
    let loud = score.dice.between(0.1, 0.21) * music * (1.0 - 0.7 * score.tension);
    if loud > 0.004 {
        bank.sound(&mut commands, tape.as_deref_mut(), &mut score.dice, cue, loud, TONES[score.tone], None, now);
    }
}
