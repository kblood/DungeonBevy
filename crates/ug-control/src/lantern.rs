//! The hand of the player: a brass lantern on a chain. It swings when it moves, shakes when somebody is
//! scolded, and hangs lower for all it holds. `ug-figures` hangs whom it holds under it, by the same LIFT and size.

use crate::{eyes_of, outlines::alpha, point::height, tools::Drag};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use ug_contract::Driver;
use ug_shape::{Shape, ink, shade};
use ug_view::{Eye, Game, Glow, Mode, Paints, Pointer, Rig, Tool};

/// From the ring in which it hangs to its middle, in metres.
const CHAIN: f32 = 2.7;
/// Its middle over what the mouse is on.
const LIFT: f32 = 1.35;
const REACH: f32 = 11.0;

#[derive(Component)]
pub(crate) struct Lantern;
/// Pieces one sees.
#[derive(Component)]
pub(crate) struct Piece;
#[derive(Component)]
pub(crate) struct Flame;
/// The shine round it, turned to the camera.
#[derive(Component)]
pub(crate) struct Shine;

/// Yellow for hands and rooms, violet for spells, red for selling.
#[derive(Resource)]
pub(crate) struct Flames {
    flames: [Handle<Mesh>; 3],
    shines: [Handle<Mesh>; 3],
}
const LIGHTS: [u32; 3] = [0xFFA64A, 0xA67CFF, 0xFF6A4A];

#[derive(Default)]
pub(crate) struct Swing {
    /// Of the ring over the mouse, softened.
    at: Vec3,
    speed: Vec2,
    /// How far it hangs aside, in radians east and south, and how fast that changes.
    lean: Vec2,
    turning: Vec2,
    there: bool,
}

fn body() -> Shape {
    let (brass, dark) = (ink(0xE0A94A), ink(0x7A5528));
    let mut s = Shape::default();
    let up = |y: f32| Vec3::Y * y;
    // Foot, base and roof.
    s.taper(up(-0.40), up(-0.35), 0.17, 0.21, 10, dark);
    s.taper(up(-0.35), up(-0.27), 0.25, 0.23, 10, brass);
    s.taper(up(0.17), up(0.21), 0.25, 0.27, 10, brass);
    s.taper(up(0.21), up(0.36), 0.25, 0.09, 10, shade(brass, 0.85));
    s.taper(up(0.36), up(0.42), 0.10, 0.06, 8, dark);
    for i in 0..5 {
        let a = i as f32 / 5.0 * std::f32::consts::TAU;
        let out = Vec3::new(a.sin(), 0.0, a.cos()) * 0.2;
        s.taper(out + up(-0.28), out + up(0.18), 0.018, 0.018, 5, dark);
        s.ball(out * 1.2 + up(0.19), Vec3::splat(0.03), 6, brass);
    }
    // The chain, thinner towards the top as if it went up into the dark.
    let mut y = 0.46;
    let mut nr = 0;
    while y < CHAIN - 0.1 {
        let small = 1.0 - 0.75 * (y / CHAIN);
        let turn = if nr % 2 == 0 { Vec3::X } else { Vec3::Z };
        let point = |i: u32| {
            let a = i as f32 / 6.0 * std::f32::consts::TAU;
            up(y + a.cos() * 0.085 * small) + turn * (a.sin() * 0.05 * small)
        };
        for i in 0..6 {
            s.taper(point(i), point(i + 1), 0.015 * small, 0.015 * small, 4, shade(brass, 0.4 + 0.5 * small));
        }
        y += 0.135 * small;
        nr += 1;
    }
    // The only light near is inside it and would leave it black: so its shading is painted on, for the paint that shines by itself.
    let sun = Vec3::new(-0.35, 0.75, 0.55).normalize();
    for (c, n) in s.colours.iter_mut().zip(&s.normals) {
        *c = shade(*c, 0.1 + 0.3 * Vec3::from(*n).dot(sun).max(0.0));
    }
    s
}
fn flame(colour: u32) -> Shape {
    let mut s = Shape::default();
    let c = ink(colour);
    s.ball(Vec3::Y * -0.13, Vec3::new(0.105, 0.10, 0.105), 10, c);
    s.taper(Vec3::Y * -0.12, Vec3::Y * 0.13, 0.10, 0.0, 10, c);
    // The candle under it.
    s.taper(Vec3::Y * -0.28, Vec3::Y * -0.2, 0.09, 0.08, 8, shade(c, 0.35));
    s
}
fn shine(colour: u32) -> Shape {
    let mut s = Shape::default();
    let c = ink(colour);
    let (sides, middle) = (28, Vec3::Z * 0.3);
    for i in 0..sides {
        let at = |i: u32, r: f32| {
            let a = i as f32 / sides as f32 * std::f32::consts::TAU;
            middle + Vec3::new(a.cos() * r, a.sin() * r, 0.0)
        };
        for (r, a) in [([0.0, 0.32], [0.34, 0.12]), ([0.32, 1.05], [0.12, 0.0])] {
            let (inner, outer) = (alpha(c, a[0]), alpha(c, a[1]));
            s.quad_of([at(i, r[0]), at(i, r[1]), at(i + 1, r[1]), at(i + 1, r[0])], [inner, outer, outer, inner]);
        }
    }
    s
}

pub(crate) fn hang(mut commands: Commands, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    let brass = meshes.add(ug_view::mesh(body()));
    let flames = LIGHTS.map(|c| meshes.add(ug_view::mesh(flame(c))));
    let shines = LIGHTS.map(|c| meshes.add(ug_view::mesh(shine(c))));
    // No shadow: the light it carries is inside it.
    let piece = || (Piece, Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster);
    commands
        .spawn((
            Lantern,
            Transform::default(),
            Visibility::default(),
            Glow { colour: Color::srgb_u8(0xFF, 0xB8, 0x68), reach: REACH, power: 0.0, flicker: 0.12 },
        ))
        .with_children(|to| {
            to.spawn((Mesh3d(brass), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Flame, Mesh3d(flames[0].clone()), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Shine, Mesh3d(shines[0].clone()), MeshMaterial3d(paints.spark.clone()), piece()));
        });
    commands.insert_resource(Flames { flames, shines });
}

pub(crate) fn swing(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    tool: Res<Tool>,
    rig: Res<Rig>,
    pointer: Res<Pointer>,
    drag: Res<Drag>,
    flames: Res<Flames>,
    eye: Query<&Transform, (With<Eye>, Without<Lantern>, Without<Piece>)>,
    root: Single<(&mut Transform, &mut Glow), (With<Lantern>, Without<Piece>)>,
    mut pieces: Query<(&mut Visibility, &mut Transform, &mut Mesh3d, Has<Flame>, Has<Shine>), With<Piece>>,
    mut state: Local<Swing>,
) {
    let (mut at, mut glow) = root.into_inner();
    let Ok(eye) = eye.single() else { return };
    let state = &mut *state;
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(0.001, 0.05));
    let inside = eyes_of(&game).is_some();
    let ground = pointer.ground.filter(|_| *mode == Mode::Play && !inside && (!pointer.on_panel || drag.going()));

    let which = match *tool {
        Tool::Cast(_) => 1,
        Tool::Sell => 2,
        _ => 0,
    };
    let c = ink(LIGHTS[which]);
    // Paler than the flame: it shall show the colours of the stones.
    let pale = |v: f32| 0.35 + 0.65 * v;
    let colour = Color::linear_rgb(pale(c[0]), pale(c[1]), pale(c[2]));
    if glow.colour != colour {
        glow.colour = colour;
    }

    if let Some(ground) = ground {
        let held = &game.mine().magic.hand;
        // Room for the tallest of them between lantern and floor.
        let tall = held
            .iter()
            .filter_map(|id| game.sim.creatures.get(*id))
            .filter(|c| c.driver == Driver::Hand)
            .map(|c| height(&game, c))
            .fold(0.0, f32::max);
        let weight = (held.len() as f32).min(8.0);
        let size = (rig.far / 24.0).clamp(0.6, 1.5);
        let want = ground + Vec3::Y * (LIFT * size + (tall - 0.4).max(0.0) - weight * 0.03);
        if !state.there {
            (state.at, state.speed, state.there) = (want, Vec2::ZERO, true);
        }
        let moved = Vec2::new(want.x - state.at.x, want.z - state.at.z) / dt;
        // At the mouse at once, but softly over the edges of blocks.
        state.at = Vec3::new(want.x, state.at.y + (want.y - state.at.y) * (1.0 - (-16.0 * dt).exp()), want.z);
        state.speed = state.speed.lerp(moved.clamp_length_max(30.0), 1.0 - (-14.0 * dt).exp());
        // It trails behind the hand and swings out when that stands still. Heavy things swing slowly and less.
        let (pull, brake) = (58.0 / (1.0 + weight * 0.12), 2.6);
        let behind = (state.speed * -0.028 / (1.0 + weight * 0.1)).clamp_length_max(0.6);
        for _ in 0..2 {
            let step = dt * 0.5;
            state.turning += ((behind - state.lean) * pull - state.turning * brake) * step;
            state.lean += state.turning * step;
        }
        state.lean = state.lean.clamp_length_max(0.9);
        let shake = (drag.scold * 2.0).min(1.0) * 0.4;
        let lean = state.lean + Vec2::new((t * 42.0).sin(), (t * 35.0).cos() * 0.5) * shake;
        let turn = Quat::from_rotation_z(lean.x) * Quat::from_rotation_x(-lean.y);
        // It turns round the upper end of the chain.
        let ring = Vec3::Y * CHAIN * size;
        *at = Transform { translation: state.at + ring - turn * ring, rotation: turn, scale: Vec3::splat(size) };
        // `ug-terrain` has a lamp of its own over the mouse; this one only adds the colour of the tool, and a flash.
        let tint = if which == 0 { 0.0 } else { 0.7 };
        glow.power = tint + shake * 2.5;
    } else if inside {
        state.there = false;
        *at = Transform::from_translation(eye.translation);
        glow.power = 0.0;
    } else {
        state.there = false;
        glow.power = 0.0;
    }

    let show = if ground.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for (mut seen, mut place, mut mesh, is_flame, is_shine) in &mut pieces {
        seen.set_if_neq(show);
        if ground.is_none() || !(is_flame || is_shine) {
            continue;
        }
        let set = if is_flame { &flames.flames } else { &flames.shines };
        if mesh.0 != set[which] {
            mesh.0 = set[which].clone();
        }
        let flicker = (t * 13.0).sin() * 0.06 + (t * 29.0).sin() * 0.05;
        if is_flame {
            place.scale = Vec3::new(1.0 - flicker * 0.5, 1.0 + flicker, 1.0 - flicker * 0.5);
        } else {
            place.rotation = at.rotation.inverse() * eye.rotation;
            place.scale = Vec3::splat(1.0 + flicker * 0.7);
        }
    }
}
