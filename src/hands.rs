//! A scripted person's hands, for automatic runs: `--hands "2 key F1; 3 tile 24 20; 3.1 down; 3.6 tile 27 23; 3.9 up; 5 shot den"`.
//! Mouse and keys go in where Bevy puts the real ones, so everything after that is what a player meets.
//!
//! Each step is a second of game time (counted from the start of the run, or `+1` after the step before) and what is done:
//! `key F1` pressed and let go (names as in Bevy's KeyCode), `hold KeyW`, `free KeyW`;
//! `at 640 360` the mouse on a dot of the picture, `tile 24 20` on a tile's floor, `top 24 20` on the top of its block,
//! `creature goblin` on the nearest of that kind to the middle (or `mine`, `worker`, `hero`, `captive`), `room den` on the middle of my
//! largest one, `core`; `go` moves the camera to where the mouse is, as a click on the map does; `down`, `up`, `click`, and `right` for the right button;
//! `wheel -3`; `shot <name>` takes a picture.
//! The camera is left to the player as soon as there is a script.

use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use std::{collections::VecDeque, path::PathBuf};
use ug_contract::{Creature, Driver, HEROES, Tile};
use ug_view::{Eye, Game, LookAt, Mouse, Screen, middle, place};

#[derive(Clone, Debug, PartialEq)]
enum Deed {
    Key(KeyCode, ButtonState),
    Button(MouseButton, ButtonState),
    Dot(Vec2),
    Floor(Tile),
    Top(Tile),
    Creature(String),
    Core,
    Room(String),
    Go,
    Wheel(f32),
    Shot(String),
}

#[derive(Resource)]
pub struct Hands {
    steps: VecDeque<(f32, Deed)>,
    clock: f32,
    out: PathBuf,
    /// Where the mouse stays: a place in the world moves over the picture when the camera does.
    on: Option<Deed>,
    pub shots: Vec<String>,
    /// So many frames more are drawn for a picture just asked for.
    draws: u32,
    /// The game has been loaded: from now on the seconds count.
    pub go: bool,
}

impl Hands {
    pub fn new(script: &str, out: PathBuf) -> Self {
        let mut steps: Vec<(f32, Deed)> = Vec::new();
        for step in script.split([';', '\n']).map(str::trim).filter(|s| !s.is_empty()) {
            let before = steps.last().map_or(0.0, |s| s.0);
            if read(step, before).map(|new| steps.extend(new)).is_none() {
                eprintln!("--hands: don't understand {step:?}");
            }
        }
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self { steps: steps.into(), clock: 0.0, out, on: None, shots: Vec::new(), draws: 0, go: false }
    }
    /// Seconds until the next step, so that long frames may be used till then.
    pub fn next(&self) -> Option<f32> {
        if self.draws > 0 { Some(0.0) } else { self.steps.front().map(|s| s.0 - self.clock) }
    }
}

fn read(step: &str, before: f32) -> Option<Vec<(f32, Deed)>> {
    use ButtonState::{Pressed, Released};
    let words: Vec<&str> = step.split_whitespace().collect();
    let at = match words.first()?.strip_prefix('+') {
        Some(more) => before + more.parse::<f32>().ok()?,
        None => words[0].parse().ok()?,
    };
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
    let tile = || Some(Tile::new(number(2)? as u8, number(3)? as u8));
    let press = |b: MouseButton| vec![(at, Deed::Button(b, Pressed)), (at + 0.12, Deed::Button(b, Released))];
    Some(match *words.get(1)? {
        "key" => {
            let key = code(words.get(2)?)?;
            vec![(at, Deed::Key(key, Pressed)), (at + 0.12, Deed::Key(key, Released))]
        }
        "hold" => vec![(at, Deed::Key(code(words.get(2)?)?, Pressed))],
        "free" => vec![(at, Deed::Key(code(words.get(2)?)?, Released))],
        "at" => vec![(at, Deed::Dot(Vec2::new(number(2)?, number(3)?)))],
        "tile" => vec![(at, Deed::Floor(tile()?))],
        "top" => vec![(at, Deed::Top(tile()?))],
        "creature" => vec![(at, Deed::Creature((*words.get(2)?).to_owned()))],
        "core" => vec![(at, Deed::Core)],
        "room" => vec![(at, Deed::Room((*words.get(2)?).to_owned()))],
        "go" => vec![(at, Deed::Go)],
        "down" => vec![(at, Deed::Button(MouseButton::Left, Pressed))],
        "up" => vec![(at, Deed::Button(MouseButton::Left, Released))],
        "click" => press(MouseButton::Left),
        "right" => press(MouseButton::Right),
        "wheel" => vec![(at, Deed::Wheel(number(2)?))],
        "shot" => vec![(at, Deed::Shot((*words.get(2)?).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect()))],
        _ => return None,
    })
}

fn code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const KEYS: [KeyCode; 72] = [
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        F1,
        F2,
        F3,
        F4,
        F5,
        F6,
        F7,
        F8,
        F9,
        F10,
        F11,
        F12,
        Escape,
        Space,
        Tab,
        Enter,
        Backspace,
        Delete,
        Home,
        End,
        PageUp,
        PageDown,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ShiftLeft,
        ShiftRight,
        ControlLeft,
        ControlRight,
        AltLeft,
        Minus,
        Equal,
        Comma,
        Period,
        NumpadAdd,
    ];
    KEYS.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(name) || format!("{k:?}").trim_start_matches("Key") == name)
}

/// What the key means on a keyboard with English letters.
fn sign(key: KeyCode, down_shift: bool) -> Key {
    let name = format!("{key:?}");
    if let Some(letter) = name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit")) {
        return Key::Character(if down_shift { letter.into() } else { letter.to_lowercase().into() });
    }
    match key {
        KeyCode::Escape => Key::Escape,
        KeyCode::Enter => Key::Enter,
        KeyCode::Space => Key::Space,
        KeyCode::Tab => Key::Tab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::ArrowUp => Key::ArrowUp,
        KeyCode::ArrowDown => Key::ArrowDown,
        KeyCode::ArrowLeft => Key::ArrowLeft,
        KeyCode::ArrowRight => Key::ArrowRight,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Key::Shift,
        KeyCode::ControlLeft | KeyCode::ControlRight => Key::Control,
        KeyCode::Minus => Key::Character("-".into()),
        KeyCode::Equal | KeyCode::NumpadAdd => Key::Character("+".into()),
        _ => Key::Unidentified(NativeKey::Unidentified),
    }
}

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, work.before(InputSystems).run_if(resource_exists::<Hands>));
        app.add_systems(PostUpdate, point.run_if(resource_exists::<Hands>));
    }
}

fn work(
    mut hands: ResMut<Hands>,
    time: Res<Time>,
    screen: Res<Screen>,
    held: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut keys: MessageWriter<KeyboardInput>,
    mut buttons: MessageWriter<MouseButtonInput>,
    mut wheel: MessageWriter<MouseWheel>,
    game: Res<Game>,
    eye: Query<&Transform, With<Eye>>,
    mut look: MessageWriter<LookAt>,
) {
    // Nobody looks at it: there is no window in these runs.
    let window = Entity::PLACEHOLDER;
    let hands = &mut *hands;
    if !hands.go {
        return;
    }
    hands.clock += time.delta_secs();
    hands.draws = hands.draws.saturating_sub(1);
    // The mouse arrives in one frame and presses in a later one, as with a person.
    let mut moved = false;
    while hands.steps.front().is_some_and(|s| s.0 <= hands.clock) {
        if moved && matches!(hands.steps.front(), Some((_, Deed::Button(..)))) {
            break;
        }
        let Some((_, deed)) = hands.steps.pop_front() else { break };
        match deed {
            Deed::Key(key_code, state) => {
                let shift = held.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
                let logical_key = sign(key_code, shift);
                let text = match &logical_key {
                    Key::Character(c) if state == ButtonState::Pressed => Some(c.clone()),
                    _ => None,
                };
                keys.write(KeyboardInput { key_code, logical_key, state, text, repeat: false, window });
            }
            Deed::Button(button, state) => {
                buttons.write(MouseButtonInput { button, state, window });
            }
            Deed::Wheel(y) => {
                wheel.write(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y, window, phase: bevy::input::touch::TouchPhase::Moved });
            }
            Deed::Shot(name) => {
                if let Some(image) = &screen.image {
                    commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(hands.out.join(format!("{name}.png"))));
                    hands.shots.push(name);
                    hands.draws = 3;
                }
            }
            Deed::Go => {
                look.write_batch(hands.on.as_ref().and_then(|on| spot(on, &game, eye.single().ok()?)).map(LookAt));
            }
            place => (hands.on, moved) = (Some(place), true),
        }
    }
}

/// After the camera has moved, for the next frame.
fn point(
    hands: Res<Hands>,
    game: Res<Game>,
    screen: Res<Screen>,
    mut mouse: ResMut<Mouse>,
    eye: Query<(&Transform, &Projection), With<Eye>>,
) {
    let Some(on) = &hands.on else { return };
    if let Deed::Dot(dot) = on {
        mouse.0 = Some(*dot);
        return;
    }
    let Ok((at, Projection::Perspective(lens))) = eye.single() else { return };
    let Some(spot) = spot(on, &game, at) else { return };
    let local = at.compute_affine().inverse().transform_point3(spot);
    if local.z > -0.1 {
        return;
    }
    let (size, up) = (screen.size.as_vec2(), 1.0 / (lens.fov * 0.5).tan());
    let flat = Vec2::new(local.x * up / (size.x / size.y), local.y * up) / -local.z;
    mouse.0 = Some(Vec2::new((flat.x + 1.0) * 0.5 * size.x, (1.0 - flat.y) * 0.5 * size.y));
}

/// The place in the world; `None` for a dot of the picture and for what is not there.
fn spot(on: &Deed, game: &Game, eye: &Transform) -> Option<Vec3> {
    Some(match on {
        Deed::Floor(t) => middle(*t),
        // Blocks are 2.4 m high.
        Deed::Top(t) => middle(*t) + Vec3::Y * 2.4,
        Deed::Core => middle(game.sim.core(game.me)?),
        Deed::Room(key) => {
            let mine = |r: &&ug_contract::Room| r.owner == game.me && format!("{:?}", r.kind).eq_ignore_ascii_case(key);
            let room = game.sim.rooms.iter().map(|(_, r)| r).filter(mine).max_by_key(|r| r.tiles.len())?;
            let mean = room.tiles.iter().map(|t| middle(*t)).sum::<Vec3>() / room.tiles.len().max(1) as f32;
            // A room may be bent round something.
            middle(*room.tiles.iter().min_by_key(|t| (middle(**t).distance(mean) * 100.0) as i32)?)
        }
        Deed::Creature(key) => {
            let fits = |c: &Creature| {
                let kind = game.rules.kind(c.kind);
                let free = c.captive.is_none();
                match key.as_str() {
                    "mine" => c.keeper == game.me && free && !kind.worker,
                    "worker" => c.keeper == game.me && free && kind.worker,
                    "hero" => c.keeper == HEROES && free && game.sees(c.tile()),
                    "captive" => !free,
                    id => kind.id == id,
                }
            };
            let ahead = |p: Vec3| ((p - eye.translation).normalize_or_zero().dot(*eye.forward()) * -1000.0) as i32;
            // Whoever hangs in a hand cannot be grabbed: the other person of the dungeon may hold the nearest one.
            let all = game.sim.creatures.iter().filter(|(_, c)| !c.gone && c.driver != Driver::Hand && fits(c));
            all.map(|(_, c)| place(c.walk.at) + Vec3::Y * 0.5).min_by_key(|p| ahead(*p))?
        }
        _ => return None,
    })
}
