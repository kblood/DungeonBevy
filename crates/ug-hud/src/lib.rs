//! Panels, minimap, messages, tooltips.
//!
//! Owner: lane `hud`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Panels and Show::Hud`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct HudPlugin;
impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
