//! Sounds and music. Opens the device only when this run may be heard.
//!
//! Owner: lane `sound`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Sound`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct SoundPlugin;
impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
