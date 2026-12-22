//! Camera, picking, the hand, tools, keys, looking through a creature.
//!
//! Owner: lane `control`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Control`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct ControlPlugin;
impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
