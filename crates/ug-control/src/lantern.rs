//! The hand of the player: a brass lantern on a chain. It swings when it moves, shakes when somebody is
//! scolded, and hangs lower for all it holds. `ug-figures` hangs whom it holds under it, by the same LIFT and size.
//! At a shared table the other person of the dungeon has a lantern of their own: the same, smaller, in the colour of the keeper.

use crate::{eyes_of, outlines::alpha, point::height, tools::Drag};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use ug_contract::{COLOURS, CreatureId, Driver, OWNERS};
use ug_shape::{Shape, ink, shade};
use ug_view::{Beside, Eye, Game, Glow, Mode, Paints, Pointer, Rig, Tool, place};

/// From the ring in which it hangs to its middle, in metres.
const CHAIN: f32 = 2.7;
/// Its middle over what the mouse is on.
const LIFT: f32 = 1.35;
const REACH: f32 = 11.0;
/// The other person's lantern is this much smaller and a little weaker, and glides over the ground: `SOFT` seconds to a new place,
/// a way of more than `JUMP` metres is a jump.
const SMALLER: f32 = 0.75;
const THEIRS: f32 = 0.5;
const SOFT: f32 = 0.12;
const JUMP: f32 = 12.0;

#[derive(Component)]
pub(crate) struct Lantern;
/// The lantern of the other person in the dungeon, and its pieces.
#[derive(Component)]
pub(crate) struct Companion;
/// Pieces one sees.
#[derive(Component)]
pub(crate) struct Piece;
#[derive(Component)]
pub(crate) struct Flame;
/// The shine round it, turned to the camera.
#[derive(Component)]
pub(crate) struct Shine;

/// Yellow for hands and rooms, violet for spells, red for selling. The flames of the owners are in their colours.
#[derive(Resource)]
pub(crate) struct Flames {
    flames: [Handle<Mesh>; 3],
    shines: [Handle<Mesh>; 3],
    owners: [(Handle<Mesh>, Handle<Mesh>); OWNERS],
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

/// How one lantern is shown: its size, the size its height is taken from (the middle hangs `LIFT` times it over the ground), how long it
/// glides over a new place (0 for at once), and how much it shakes.
#[derive(Clone, Copy)]
struct Look {
    size: f32,
    lift: f32,
    soft: f32,
    shake: f32,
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

/// The light of a colour: paler than the flame, so that it shows the colours of the stones.
fn light(colour: u32) -> Color {
    let c = ink(colour);
    let pale = |v: f32| 0.35 + 0.65 * v;
    Color::linear_rgb(pale(c[0]), pale(c[1]), pale(c[2]))
}

pub(crate) fn hang(mut commands: Commands, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    let brass = meshes.add(ug_view::mesh(body()));
    let flames = LIGHTS.map(|c| meshes.add(ug_view::mesh(flame(c))));
    let shines = LIGHTS.map(|c| meshes.add(ug_view::mesh(shine(c))));
    let owners = COLOURS.map(|c| (meshes.add(ug_view::mesh(flame(c))), meshes.add(ug_view::mesh(shine(c)))));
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
            to.spawn((Mesh3d(brass.clone()), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Flame, Mesh3d(flames[0].clone()), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Shine, Mesh3d(shines[0].clone()), MeshMaterial3d(paints.spark.clone()), piece()));
        });
    commands
        .spawn((
            Lantern,
            Companion,
            Transform::default(),
            Visibility::default(),
            Glow { colour: Color::srgb_u8(0xFF, 0xB8, 0x68), reach: REACH * SMALLER, power: 0.0, flicker: 0.12 },
        ))
        .with_children(|to| {
            to.spawn((Companion, Mesh3d(brass), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Companion, Flame, Mesh3d(owners[0].0.clone()), MeshMaterial3d(paints.glow.clone()), piece()));
            to.spawn((Companion, Shine, Mesh3d(owners[0].1.clone()), MeshMaterial3d(paints.spark.clone()), piece()));
        });
    commands.insert_resource(Flames { flames, shines, owners });
}

/// Room for the tallest of what a hand holds in the air, and how heavy it is: the lantern hangs lower for it.
fn load(game: &Game, hand: &[CreatureId]) -> (f32, f32) {
    let tall = hand
        .iter()
        .filter_map(|id| game.sim.creatures.get(*id))
        .filter(|c| c.driver == Driver::Hand)
        .map(|c| height(game, c))
        .fold(0.0, f32::max);
    (tall, (hand.len() as f32).min(8.0))
}

/// Where a lantern hangs and how it swings: its middle over `ground`, lower for what hangs in its hand (`load`).
fn sway(s: &mut Swing, t: f32, dt: f32, ground: Vec3, load: (f32, f32), look: Look) -> Transform {
    let (tall, weight) = load;
    let want = ground + Vec3::Y * (LIFT * look.lift + (tall - 0.4).max(0.0) - weight * 0.03);
    if !s.there || (look.soft > 0.0 && s.at.distance(want) > JUMP) {
        (s.at, s.speed, s.there) = (want, Vec2::ZERO, true);
    }
    let before = s.at;
    s.at = if look.soft > 0.0 {
        s.at.lerp(want, 1.0 - (-dt / look.soft).exp())
    } else {
        // At the mouse at once, but softly over the edges of blocks.
        Vec3::new(want.x, s.at.y + (want.y - s.at.y) * (1.0 - (-16.0 * dt).exp()), want.z)
    };
    let moved = Vec2::new(s.at.x - before.x, s.at.z - before.z) / dt;
    s.speed = s.speed.lerp(moved.clamp_length_max(30.0), 1.0 - (-14.0 * dt).exp());
    // It trails behind the hand and swings out when that stands still. Heavy things swing slowly and less.
    let (pull, brake) = (58.0 / (1.0 + weight * 0.12), 2.6);
    let behind = (s.speed * -0.028 / (1.0 + weight * 0.1)).clamp_length_max(0.6);
    for _ in 0..2 {
        let step = dt * 0.5;
        s.turning += ((behind - s.lean) * pull - s.turning * brake) * step;
        s.lean += s.turning * step;
    }
    s.lean = s.lean.clamp_length_max(0.9);
    let lean = s.lean + Vec2::new((t * 42.0).sin(), (t * 35.0).cos() * 0.5) * look.shake;
    let turn = Quat::from_rotation_z(lean.x) * Quat::from_rotation_x(-lean.y);
    // It turns round the upper end of the chain.
    let ring = Vec3::Y * CHAIN * look.size;
    Transform { translation: s.at + ring - turn * ring, rotation: turn, scale: Vec3::splat(look.size) }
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
    mut beside: ResMut<Beside>,
    eye: Query<&Transform, (With<Eye>, Without<Lantern>, Without<Piece>)>,
    mut roots: Query<(&mut Transform, &mut Glow, Has<Companion>), (With<Lantern>, Without<Piece>)>,
    mut pieces: Query<(&mut Visibility, &mut Transform, &mut Mesh3d, Has<Flame>, Has<Shine>, Has<Companion>), With<Piece>>,
    mut state: Local<[Swing; 2]>,
) {
    let Ok(eye) = eye.single() else { return };
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().clamp(0.001, 0.05));
    let [mine, theirs] = &mut *state;
    let playing = *mode == Mode::Play;
    let inside = eyes_of(&game).is_some();
    let ground = pointer.ground.filter(|_| playing && !inside && (!pointer.on_panel || drag.going()));
    let size = (rig.far / 24.0).clamp(0.6, 1.5);

    let which = match *tool {
        Tool::Cast(_) => 1,
        Tool::Sell => 2,
        _ => 0,
    };
    // Mine: over the mouse, or where the eyes are while one looks through a creature (then nothing is shown).
    let (mut own, mut shows, mut power) = (None, false, 0.0);
    if let Some(ground) = ground {
        let shake = (drag.scold * 2.0).min(1.0) * 0.4;
        own = Some(sway(mine, t, dt, ground, load(&game, game.hand()), Look { size, lift: size, soft: 0.0, shake }));
        shows = true;
        // `ug-terrain` has a lamp of its own over the mouse; this one only adds the colour of the tool, and a flash.
        let tint = if which == 0 { 0.0 } else { 0.7 };
        power = tint + shake * 2.5;
    } else {
        mine.there = false;
        if inside {
            own = Some(Transform::from_translation(eye.translation));
        }
    }

    // The other person's, while they have a hand over the land; in the colour of their keeper, and it shows anywhere.
    let owner = usize::from(game.me.0).min(OWNERS - 1);
    let other = if game.person == 0 { 1 } else { 0 };
    // Off for a moment (a panel, a look through eyes) it stays where it was, and glides on from there when it comes back.
    let (mut side, mut side_shows) = (None, false);
    if let Some(at) = game.beside().filter(|_| playing) {
        let look = Look { size: size * SMALLER, lift: size, soft: SOFT, shake: 0.0 };
        let hung = load(&game, game.mine().magic.hand_of(other));
        side = Some(sway(theirs, t, dt, place(at), hung, look));
        side_shows = true;
    }
    beside.set_if_neq(Beside(side_shows.then_some(theirs.at)));

    let roots_at = [own, side];
    let powers = [power, if side_shows { THEIRS } else { 0.0 }];
    let colours = [light(LIGHTS[which]), light(COLOURS[owner])];
    for (mut at, mut glow, companion) in &mut roots {
        let k = usize::from(companion);
        if let Some(to) = roots_at[k] {
            *at = to;
        }
        if glow.colour != colours[k] {
            glow.colour = colours[k];
        }
        glow.power = powers[k];
    }

    let shown = [shows, side_shows];
    let looks = [(&flames.flames[which], &flames.shines[which]), (&flames.owners[owner].0, &flames.owners[owner].1)];
    for (mut seen, mut spot, mut mesh, is_flame, is_shine, companion) in &mut pieces {
        let k = usize::from(companion);
        seen.set_if_neq(if shown[k] { Visibility::Inherited } else { Visibility::Hidden });
        if !shown[k] || !(is_flame || is_shine) {
            continue;
        }
        let Some(root) = roots_at[k] else { continue };
        let want = if is_flame { looks[k].0 } else { looks[k].1 };
        if mesh.0 != *want {
            mesh.0 = want.clone();
        }
        let flicker = (t * 13.0).sin() * 0.06 + (t * 29.0).sin() * 0.05;
        if is_flame {
            spot.scale = Vec3::new(1.0 - flicker * 0.5, 1.0 + flicker, 1.0 - flicker * 0.5);
        } else {
            spot.rotation = root.rotation.inverse() * eye.rotation;
            spot.scale = Vec3::splat(1.0 + flicker * 0.7);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_persons_lantern_hangs_as_high_as_mine() {
        let ground = Vec3::new(3.0, 0.0, 4.0);
        let size = 1.2;
        let mine = Look { size, lift: size, soft: 0.0, shake: 0.0 };
        let theirs = Look { size: size * SMALLER, lift: size, soft: SOFT, shake: 0.0 };
        let hang = |look| sway(&mut Swing::default(), 0.0, 0.016, ground, (0.0, 0.0), look);
        let (a, b) = (hang(mine), hang(theirs));
        assert!((a.translation.y - LIFT * size).abs() < 1e-4);
        assert!((b.translation.y - a.translation.y).abs() < 1e-4);
    }
}
