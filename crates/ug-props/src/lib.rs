//! Furniture of rooms, core, gate, doors, traps, blueprints, gold, food.
//!
//! `kit` and the model files make shapes, `layout`, `small` and `things` say what stands where, `stage` draws it, `motion` moves it.
//! Owner: lane `props`.

#![forbid(unsafe_code)]

mod comfort;
mod cosy;
mod floors;
mod gear;
mod gold;
mod grim;
mod heart;
mod item;
mod kit;
mod layout;
mod learned;
mod marvels;
mod models;
mod motion;
mod plenty;
mod small;
mod stage;
mod stern;
mod things;
mod yard;

/// For the film, which sets up scenes of its own with our furniture.
pub use kit::Parts;
pub use models::Model;

use bevy::prelude::*;
use ug_view::Show;

pub struct PropsPlugin;
impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<stage::Stage>()
            .add_systems(Update, (stage::dress, (motion::stir, motion::throb, motion::doors, motion::traps)).chain().in_set(Show::World));
    }
}
