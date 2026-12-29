//! The program's parts: one line for each picture crate. The coordinator owns this file.

pub mod hands;
pub mod play;
pub mod rounds;
pub mod sprites;
pub mod times;

use bevy::{app::PluginGroupBuilder, audio::AudioPlugin, audio::AudioSource, prelude::*};
use std::path::{Path, PathBuf};

pub const TITLE: &str = "Let One Go";

/// Version and source. Tables only take guests who have the same.
pub const PROGRAM: &str = concat!(env!("CARGO_PKG_VERSION"), " ", env!("UG_SOURCE"));

/// Next to the program, in the source tree, or in the working folder.
pub fn find_assets() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("assets")));
    let tree = std::env::var_os("CARGO_MANIFEST_DIR").map(|p| PathBuf::from(p).join("assets"));
    let here = std::env::current_dir().ok().map(|p| p.join("assets"));
    [exe, tree, here]
        .into_iter()
        .flatten()
        .find(|p| p.join("creatures").is_dir())
        .ok_or("cannot find the assets folder next to the program".into())
}

pub fn engine(assets: &Path) -> PluginGroupBuilder {
    DefaultPlugins
        .set(AssetPlugin { file_path: assets.to_string_lossy().into_owned(), ..default() })
        // Bevy's own opens the sound device at once; ug-sound adds it when this run may be heard.
        .disable::<AudioPlugin>()
}

/// The game itself, after Bevy's plugins and the resource `ug_view::Screen`.
pub fn add_game(app: &mut App, assets: &Path) {
    sprites::mend(app);
    app.insert_resource(ClearColor(Color::BLACK)).insert_resource(ug_view::Game::new(assets)).insert_resource(ug_view::Program(PROGRAM));
    times::add(app, ug_view::ViewPlugin);
    times::add(app, ug_terrain::TerrainPlugin);
    times::add(app, ug_props::PropsPlugin);
    times::add(app, ug_figures::FiguresPlugin);
    times::add(app, ug_effects::EffectsPlugin);
    times::add(app, ug_control::ControlPlugin);
    times::add(app, ug_hud::HudPlugin);
    times::add(app, ug_menu::MenuPlugin);
    times::add(app, ug_sound::SoundPlugin);
    times::add(app, ug_intro::IntroPlugin);
    if !app.is_plugin_added::<AudioPlugin>() {
        app.init_asset::<AudioSource>();
    }
}
