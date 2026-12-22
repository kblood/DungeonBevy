//! Floors, walls, borders, marks, darkness, water, lava, light and glow.
//!
//! Owner: lane `terrain`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::World`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct TerrainPlugin;
impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
