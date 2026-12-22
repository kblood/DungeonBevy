//! Floors, walls, borders, marks, darkness, water, lava, light and glow; and the map as the town believes it to be.
//!
//! Owner: lane `terrain`. `look`, `lattice`, `bits`, `masonry`, `floor`, `liquid`, `build`, `town` and `grain` know no engine:
//! they turn a window of the map into shapes. `chunks`, `paint`, `light` and `mood` bring them to the screen.

#![forbid(unsafe_code)]

mod bits;
mod build;
mod chunks;
mod floor;
mod grain;
mod lattice;
mod light;
mod liquid;
mod look;
mod masonry;
mod mood;
mod paint;
mod town;

/// The numbers of the engine-free modules.
mod vec {
    pub use bevy::math::{Quat, Vec2, Vec3};
    pub use ug_view::{TILE, WALL};
}

use bevy::prelude::*;
use ug_view::Show;

/// The colour of a keeper in all that terrain draws, linear RGBA; for those who want to match it.
pub use look::owner_ink;

pub struct TerrainPlugin;
impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<chunks::Drawn>()
            .init_resource::<chunks::Sheet>()
            .insert_resource(mood::fill())
            .add_systems(Startup, (paint::mix_paints, light::hang, mood::moon))
            .add_systems(Update, (chunks::draw, chunks::town_map, paint::flow, paint::burn, mood::dress, mood::sky, mood::haze).chain().in_set(Show::World))
            .add_systems(Update, (light::beat, light::lend, light::shine, light::lantern).chain().in_set(Show::World));
    }
}
