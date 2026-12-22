//! Furniture of rooms, core, gate, doors, traps, blueprints, gold, food.
//!
//! Owner: lane `props`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::World`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct PropsPlugin;
impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
