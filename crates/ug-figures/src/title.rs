//! The start screen: a stage far from the map, on which some of the cast walk round an ember. They stop now and then, and whoever is in
//! front shows what it can do.

use crate::{
    actor::{Actor, enter},
    cast::{Cast, Role},
    choice::{Clip, Want},
    models_by_hand::{self, LOOP},
};
use bevy::prelude::*;
use std::f32::consts::TAU;
use ug_view::{Eye, Film, Game, Mode, Options, Paints, Rig};

/// Far behind the camera of the dungeon, in the dark.
const PLACE: Vec3 = Vec3::new(0.0, 0.0, -200.0);
/// In the order in which they walk: great and small, both sides.
const PARADE: [&str; 8] = ["gravelback", "goblin", "oathguard", "hexcrow", "cinderhound", "gloomwing", "mirebelly", "candlewraith"];
/// Seconds of walking to the next place, and of standing there.
const WALKS: f32 = 4.2;
const STANDS: f32 = 3.6;

#[derive(Component)]
pub struct Stage;
/// Number in the parade.
#[derive(Component)]
pub struct Walker(usize);

pub fn camera(time: Res<Time>, options: Res<Options>, mut rig: ResMut<Rig>, mut eye: Query<&mut Transform, With<Eye>>) {
    let t = if options.calm { 0.0 } else { time.elapsed_secs() };
    // The menu lies on the left third: the parade goes round in the free part beside it.
    rig.focus = PLACE + Vec3::new(-2.5, 1.35, -0.4);
    rig.yaw = (t * 0.11).sin() * 0.13;
    rig.pitch = 0.2 + (t * 0.17).sin() * 0.025;
    rig.far = 11.6 + (t * 0.07).sin() * 0.7;
    rig.eyes = None;
    rig.shake = 0.0;
    let back = Quat::from_rotation_y(rig.yaw) * Vec3::new(0.0, rig.pitch.sin(), rig.pitch.cos());
    let pose = Transform::from_translation(rig.focus + back * rig.far).looking_at(rig.focus, Vec3::Y);
    for mut at in &mut eye {
        *at = pose;
    }
}

/// Builds the stage and calls in whoever is ready; takes all away when the game begins.
pub fn stage(
    mut commands: Commands,
    mode: Res<Mode>,
    film: Res<Film>,
    game: Res<Game>,
    cast: Res<Cast>,
    paints: Res<Paints>,
    options: Res<Options>,
    mut meshes: ResMut<Assets<Mesh>>,
    stages: Query<Entity, With<Stage>>,
    walkers: Query<(Entity, &Walker)>,
) {
    if *mode != Mode::Title || film.0 {
        for e in stages.iter().chain(walkers.iter().map(|w| w.0)) {
            commands.entity(e).despawn();
        }
        return;
    }
    if stages.is_empty() {
        let (stone, light) = models_by_hand::stage();
        commands.spawn((Stage, Transform::from_translation(PLACE), Visibility::default())).with_children(|s| {
            s.spawn((Mesh3d(meshes.add(ug_view::mesh(stone))), MeshMaterial3d(paints.solid.clone()), Transform::default()));
            s.spawn((Mesh3d(meshes.add(ug_view::mesh(light))), MeshMaterial3d(paints.glow.clone()), Transform::default()));
            lights(s, options.quality);
        });
    }
    let kinds = PARADE.iter().filter_map(|id| game.rules.find(id));
    for (nr, kind) in kinds.enumerate() {
        if walkers.iter().any(|(_, w)| w.0 == nr) {
            continue;
        }
        if let Some(part) = cast.part(kind)
            && !matches!(part.role, Role::Missing)
            && let Some(e) = enter(&mut commands, &cast, &paints, kind, nr as u32 * 13, Transform::from_translation(PLACE))
        {
            commands.entity(e).insert(Walker(nr));
        }
    }
}

/// A warm lamp in front with shadows, a cool one from behind for the outlines, the ember and the two braziers.
fn lights(s: &mut ChildSpawnerCommands, quality: u8) {
    s.spawn((
        SpotLight {
            color: Color::srgb(1.0, 0.82, 0.62),
            intensity: 2_600_000.0,
            range: 32.0,
            radius: 0.2,
            shadow_maps_enabled: quality > 0,
            outer_angle: 0.72,
            inner_angle: 0.35,
            ..default()
        },
        Transform::from_xyz(-5.5, 9.0, 9.5).looking_at(Vec3::new(0.4, 0.6, 0.0), Vec3::Y),
    ));
    s.spawn((
        SpotLight {
            color: Color::srgb(0.42, 0.62, 1.0),
            intensity: 1_700_000.0,
            range: 30.0,
            outer_angle: 0.85,
            inner_angle: 0.4,
            ..default()
        },
        Transform::from_xyz(5.0, 7.5, -8.0).looking_at(Vec3::new(0.0, 0.9, 1.5), Vec3::Y),
    ));
    for (at, colour, power, range) in [
        (Vec3::new(0.0, 1.9, 0.0), Color::srgb(1.0, 0.5, 0.2), 130_000.0, 9.0),
        (Vec3::new(-6.6, 2.1, -3.0), Color::srgb(1.0, 0.55, 0.22), 160_000.0, 11.0),
        (Vec3::new(6.6, 2.1, -3.0), Color::srgb(1.0, 0.55, 0.22), 160_000.0, 11.0),
        (Vec3::new(0.0, 2.2, -9.2), Color::srgb(1.0, 0.42, 0.15), 90_000.0, 8.0),
    ] {
        s.spawn((PointLight { color: colour, intensity: power, range, ..default() }, Transform::from_translation(at)));
    }
}

pub fn parade(
    mode: Res<Mode>,
    film: Res<Film>,
    time: Res<Time>,
    cast: Res<Cast>,
    mut began: Local<Option<f32>>,
    mut walkers: Query<(&Walker, &mut Actor, &mut Transform)>,
) {
    if *mode != Mode::Title || film.0 {
        *began = None;
        return;
    }
    let all = PARADE.len() as f32;
    // It begins standing, so that the first picture has somebody in the middle.
    let t = time.elapsed_secs() - *began.get_or_insert(time.elapsed_secs()) + WALKS;
    let turns = t.div_euclid(WALKS + STANDS);
    let within = t.rem_euclid(WALKS + STANDS);
    let walking = within < WALKS;
    // Starts and stops softly; `quick` is how fast against the middle of the way.
    let p = (within / WALKS).min(1.0);
    let (gone, quick) = (p * p * (3.0 - 2.0 * p), 6.0 * p * (1.0 - p));
    for (Walker(nr), mut actor, mut at) in &mut walkers {
        let place = |turn: f32| {
            let a = turn * TAU;
            Vec3::new(LOOP.0 * a.sin(), 0.0, LOOP.1 * a.cos())
        };
        // Number `nr` is in front (angle 0) when as many turns have passed.
        let slot = (turns + gone - *nr as f32) / all;
        let (here, next) = (place(slot), place(slot + 0.004));
        let way = next - here;
        let speed = way.length() / 0.004 / all / WALKS * quick;
        at.translation = PLACE + here;
        let mut yaw = way.x.atan2(way.z);
        let in_front = (slot - slot.round()).abs() < 0.5 / all;
        let Some(part) = cast.part(actor.kind) else { continue };
        if walking && speed > 0.12 {
            let (walk, run) = (part.gait.walk.max(0.2), part.gait.run.max(0.3));
            actor.want = if speed < walk * 2.1 {
                Want::round(Clip::Walk, (speed / walk).clamp(0.35, 2.1))
            } else {
                Want::round(Clip::Run, (speed / run).clamp(0.4, 1.6))
            };
        } else {
            let since = (within - WALKS).max(0.0);
            let key = turns as u32 + 2;
            // The one in front in turn shows its great attack, its first one, or its joy; its neighbours look on, one cheers.
            let long = part.gait.long(Clip::Special);
            actor.want = if in_front && since > 0.35 && since < 0.35 + long {
                Want::at(Clip::Special, key, since - 0.35)
            } else if in_front && since >= 0.35 + long {
                Want::round(Clip::Cheer, 1.0)
            } else if (*nr + turns as usize).is_multiple_of(5) && since > 0.8 {
                Want::round(Clip::Cheer, 0.95)
            } else {
                Want::round(Clip::Idle, 1.0)
            };
            if in_front && !walking {
                // Turns towards the audience, and back before it goes on.
                let turn = ((since * 2.5).min(1.0) * ((STANDS - since) * 2.5).min(1.0)).clamp(0.0, 1.0);
                yaw *= 1.0 - turn * 0.85;
            }
        }
        at.rotation = Quat::from_rotation_y(yaw);
        actor.awake = true;
    }
}
