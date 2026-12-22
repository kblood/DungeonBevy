//! Start screen, levels, options, saves, result.
//!
//! Owner: lane `menu`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Panels and Show::Hud`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
