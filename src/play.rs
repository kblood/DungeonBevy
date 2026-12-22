//! Plays without a window and takes pictures, for the farm: a fixed 30 frames a second of game time, as fast as the card draws.
//!
//! Owner: lane `match`.

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use std::{path::PathBuf, time::Duration};
use ug_view::{Game, Screen, Show, StartGame};

pub struct PlayPlugin {
    pub start: StartGame,
    pub out: PathBuf,
    /// Game time in all, and between two pictures.
    pub seconds: f32,
    pub every: f32,
}
#[derive(Resource)]
struct Run {
    start: StartGame,
    out: PathBuf,
    seconds: f32,
    every: f32,
    frames: u32,
    taken: u32,
}
const FRAMES: f32 = 30.0;
/// Frames for loading models before the game starts, and for the last pictures to be written.
const LOAD: u32 = 90;
const LAST: u32 = 30;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        let _ = std::fs::create_dir_all(&self.out);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / FRAMES)))
            .insert_resource(Run {
                start: self.start.clone(),
                out: self.out.clone(),
                seconds: self.seconds,
                every: self.every.max(0.2),
                frames: 0,
                taken: 0,
            })
            .add_systems(Update, run.before(Show::Sim));
    }
}

fn run(
    mut run: ResMut<Run>,
    mut commands: Commands,
    screen: Res<Screen>,
    game: Res<Game>,
    mut start: MessageWriter<StartGame>,
    mut exit: MessageWriter<AppExit>,
) {
    run.frames += 1;
    if run.frames < LOAD {
        // Drawing nothing yet: give the loader threads some real time.
        std::thread::sleep(Duration::from_millis(15));
    }
    if run.frames == LOAD {
        start.write(run.start.clone());
    }
    let since = run.frames.saturating_sub(LOAD);
    let due = since as f32 / FRAMES >= (run.taken + 1) as f32 * run.every;
    let over = since as f32 / FRAMES > run.seconds;
    if due
        && !over
        && let Some(image) = &screen.image
    {
        run.taken += 1;
        let file = run.out.join(format!("{:02}.png", run.taken));
        commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(file));
    }
    if since as f32 > run.seconds * FRAMES + LAST as f32 {
        let report = serde_json::json!({
            "schema": "dungeon-bevy.smoke.v1", "pass": run.taken > 0, "pictures": run.taken, "tick": game.sim.tick,
            "creatures": game.sim.creatures.len(), "wave": game.sim.town.wave, "level": game.level,
        });
        let written = std::fs::write(run.out.join("smoke.json"), format!("{report:#}")).is_ok();
        println!("{report:#}");
        exit.write(if written && run.taken > 0 { AppExit::Success } else { AppExit::error() });
    }
}
