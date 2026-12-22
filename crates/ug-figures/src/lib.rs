//! Creatures and heroes: models, clips, health bars, signs.
//!
//! Owner: lane `figures`.
//! Pure: `choice` (which clip), `sight` (who is seen), `marks` (rings on the floor), `signs` (what hangs over a head), `states`
//! (flames, ice and the like), `models_by_hand` (stand-in and stage). With the engine: `cast` (loading), `fewer` (three meshes a model), `actor` (one model that
//! moves), `people` (creatures of the simulation), `drawn` (one mesh each for rings and signs), `title` (parade of the start screen).

#![forbid(unsafe_code)]

mod actor;
mod cast;
mod choice;
mod drawn;
mod fewer;
mod marks;
mod models_by_hand;
mod people;
mod sight;
mod signs;
mod states;
mod title;

use bevy::prelude::*;
use ug_view::{Mode, Show};

pub struct FiguresPlugin;
impl Plugin for FiguresPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<people::Seen>()
            .add_systems(Startup, (cast::load, actor::skins, drawn::sheets))
            .add_observer(actor::ready)
            // The camera is moved in `Control`, so the start screen has to say before it where it looks.
            .add_systems(Update, title::camera.after(Show::Sim).before(Show::Control).run_if(on_title))
            .add_systems(
                Update,
                (
                    cast::arrive,
                    title::stage,
                    title::parade,
                    people::census,
                    people::follow,
                    actor::play,
                    actor::wear,
                    people::sink,
                    drawn::draw,
                )
                    .chain()
                    .in_set(Show::World),
            );
    }
}

fn on_title(mode: Res<Mode>) -> bool {
    *mode == Mode::Title
}
