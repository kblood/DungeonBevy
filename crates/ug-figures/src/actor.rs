//! One model that moves: a creature of the game or one of the parade. Whoever leads it writes `want`, `awake` and `skin`.

use crate::{
    cast::{Cast, Role},
    choice::{Clip, Pace, Want, fade},
};
use bevy::{
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstanceReady},
};
use std::time::Duration;
use ug_contract::KindId;
use ug_view::{Game, Mode, Paints};

/// On the entity at the feet; the model is a child of it.
#[derive(Component)]
pub struct Actor {
    pub kind: KindId,
    pub holder: Entity,
    pub want: Want,
    /// False: nobody looks, the bones stand still.
    pub awake: bool,
    pub skin: Skin,
    worn: Skin,
    seed: u32,
    /// The entity with the clips, and those with a mesh. Empty until the model is there, and always for a stand-in.
    player: Option<Entity>,
    pieces: Vec<Piece>,
    now: Option<(Clip, u32)>,
    clock: f32,
    slept: f32,
}
struct Piece {
    entity: Entity,
    own: Handle<StandardMaterial>,
    glows: bool,
}
/// On the child with the model: whose it is.
#[derive(Component)]
pub struct Holder(pub Entity);

/// What a body looks like. All but `Own` are a few materials shared by all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skin {
    #[default]
    Own,
    Struck,
    Cold,
    /// Half see-through.
    Faint,
    /// Withers: 0 to 2.
    Grey(u8),
}
#[derive(Resource)]
pub struct Skins {
    struck: Handle<StandardMaterial>,
    cold: Handle<StandardMaterial>,
    faint: Handle<StandardMaterial>,
    grey: [Handle<StandardMaterial>; 3],
}

pub fn skins(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    // The colour of a corner is multiplied with `base`; what shall look pale gets light of its own on top.
    let mut skin = |base: [f32; 3], own: [f32; 3]| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgb(base[0], base[1], base[2]),
            emissive: LinearRgba::rgb(own[0], own[1], own[2]),
            perceptual_roughness: 0.85,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    };
    let struck = skin([1.0, 0.85, 0.8], [0.42, 0.3, 0.22]);
    let cold = skin([0.5, 0.75, 1.1], [0.02, 0.07, 0.16]);
    let grey = [
        skin([0.72, 0.74, 0.78], [0.02, 0.02, 0.022]),
        skin([0.45, 0.48, 0.52], [0.04, 0.042, 0.046]),
        skin([0.22, 0.24, 0.27], [0.07, 0.074, 0.08]),
    ];
    let faint = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.7, 0.85, 1.0, 0.32),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.85,
        ..default()
    });
    commands.insert_resource(Skins { struck, cold, faint, grey });
}

/// Puts a kind on the stage. `None` while its file is still being read.
pub fn enter(commands: &mut Commands, cast: &Cast, paints: &Paints, kind: KindId, seed: u32, at: Transform) -> Option<Entity> {
    let part = cast.part(kind)?;
    if let Role::Loading(_) = part.role {
        return None;
    }
    let body = commands.spawn((at, Visibility::default())).id();
    // Hidden until the first pose, or it would stand there with stretched arms for a moment.
    let mut holder = commands.spawn((Holder(body), ChildOf(body)));
    match &part.role {
        Role::Ready(p) => {
            holder.insert((WorldAssetRoot(p.scene.clone()), Transform::default(), Visibility::Hidden));
        }
        _ => {
            holder.insert((
                Mesh3d(cast.plain[usize::from(part.hero)].clone()),
                MeshMaterial3d(paints.solid.clone()),
                Transform::default(),
                Visibility::Inherited,
            ));
        }
    }
    let holder = holder.id();
    commands.entity(body).insert(Actor {
        kind,
        holder,
        want: Want::round(Clip::Idle, 1.0),
        awake: true,
        skin: Skin::Own,
        worn: Skin::Own,
        seed,
        player: None,
        pieces: Vec::new(),
        now: None,
        clock: 0.0,
        slept: 0.0,
    });
    Some(body)
}

/// Bevy has built the bones of a model.
pub fn ready(
    done: On<WorldInstanceReady>,
    mut commands: Commands,
    holders: Query<&Holder>,
    mut actors: Query<&mut Actor>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    painted: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
) {
    let Ok(holder) = holders.get(done.entity) else { return };
    let Ok(mut actor) = actors.get_mut(holder.0) else { return };
    actor.pieces.clear();
    for e in children.iter_descendants(done.entity) {
        if players.contains(e) {
            actor.player = Some(e);
            commands.entity(e).insert((AnimationGraphHandle(Handle::default()), AnimationTransitions::new()));
        }
        if let Ok((material, name)) = painted.get(e) {
            let glows = name.is_some_and(|n| n.0.starts_with("glow"));
            if glows {
                commands.entity(e).insert(NotShadowCaster);
            }
            actor.pieces.push(Piece { entity: e, own: material.0.clone(), glows });
        }
    }
}

/// Seconds of the game in this frame.
pub fn passed(time: &Time, mode: Mode, game: &Game) -> f32 {
    time.delta_secs().min(0.1)
        * match mode {
            Mode::Title | Mode::Over => 1.0,
            Mode::Paused => 0.0,
            Mode::Play => game.speed as f32 / 100.0,
        }
}

/// Clips follow the clock of the game, not Bevy's: every running clip gets its place set by hand and has speed 0, so that blows stay in
/// step with the ticks, and pausing, slow motion and skipped frames need nothing more.
pub fn play(
    time: Res<Time>,
    mode: Res<Mode>,
    game: Res<Game>,
    cast: Res<Cast>,
    mut actors: Query<&mut Actor>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions, &mut AnimationGraphHandle)>,
    mut holders: Query<&mut Visibility, With<Holder>>,
) {
    let dt = passed(&time, *mode, &game);
    for mut actor in &mut actors {
        let actor = &mut *actor;
        let Some(bones) = actor.player else { continue };
        let Ok((mut player, mut change, mut graph)) = players.get_mut(bones) else { continue };
        let Some(part) = cast.part(actor.kind) else { continue };
        let Role::Ready(role) = &part.role else { continue };
        let want = actor.want;
        if let Pace::Loop(rate) = want.pace {
            actor.clock += dt * rate;
        }
        if !actor.awake && actor.now.is_some() {
            // Bevy leaves bones without a graph alone, which is what costs the time.
            if graph.0 != Handle::default() {
                graph.0 = Handle::default();
            }
            actor.slept += dt;
            continue;
        }
        if graph.0 != role.graph {
            graph.0 = role.graph.clone();
        }
        let (node, long) = (role.nodes[want.clip as usize], part.gait.long(want.clip));
        if actor.now != Some((want.clip, want.key)) {
            let was = actor.now.map(|n| n.0);
            if actor.now.is_none()
                && let Ok(mut seen) = holders.get_mut(actor.holder)
            {
                *seen = Visibility::Inherited;
            }
            // A stride goes on with the same foot; anything else begins somewhere, so that a crowd is not in step.
            actor.clock = match was {
                Some(old @ (Clip::Walk | Clip::Run)) if matches!(want.clip, Clip::Walk | Clip::Run) => {
                    actor.clock / part.gait.long(old) * long
                }
                _ => (actor.seed % 97) as f32 / 97.0 * long,
            };
            // The clip that fades out runs on by itself.
            if let Some(old) = was
                && let Some(a) = player.animation_mut(role.nodes[old as usize])
                && matches!(old, Clip::Walk | Clip::Run | Clip::Idle)
            {
                a.set_speed(1.0);
            }
            let slow = if actor.slept > 0.3 { 0.01 } else { fade(was, want.clip) };
            change.play(&mut player, node, Duration::from_secs_f32(slow.max(0.01))).repeat().set_speed(0.0);
            actor.now = Some((want.clip, want.key));
        }
        actor.slept = 0.0;
        match want.pace {
            Pace::Loop(_) => {
                if actor.clock >= long {
                    actor.clock %= long;
                }
            }
            Pace::At(t) => actor.clock = t.clamp(0.0, long - 0.002),
        }
        if let Some(a) = player.animation_mut(node) {
            a.set_seek_time(actor.clock.max(0.0));
        }
    }
}

/// Frozen, struck, withering: other materials, only when it changes.
pub fn wear(skins: Res<Skins>, mut actors: Query<&mut Actor>, mut painted: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    for mut actor in &mut actors {
        if actor.skin == actor.worn || actor.pieces.is_empty() {
            continue;
        }
        let shared = match actor.skin {
            Skin::Own => None,
            Skin::Struck => Some(&skins.struck),
            Skin::Cold => Some(&skins.cold),
            Skin::Faint => Some(&skins.faint),
            Skin::Grey(n) => Some(&skins.grey[usize::from(n.min(2))]),
        };
        // Eyes and flames go on shining, unless the light goes out of it.
        let all = matches!(actor.skin, Skin::Faint | Skin::Grey(_));
        for piece in &actor.pieces {
            if let Ok(mut m) = painted.get_mut(piece.entity) {
                m.0 = match shared {
                    Some(s) if all || !piece.glows => s.clone(),
                    _ => piece.own.clone(),
                };
            }
        }
        actor.worn = actor.skin;
    }
}
