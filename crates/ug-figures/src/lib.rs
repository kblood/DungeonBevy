//! Creatures and heroes: models, clips, health bars, signs.
//!
//! Owner: lane `figures`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::World`.

#![forbid(unsafe_code)]

use bevy::prelude::*;

pub struct FiguresPlugin;
impl Plugin for FiguresPlugin {
    fn build(&self, app: &mut App) {
        let _ = app;
    }
}
