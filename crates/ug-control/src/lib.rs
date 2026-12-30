//! Camera, picking, the hand, tools, keys, looking through a creature.
//!
//! Owner: lane `control`. Its task and docs/PLAN.md say the rest. Systems go into `Update`, in `Show::Control`.
//!
//! Keys: WASD or arrows, edges and middle mouse button move; Ctrl + middle button and Q, E turn; wheel zooms to the mouse; Shift is
//! faster. Page up and down zoom, too. F1 rooms, F2 spells, F3 devices, digits choose from the group of the tool in hand
//! ([`choice`], [`key_name`]); X sell, F flag (again: take it down), P possess whom the mouse is on. Space halts time, + and - change
//! it. Tab the town's map, H home, G last alarm. F5 save, F9 load, F11 full screen, Esc lays the tool down, then the menu.

#![forbid(unsafe_code)]

mod banner;
mod camera;
mod eyes;
mod keys;
mod lantern;
mod marks;
mod outlines;
mod pick;
mod plans;
mod point;
mod say;
mod signs;
mod tools;

pub use keys::{Group, choice, group_of, key_name};

use bevy::{
    ecs::system::SystemParam,
    input::{
        keyboard::Key,
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowMode},
};
use ug_contract::{CreatureId, Tile};
use ug_view::{Beside, Game, Mode, Mouse, Options, Pointer, Screen, Show, Tool, TownView};

pub struct ControlPlugin;
impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Live>()
            .init_resource::<Beside>()
            .init_resource::<camera::View>()
            .init_resource::<tools::Drag>()
            .init_resource::<plans::Plans>()
            .add_systems(Startup, (lantern::hang, marks::prepare, plans::unroll, banner::sew))
            .add_systems(
                Update,
                (
                    begin,
                    keys::keys,
                    eyes::steer,
                    camera::camera,
                    point::point,
                    point::share,
                    tools::tools,
                    plans::fulfil,
                    say::say,
                    marks::marks,
                    marks::ring,
                    plans::show,
                    lantern::swing,
                    banner::wave,
                    window,
                )
                    .chain()
                    .in_set(Show::Control),
            );
    }
}

/// Whether the player may act in this frame. False in the first frame after a menu, whose keys and clicks are not meant for the world.
#[derive(Resource, Default)]
pub(crate) struct Live {
    pub on: bool,
    /// The first frame of another game.
    pub new: bool,
    round: u32,
    last: Mode,
}

#[derive(SystemParam)]
pub(crate) struct Input<'w> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub signs: Res<'w, ButtonInput<Key>>,
    pub buttons: Res<'w, ButtonInput<MouseButton>>,
    pub motion: Res<'w, AccumulatedMouseMotion>,
    pub scroll: Res<'w, AccumulatedMouseScroll>,
    pub mouse: Res<'w, Mouse>,
}
impl Input<'_> {
    pub fn shift(&self) -> bool {
        self.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    }
    pub fn ctrl(&self) -> bool {
        self.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
    }
    pub fn any(&self, keys: [KeyCode; 2]) -> bool {
        self.keys.any_pressed(keys)
    }
}

/// The creature I look through, while it is there.
pub(crate) fn eyes_of(game: &Game) -> Option<CreatureId> {
    game.eyes()
}
/// Looks like a block to the player: he does not learn from the mouse what is dug in the dark.
pub(crate) fn solid(game: &Game, t: Tile) -> bool {
    !(game.sees(t) && game.map()[t].ground.open())
}

fn begin(
    game: Res<Game>,
    mode: Res<Mode>,
    mut live: ResMut<Live>,
    mut tool: ResMut<Tool>,
    mut town: ResMut<TownView>,
    mut pointer: ResMut<Pointer>,
    mut drag: ResMut<tools::Drag>,
) {
    live.new = live.round != game.round;
    if live.new {
        live.round = game.round;
        *tool = Tool::Hand;
        town.0 = false;
        *pointer = Pointer { on_panel: pointer.on_panel, ..default() };
        *drag = tools::Drag::default();
    }
    live.on = *mode == Mode::Play && live.last == Mode::Play && !live.new;
    live.last = *mode;
}

/// Full screen, and the mouse caught while one looks through a creature.
fn window(
    game: Res<Game>,
    mode: Res<Mode>,
    screen: Res<Screen>,
    keys: Res<ButtonInput<KeyCode>>,
    mut options: ResMut<Options>,
    window: Option<Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>>,
) {
    let Some(window) = window else { return };
    if screen.automatic {
        return;
    }
    let (mut window, mut cursor) = window.into_inner();
    if keys.just_pressed(KeyCode::F11) {
        options.full_screen = !options.full_screen;
    }
    let full = window.mode != WindowMode::Windowed;
    if options.is_changed() && full != options.full_screen {
        window.mode = if options.full_screen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    let catch = *mode == Mode::Play && eyes_of(&game).is_some();
    let grab = if catch { CursorGrabMode::Locked } else { CursorGrabMode::None };
    if cursor.grab_mode != grab {
        cursor.grab_mode = grab;
        cursor.visible = !catch;
    }
}
