//! `--rounds <n>`: starts game after game, saves, loads, resizes, pauses, changes the speed and goes back to the start screen, and
//! counts what is left behind each time. Fails when something piles up. No pictures.

use bevy::{prelude::*, time::TimeUpdateStrategy};
use std::{path::PathBuf, time::Duration};
use ug_view::{Folder, Game, LoadGame, Mode, Options, QuitToTitle, SaveGame, Screen, StartGame, TownView};

pub struct RoundsPlugin {
    pub rounds: u32,
    pub out: PathBuf,
}
#[derive(Resource)]
struct Rounds {
    all: u32,
    round: u32,
    frame: u32,
    /// At the end of each round, on the start screen: entities, meshes, images, materials.
    left: Vec<[usize; 4]>,
    lines: Vec<String>,
}
/// Frames of waiting for the models before the first round.
const LOAD: u32 = 200;
const LEVELS: [&str; 4] = ["meadow", "neighbours", "arena", "showcase"];
const SPEEDS: [u32; 5] = [50, 100, 200, 300, 0];

impl Plugin for RoundsPlugin {
    fn build(&self, app: &mut App) {
        let _ = std::fs::create_dir_all(&self.out);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0)))
            .insert_resource(Folder(Some(self.out.join("saves"))))
            .insert_resource(Rounds { all: self.rounds.max(3), round: 0, frame: 0, left: Vec::new(), lines: Vec::new() })
            .add_systems(PreUpdate, go);
        crate::play::small_picture(app);
        crate::times::guard(150);
    }
}

fn go(world: &mut World) {
    let (round, frame) = {
        let mut r = world.resource_mut::<Rounds>();
        r.frame += 1;
        (r.round, r.frame)
    };
    if round == 0 && frame < LOAD {
        std::thread::sleep(Duration::from_millis(20));
        return;
    }
    let frame = if round == 0 { frame - LOAD } else { frame };
    let nr = round as usize;
    // Drawing is slow without a card, and not what is tried here.
    let draws = frame.is_multiple_of(33);
    for mut camera in world.query::<&mut Camera>().iter_mut(world) {
        camera.is_active = draws;
    }
    match frame {
        1 => {
            world.write_message(StartGame { level: LEVELS[nr % 4].into(), seed: u64::from(round) + 1 });
        }
        10 => world.resource_mut::<Game>().speed = SPEEDS[nr % 5],
        // Into another game without going back first.
        25 => {
            world.write_message(StartGame { level: LEVELS[(nr + 1) % 4].into(), seed: u64::from(round) + 50 });
        }
        40 => world.resource_mut::<Screen>().size = [UVec2::new(1280, 720), UVec2::new(1920, 1080), UVec2::new(800, 600)][nr % 3],
        45 => {
            world.write_message(SaveGame(1));
        }
        50 => world.resource_mut::<Game>().speed = SPEEDS[(nr + 2) % 5],
        60 => *world.resource_mut::<Mode>() = Mode::Paused,
        65 => {
            world.write_message(LoadGame(1));
        }
        70 => world.resource_mut::<TownView>().0 = true,
        75 => world.resource_mut::<TownView>().0 = false,
        80 => world.resource_mut::<Options>().quality = (round % 3) as u8,
        95 => {
            println!("ROUNDS {round} runs");
            let line = format!("round {round}: {} in the game", say(count(world)));
            let game = world.resource::<Game>();
            let line = format!("{line}; {} at tick {}, {} creatures", game.level, game.sim.tick, game.sim.creatures.len());
            world.resource_mut::<Rounds>().lines.push(line);
            // Half of them leave from the menu over the game, the others at once.
            if round.is_multiple_of(2) {
                *world.resource_mut::<Mode>() = Mode::Paused;
            }
        }
        98 => {
            world.write_message(QuitToTitle);
        }
        // The start screen has its own figures; they need a moment.
        130 => {
            let left = count(world);
            let mut r = world.resource_mut::<Rounds>();
            r.left.push(left);
            r.lines.push(format!("round {round}: {} on the start screen", say(left)));
            (r.round, r.frame) = (round + 1, 0);
            if r.round == r.all {
                // The first rounds make what stays for good: models of props, sizes of boards.
                let (early, late) = (r.left[r.left.len() / 2], left);
                let grown: Vec<usize> = early.iter().zip(late).map(|(a, b)| b.saturating_sub(*a)).collect();
                for line in &r.lines {
                    println!("ROUNDS {line}");
                }
                let good = grown[0] <= 8 && grown[2] <= 2 && grown[3] <= 2;
                println!("ROUNDS grown since the middle: {grown:?}: {}", if good { "nothing piles up" } else { "BROKEN: it piles up" });
                world.write_message(if good { AppExit::Success } else { AppExit::error() });
            }
        }
        _ => {}
    }
}
fn count(world: &World) -> [usize; 4] {
    [
        world.entities().count_spawned() as usize,
        world.resource::<Assets<Mesh>>().len(),
        world.resource::<Assets<Image>>().len(),
        world.resource::<Assets<StandardMaterial>>().len(),
    ]
}
fn say([entities, meshes, images, materials]: [usize; 4]) -> String {
    format!("{entities} entities, {meshes} meshes, {images} images, {materials} materials")
}
