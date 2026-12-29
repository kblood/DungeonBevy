//! Panels, minimap, tooltips, messages.
//!
//! The boards themselves are drawn by `ug_canvas::panels`, which knows neither the engine nor the game. Here: `make` fills them with
//! what the game says, `panes` turns them into sprites and lays them out, `log` keeps messages, `chart` draws the map, `clicks` says
//! what a button does. A board is drawn again only when what it shows has changed.
//!
//! Owner: lane `hud`. Keys here: F4 creatures, F6 cells; all others belong to `ug-control`.

#![forbid(unsafe_code)]

mod chart;
mod clicks;
mod desk;
mod log;
mod make;
mod players;
mod panes;

use bevy::prelude::*;
use ug_view::Show;

pub struct HudPlugin;
impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<desk::Desk>()
            .init_resource::<panes::Panes>()
            .add_systems(Startup, panes::hang)
            .add_systems(Update, clicks::hands.in_set(Show::Panels))
            .add_systems(Update, desk::show.in_set(Show::Hud));
    }
}
