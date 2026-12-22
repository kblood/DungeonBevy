//! Shots, breath, rays, bursts, dust, blood-free hits, spells.
//!
//! Owner: lane `effects`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Effects`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct EffectsPlugin;
impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
