//! Resources, markers and messages between the picture crates. Behind each: who writes it.

use crate::*;
use bevy::{
    camera::RenderTarget, core_pipeline::tonemapping::Tonemapping, platform::collections::HashMap, prelude::*,
    render::render_resource::TextureFormat,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ug_contract::{CreatureId, Device, RoomKind, SpellKind, ThingId, Tile};

/// The order of a frame, in `Update`. Every system of a lane is in one of these.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    /// `ug-view`: new games, ticks. After it `Game::events` holds what is new.
    Sim,
    /// `ug-hud` and `ug-menu` see whether the mouse is on a panel, and take their clicks.
    Panels,
    /// `ug-control`: camera, what is under the mouse, orders.
    Control,
    /// Terrain, props, figures, light.
    World,
    /// Shots, particles, shaking.
    Effects,
    /// Drawing HUD and menu.
    Hud,
    Sound,
}

/// The program's version and source, for `ug_net::Table`: everybody at a table must have the same. The program sets it.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Program(pub &'static str);

/// A chair of a saved shared game: who sat there and on which side. The save's line keeps it; without one the world tells.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedChair {
    /// Set for a person, by name.
    pub name: Option<String>,
    pub side: u8,
    /// Set for a computer, with its skill.
    pub computer: Option<u16>,
    /// The chair had a seat for a second person. Who sat there is not kept: the seat comes back open.
    #[serde(default)]
    pub helper: bool,
}

/// Opens a game for others or goes to one, as the buttons of the menu do; the program's flags `--host` and `--join` send it too.
/// `ug-menu` hears it.
#[derive(Message, Clone, Debug)]
pub enum Gather {
    Host {
        port: u16,
        /// Key of one of `ug_level::lands()`.
        land: String,
        seed: u64,
        name: String,
        /// So many of the last chairs are played by the computer.
        computers: u8,
        /// So many open seats for a second person, beside the host's chair first; 0 for none.
        helpers: u8,
        /// Begins by itself when so many persons, the host among them, sit there and are ready.
        begin: Option<u8>,
        /// The side of each chair, from the first; chairs without one stand on their own.
        sides: Vec<u8>,
        /// All on one side against the town: so many waves to hold out through. 0 for none.
        goal: u16,
        /// A saved shared game that goes on: its file, and the chairs as its save tells them (none: as the world does).
        load: Option<(PathBuf, Vec<SavedChair>)>,
    },
    Join {
        address: String,
        name: String,
        /// Says "ready" by itself.
        ready: bool,
    },
}

/// Where the picture goes: the window, or an image in runs without one. The program sets it before all plugins.
#[derive(Resource, Clone, Debug)]
pub struct Screen {
    pub size: UVec2,
    /// Runs that play by themselves: no window, no sound.
    pub automatic: bool,
    pub image: Option<Handle<Image>>,
}

/// The camera of the world. Spawned here; `ug-control` moves it, `ug-terrain` sets haze, glow and tones on it.
#[derive(Component)]
pub struct Eye;
/// Draws flat things over the world: 2D, one unit is one dot, middle of the screen is 0, 0. HUD at z 10, menu at z 20.
#[derive(Component)]
pub struct Glass;

/// Pictures without HUD: `--bare`, or a look `clean:...` of a run that plays by itself.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bare(pub bool);

/// Dots from the top left. Written here from the window, or by a script.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Mouse(pub Option<Vec2>);

/// What the mouse is on.
#[derive(Resource, Clone, Debug, Default)]
pub struct Pointer {
    /// `ug-hud` and `ug-menu` in [`Show::Panels`]: on a panel, the world must not take the click. Set back to false before it.
    pub on_panel: bool,
    /// The rest: `ug-control`.
    pub ground: Option<Vec3>,
    pub tile: Option<Tile>,
    pub creature: Option<CreatureId>,
    pub thing: Option<ThingId>,
    /// Where a drag began, while the button is down.
    pub from: Option<Tile>,
    /// What the player ought to know about a click here with this tool: key of a text, and whether nothing would come of the click.
    pub say: Option<(&'static str, bool)>,
}

/// What a click does. `ug-hud` sets it from its buttons, `ug-control` from keys and to `Hand` on a right click.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Digs on solid tiles, picks up creatures, drops them.
    #[default]
    Hand,
    Build(RoomKind),
    Sell,
    Place(Device),
    Cast(SpellKind),
    Flag,
}

/// Where the camera looks. `ug-control`; others send [`LookAt`]. `ug-effects` adds to `shake`, control lets it die down.
#[derive(Resource, Clone, Debug)]
pub struct Rig {
    pub focus: Vec3,
    /// Radians round y, 0 looks north; and down from level.
    pub yaw: f32,
    pub pitch: f32,
    /// Metres from the focus.
    pub far: f32,
    /// Looks through this creature.
    pub eyes: Option<CreatureId>,
    pub shake: f32,
}
impl Default for Rig {
    fn default() -> Self {
        Rig { focus: Vec3::ZERO, yaw: 0.0, pitch: 0.95, far: 22.0, eyes: None, shake: 0.0 }
    }
}
/// Minimap and messages: move the camera there.
#[derive(Message, Clone, Copy, Debug)]
pub struct LookAt(pub Vec3);

/// The player asks to see the dungeon as the town believes it to be ([`ug_contract::Town::known`]). `ug-control` by key,
/// `ug-hud` by button; `ug-terrain` draws it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TownView(pub bool);

/// Entities of the creatures on the screen, at their feet. `ug-figures`.
#[derive(Resource, Default)]
pub struct Bodies(pub HashMap<CreatureId, Entity>);
#[derive(Component, Clone, Copy, Debug)]
pub struct Body(pub CreatureId);

/// Something that gives light, such as a brazier: put it on an entity with a `Transform`. `ug-terrain` lends its few real lights to
/// the nearest of them; so any number costs nothing.
#[derive(Component, Clone, Copy, Debug)]
pub struct Glow {
    pub colour: Color,
    /// Metres.
    pub reach: f32,
    /// 1 is a torch.
    pub power: f32,
    /// 0 to 1.
    pub flicker: f32,
}

/// The few materials of the game; all take vertex colours. `ug-terrain` looks after them (water and lava move, for instance).
#[derive(Resource, Clone)]
pub struct Paints {
    /// Dull: stone, earth, wood, cloth.
    pub solid: Handle<StandardMaterial>,
    /// Polished: gold, metal.
    pub metal: Handle<StandardMaterial>,
    /// Shines by itself, more than white: the bloom takes it up.
    pub glow: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    pub lava: Handle<StandardMaterial>,
    /// Half see-through, without light: previews, marks, circles on the floor. The colour's alpha counts.
    pub ghost: Handle<StandardMaterial>,
    /// The same, added to what is behind: particles, beams.
    pub spark: Handle<StandardMaterial>,
}

/// The player's choices. `ug-menu` reads, writes and saves them.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub danish: bool,
    /// 0 to 10.
    pub sound: u8,
    pub music: u8,
    /// 0 low, 1 middle, 2 high: lights, shadows, particles, glow.
    pub quality: u8,
    /// Dots of the screen for a dot of the HUD; 0 chooses by the size of the window.
    pub hud: u8,
    pub edge_scroll: bool,
    pub full_screen: bool,
    pub calm: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options { danish: false, sound: 7, music: 5, quality: 1, hud: 0, edge_scroll: true, full_screen: false, calm: false }
    }
}

/// The film before the start screen. While it is on, menu and parade wait, and nobody else takes keys. `ug-intro` writes it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Film(pub bool);
/// Show the film (again): the start screen asks.
#[derive(Message, Clone, Copy, Debug)]
pub struct PlayFilm;

/// Sounds that no [`ug_contract::Event`] stands for. `ug-sound` plays them.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Click,
    Hover,
    Open,
    Close,
    Refused,
}

/// Whether the system is set to Danish: where the player has not yet chosen a language himself.
fn speaks_danish() -> bool {
    let said = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    match ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(said) {
        Some(lang) => lang.starts_with("da"),
        None => windows_speaks_danish(),
    }
}
#[cfg(windows)]
fn windows_speaks_danish() -> bool {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let asked = std::process::Command::new("reg")
        .args(["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])
        .creation_flags(NO_WINDOW)
        .output();
    asked.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().any(|w| w.starts_with("da-")))
}
#[cfg(not(windows))]
fn windows_speaks_danish() -> bool {
    false
}

pub struct ViewPlugin;
impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        let has = |name: &str| std::env::args().any(|a| a == name);
        app.insert_resource(Bare(has("--bare")))
            .insert_resource(Options { danish: has("--danish") || !has("--english") && speaks_danish(), ..Options::default() })
            .init_resource::<Mode>()
            .init_resource::<Folder>()
            .init_resource::<Program>()
            .init_resource::<Mouse>()
            .init_resource::<Pointer>()
            .init_resource::<Tool>()
            .init_resource::<Rig>()
            .init_resource::<TownView>()
            .init_resource::<Bodies>()
            .init_resource::<Film>()
            .add_message::<PlayFilm>()
            .add_message::<StartGame>()
            .add_message::<SaveGame>()
            .add_message::<LoadGame>()
            .add_message::<QuitToTitle>()
            .add_message::<Notice>()
            .add_message::<LookAt>()
            .add_message::<Gather>()
            .add_message::<Ring>()
            .configure_sets(Update, (Show::Sim, Show::Panels, Show::Control, Show::World, Show::Effects, Show::Hud, Show::Sound).chain())
            .add_systems(PreStartup, (paints, cameras))
            .add_systems(Update, (mouse, game::manage, game::tick).chain().in_set(Show::Sim));
    }
}

fn paints(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let dull = StandardMaterial { perceptual_roughness: 0.92, reflectance: 0.2, ..default() };
    commands.insert_resource(Paints {
        solid: materials.add(dull.clone()),
        metal: materials.add(StandardMaterial { perceptual_roughness: 0.35, metallic: 0.7, ..default() }),
        glow: materials.add(StandardMaterial { unlit: true, base_color: Color::linear_rgb(3.0, 3.0, 3.0), ..default() }),
        water: materials.add(StandardMaterial {
            perceptual_roughness: 0.12,
            alpha_mode: AlphaMode::Blend,
            base_color: Color::linear_rgba(1.0, 1.0, 1.0, 0.75),
            ..default()
        }),
        lava: materials.add(StandardMaterial { unlit: true, base_color: Color::linear_rgb(2.2, 2.2, 2.2), ..default() }),
        ghost: materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() }),
        spark: materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() }),
    });
}

fn cameras(mut commands: Commands, mut screen: ResMut<Screen>, mut images: ResMut<Assets<Image>>) {
    if screen.automatic && screen.image.is_none() {
        screen.image = Some(images.add(Image::new_target_texture(screen.size.x, screen.size.y, TextureFormat::Rgba8UnormSrgb, None)));
    }
    let eye = commands
        .spawn((
            Camera3d::default(),
            // Bevy's own choice needs tables that are not built in.
            Tonemapping::AcesFitted,
            Projection::Perspective(PerspectiveProjection { fov: 0.75, near: 0.1, far: 300.0, ..default() }),
            Transform::from_xyz(0.0, 20.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
            Eye,
        ))
        .id();
    // Later cameras are laid over earlier ones where they are not see-through.
    let glass = commands
        .spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, Msaa::Off, Glass))
        .id();
    if let Some(image) = &screen.image {
        for camera in [eye, glass] {
            commands.entity(camera).insert(RenderTarget::Image(image.clone().into()));
        }
    }
}

fn mouse(window: Option<Single<&Window>>, mut mouse: ResMut<Mouse>, mut screen: ResMut<Screen>, mut pointer: ResMut<Pointer>) {
    if let Some(window) = window {
        mouse.0 = window.cursor_position();
        let size = window.physical_size();
        if size.min_element() > 0 && screen.size != size {
            screen.size = size;
        }
    }
    pointer.on_panel = false;
}
