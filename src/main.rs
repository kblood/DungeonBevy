#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Without arguments it opens a window with the start screen. `--level <key> [--seed <n>]` goes straight into a game.
//! `--smoke [--level <key>] [--seconds <n>] [--every <n>] [--size <w>x<h>] [--out <dir>]` plays without a window or sound and writes
//! pictures and `smoke.json`; with `--times` it draws tiny pictures nobody sees and says what each system costs; `--rounds <n>` begins,
//! saves, loads and leaves so many games and looks whether anything is left behind.
//! `--host [port] [--land <key>] [--people <n>] [--computers <n>] [--seed <n>]` opens a shared game, `--join <address>` goes to one, both
//! with `--name <name>` (default "Keeper"). `--helpers <n>` opens seats for second persons beside the host's chair, `--sides 0,0,1,1` puts the
//! chairs on sides, `--goal <n>` plays one side together against
//! the town through `n` waves, and `--load <file>` with `--host` goes on with a saved shared game. With `--smoke` a shared game runs
//! in real time and ends after `--seconds` of the game.

use bevy::{app::ScheduleRunnerPlugin, prelude::*, window::ExitCondition, window::WindowResolution, winit::WinitPlugin};
use dungeon_bevy::{TITLE, add_game, engine, find_assets, play, rounds};
use std::{path::PathBuf, process::ExitCode, time::Duration};
use ug_view::{Folder, Gather, Screen, StartGame};

#[cfg(windows)]
mod face;

/// What the flags ask for, sent once the menu has had frames to listen.
#[derive(Resource)]
struct Opening(Option<Gather>);
/// Frames before the message goes out.
const OPEN_AT: u32 = 60;

fn open(mut opening: ResMut<Opening>, mut frames: Local<u32>, mut to: MessageWriter<Gather>) {
    *frames += 1;
    if *frames == OPEN_AT
        && let Some(gather) = opening.0.take()
    {
        to.write(gather);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: f32| value(name).and_then(|s| s.parse().ok()).unwrap_or(otherwise);
    let smoke = args.iter().any(|a| a == "--smoke");
    let assets = match find_assets() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("{TITLE}: {e}");
            return ExitCode::from(2);
        }
    };
    let size = value("--size")
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some(UVec2::new(w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or(if smoke { UVec2::new(1920, 1080) } else { UVec2::new(1600, 900) });
    let start = StartGame { level: value("--level").cloned().unwrap_or_else(|| "meadow".into()), seed: number("--seed", 1.0) as u64 };
    let name = value("--name").cloned().unwrap_or_else(|| "Keeper".into());
    let opening = if let Some(address) = value("--join") {
        Some(Gather::Join { address: address.clone(), name, ready: true })
    } else if args.iter().any(|a| a == "--host") {
        Some(Gather::Host {
            port: value("--host").and_then(|v| v.parse().ok()).unwrap_or(ug_view::net::PORT),
            land: value("--land").cloned().unwrap_or_else(|| "duel".into()),
            seed: number("--seed", 1.0) as u64,
            name,
            computers: number("--computers", 0.0) as u8,
            helpers: number("--helpers", 0.0) as u8,
            begin: Some(number("--people", 2.0) as u8),
            sides: value("--sides").map(|s| s.split(',').filter_map(|p| p.trim().parse().ok()).collect()).unwrap_or_default(),
            goal: number("--goal", 0.0) as u16,
            load: value("--load").map(|file| (PathBuf::from(file), Vec::new())),
        })
    } else {
        None
    };

    let mut app = App::new();
    app.insert_resource(Screen { size, automatic: smoke, image: None }).insert_resource(Opening(opening));
    app.add_systems(Update, open);
    if smoke {
        app.add_plugins((
            engine(&assets)
                .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
                .disable::<WinitPlugin>(),
            ScheduleRunnerPlugin::run_loop(Duration::ZERO),
        ));
    } else {
        let window =
            Window { title: TITLE.into(), resolution: WindowResolution::new(size.x, size.y).with_scale_factor_override(1.0), ..default() };
        app.add_plugins(engine(&assets).set(WindowPlugin { primary_window: Some(window), ..default() }));
        let home = std::env::var_os("LOCALAPPDATA").or(std::env::var_os("XDG_DATA_HOME")).or(std::env::var_os("HOME"));
        #[cfg(windows)]
        app.add_systems(Update, face::face);
        app.insert_resource(Folder(home.map(|h| PathBuf::from(h).join("DungeonBevy"))));
    }
    add_game(&mut app, &assets);
    let out = value("--out").map_or_else(|| PathBuf::from("test-results/smoke"), PathBuf::from);
    if smoke && value("--rounds").is_some() {
        app.add_plugins(rounds::RoundsPlugin { rounds: number("--rounds", 10.0) as u32, out });
    } else if smoke {
        app.add_plugins(play::PlayPlugin {
            start,
            out,
            seconds: number("--seconds", 40.0),
            every: number("--every", 5.0),
        });
    } else if value("--level").is_some() {
        app.add_systems(PostStartup, move |mut to: MessageWriter<StartGame>| {
            to.write(start.clone());
        });
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
