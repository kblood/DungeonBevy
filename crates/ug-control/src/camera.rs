//! Moves the camera: round a point on the floor, or in the head of a creature.

use crate::{Input, Live, eyes, eyes_of};
use bevy::{input::mouse::MouseScrollUnit, prelude::*, window::PrimaryWindow};
use ug_contract::{CreatureId, RoomKind};
use ug_view::{Eye, Game, LookAt, Mode, Options, Pointer, Rig, Screen, TILE, middle, place};

/// Angle of the height of the picture, from above and out of a head.
pub(crate) const FOV: f32 = 0.75;
const FOV_EYES: f32 = 1.2;
const NEAR: f32 = 0.1;
const NEAR_EYES: f32 = 0.04;
/// Metres from the focus.
const CLOSEST: f32 = 8.0;
const FARTHEST: f32 = 38.0;
/// Seconds of the flight into a head and out again.
const FLIGHT: f32 = 0.6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Spot {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub far: f32,
}
impl Spot {
    fn of(rig: &Rig) -> Spot {
        Spot { focus: rig.focus, yaw: rig.yaw, pitch: rig.pitch, far: rig.far }
    }
    fn stands(&self) -> Transform {
        let back = Quat::from_rotation_y(self.yaw) * Vec3::new(0.0, self.pitch.sin(), self.pitch.cos());
        Transform::from_translation(self.focus + back * self.far).looking_at(self.focus, Vec3::Y)
    }
}

#[derive(Resource, Default)]
pub(crate) struct View {
    /// Where the camera shall be; the rig follows softly.
    want: Spot,
    /// What this file left in the rig: anything else was put there by another, and is where it shall be from now on.
    wrote: Spot,
    glide: Vec2,
    at_edge: f32,
    mouse: Option<Vec2>,
    /// Goes from 1 to 0 while the camera flies from `from` to its new place.
    flight: f32,
    from: Transform,
    pub eyes: Option<CreatureId>,
    /// Where one looks through a creature: yaw and pitch, 0 is north and level.
    pub look: Vec2,
}
impl View {
    /// Into a creature or out of it.
    pub fn enter(&mut self, eyes: Option<CreatureId>, game: &Game) {
        if self.eyes == eyes {
            return;
        }
        self.flight = 1.0;
        if let Some(c) = eyes.and_then(|id| game.sim.creatures.get(id)) {
            // Its front is +z where yaw 0 looks along -z.
            self.look = Vec2::new((-c.walk.look.x as f32).atan2(-c.walk.look.y as f32), 0.0);
            self.want.focus = place(c.walk.at);
        }
        self.eyes = eyes;
    }
    pub fn go(&mut self, to: Vec3) {
        self.want.focus = Vec3::new(to.x, 0.0, to.z);
    }
}

/// Steeper from far away: a map; flatter when near: a stage. Never so steep that one sees only hats and tops of walls, never so flat
/// that the wall on the near side hides more than a tile of the room behind it.
fn tilt(far: f32) -> f32 {
    0.88 + 0.12 * ((far - CLOSEST) / (34.0 - CLOSEST)).clamp(0.0, 1.0)
}
fn inside(game: &Game, p: Vec3) -> Vec3 {
    let (w, h) = (f32::from(game.map().w) * TILE, f32::from(game.map().h) * TILE);
    Vec3::new(p.x.clamp(TILE.min(w * 0.5), (w - TILE).max(w * 0.5)), 0.0, p.z.clamp(TILE.min(h * 0.5), (h - TILE).max(h * 0.5)))
}
/// My Ember; without one, or in the arena, where most creatures are.
fn first_look(game: &Game) -> Spot {
    let core = game.sim.core(game.me).map(middle).filter(|_| game.level != "arena");
    let far = if game.level == "showcase" { 27.0 } else { 28.0 };
    let (focus, far) = core.map(|c| (c, far)).unwrap_or_else(|| {
        let all: Vec<Vec3> = game.sim.creatures.iter().map(|(_, c)| place(c.walk.at)).collect();
        if all.is_empty() {
            let (w, h) = (f32::from(game.map().w), f32::from(game.map().h));
            return (Vec3::new(w, 0.0, h) * TILE * 0.5, FARTHEST);
        }
        let mean = all.iter().sum::<Vec3>() / all.len() as f32;
        let wide = all.iter().map(|p| p.distance(mean)).fold(0.0, f32::max);
        (mean, (wide * 1.5).clamp(18.0, 30.0))
    });
    // The boards cover the lower edge, and with the way in for creatures in the picture one sees at once where to go.
    let gates = game.sim.rooms.iter().filter(|(_, r)| r.kind == RoomKind::Gate && core.is_some());
    let gates = gates.filter_map(|(_, r)| r.tiles.get(r.tiles.len() / 2)).filter(|t| game.sees(**t)).map(|t| middle(*t) - focus);
    let gate = gates.min_by(|a, b| a.length().total_cmp(&b.length())).filter(|g| g.length() < 30.0);
    let aside = gate.map_or(Vec3::Z, |g| g * 0.3);
    Spot { focus: inside(game, focus + aside), yaw: 0.0, pitch: tilt(far), far }
}

pub(crate) fn camera(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    screen: Res<Screen>,
    live: Res<Live>,
    input: Input,
    pointer: Res<Pointer>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut looks: MessageReader<LookAt>,
    mut rig: ResMut<Rig>,
    mut view: ResMut<View>,
    mut eye: Query<(&mut Transform, &mut Projection), With<Eye>>,
) {
    let dt = time.delta_secs().min(0.1);
    let Ok((mut at, mut lens)) = eye.single_mut() else { return };
    if *mode == Mode::Title {
        // The start screen has its own camera; it gets the usual lens back once.
        if rig.eyes.is_some() || view.eyes.is_some() {
            rig.eyes = None;
            view.eyes = None;
            focus_lens(&mut lens, 0.0);
        }
        looks.clear();
        return;
    }
    let view = &mut *view;
    if live.new {
        view.want = first_look(&game);
        view.eyes = None;
        view.flight = 0.0;
        view.glide = Vec2::ZERO;
        let start = Spot { far: view.want.far * 1.5, pitch: 1.05, ..view.want };
        (rig.focus, rig.yaw, rig.pitch, rig.far, rig.shake) = (start.focus, start.yaw, start.pitch, start.far, 0.0);
        looks.clear();
    } else if Spot::of(&rig) != view.wrote {
        view.want = Spot::of(&rig);
    }
    for l in looks.read() {
        view.go(l.0);
    }
    view.enter(eyes_of(&game), &game);
    rig.eyes = view.eyes;
    if let Some(c) = view.eyes.and_then(|id| game.sim.creatures.get(id)) {
        // So one comes out where it is, and lamps and minimap follow it.
        view.go(place(c.walk.at));
    }

    if view.eyes.is_none() && live.on {
        let focused = window.is_some_and(|w| w.focused);
        steer_rig(view, &rig, &input, &pointer, &screen, options.edge_scroll && focused && !screen.automatic, dt);
    }
    if *mode == Mode::Over && !options.calm {
        view.want.yaw += 0.05 * dt;
    }
    view.want.focus = inside(&game, view.want.focus);
    let k = 1.0 - (-11.0 * dt).exp();
    rig.focus = rig.focus.lerp(view.want.focus, k);
    rig.yaw += (view.want.yaw - rig.yaw) * k;
    rig.pitch += (view.want.pitch - rig.pitch) * k * 0.6;
    rig.far += (view.want.far - rig.far) * k * 0.6;
    view.wrote = Spot::of(&rig);

    view.flight = (view.flight - dt / FLIGHT).max(0.0);
    let ease = view.flight * view.flight * (3.0 - 2.0 * view.flight);
    let mut to = match view.eyes.and_then(|id| game.sim.creatures.get(id)) {
        Some(c) => eyes::stands(&game, c, view.look, time.elapsed_secs(), options.calm),
        None => view.wrote.stands(),
    };
    if view.flight > 0.0 {
        to.translation = to.translation.lerp(view.from.translation, ease);
        to.rotation = to.rotation.slerp(view.from.rotation, ease);
    } else {
        view.from = to;
    }
    focus_lens(&mut lens, if view.eyes.is_some() { 1.0 - ease } else { ease });

    if rig.shake > 0.0 {
        if !options.calm {
            let (t, by) = (time.elapsed_secs(), rig.shake.min(1.5) * 0.28);
            let off = Vec3::new((t * 47.0).sin() + (t * 71.0).sin() * 0.5, (t * 53.0).sin() + (t * 83.0).cos() * 0.5, 0.0) * by;
            to.translation += to.rotation * off;
            to.rotation *= Quat::from_rotation_z((t * 41.0).sin() * by * 0.03);
        }
        let left = rig.shake.min(1.5) * (-5.0 * dt).exp();
        rig.shake = if left < 0.005 { 0.0 } else { left };
    }
    *at = to;
}

/// 0 is the lens over the dungeon, 1 that in a head.
fn focus_lens(lens: &mut Mut<Projection>, eyes: f32) {
    let (fov, near) = (FOV + (FOV_EYES - FOV) * eyes, NEAR + (NEAR_EYES - NEAR) * eyes);
    let same = matches!(&**lens, Projection::Perspective(p) if (p.fov - fov).abs() < 1e-4 && (p.near - near).abs() < 1e-4);
    if !same && let Projection::Perspective(p) = &mut **lens {
        (p.fov, p.near) = (fov, near);
    }
}

fn steer_rig(view: &mut View, rig: &Rig, input: &Input, pointer: &Pointer, screen: &Screen, edges: bool, dt: f32) {
    use KeyCode::*;
    let mouse = input.mouse.0;
    let middle = input.buttons.pressed(MouseButton::Middle);
    let axis = |more: [KeyCode; 2], less: [KeyCode; 2]| f32::from(input.any(more)) - f32::from(input.any(less));
    let mut go = if input.ctrl() {
        Vec2::ZERO
    } else {
        Vec2::new(axis([KeyD, ArrowRight], [KeyA, ArrowLeft]), axis([KeyW, ArrowUp], [KeyS, ArrowDown]))
    };
    if go == Vec2::ZERO
        && edges
        && !middle
        && let Some(p) = mouse
    {
        let (size, rim) = (screen.size.as_vec2(), 5.0);
        let side = |v: f32, whole: f32| {
            if v < rim {
                -1.0
            } else if v >= whole - rim {
                1.0
            } else {
                0.0
            }
        };
        let edge = Vec2::new(side(p.x, size.x), -side(p.y, size.y));
        // Not for a mouse that only passes on its way out of the window.
        view.at_edge = if edge == Vec2::ZERO { 0.0 } else { view.at_edge + dt };
        if view.at_edge > 0.15 {
            go = edge;
        }
    } else {
        view.at_edge = 0.0;
    }
    let speed = (5.0 + rig.far * 0.75) * if input.shift() { 2.0 } else { 1.0 };
    view.glide = view.glide.lerp(go.normalize_or_zero() * speed, 1.0 - (-14.0 * dt).exp());
    let turn = Quat::from_rotation_y(rig.yaw);
    view.want.focus += turn * Vec3::new(view.glide.x, 0.0, -view.glide.y) * dt;
    view.want.yaw += (f32::from(input.keys.pressed(KeyQ)) - f32::from(input.keys.pressed(KeyE))) * 1.9 * dt;

    if middle
        && !pointer.on_panel
        && let (Some(now), Some(last)) = (mouse, view.mouse)
    {
        let by = now - last;
        if input.ctrl() {
            view.want.yaw -= by.x * 0.005;
            view.want.pitch = (view.want.pitch + by.y * 0.004).clamp(0.5, 1.45);
        } else {
            // The floor sticks to the mouse.
            let metres = 2.0 * rig.far * (FOV * 0.5).tan() / screen.size.y.max(1) as f32;
            view.want.focus += turn * Vec3::new(-by.x, 0.0, -by.y / rig.pitch.sin().max(0.4)) * metres;
        }
    }
    view.mouse = mouse;

    let lines = match input.scroll.unit {
        MouseScrollUnit::Line => input.scroll.delta.y,
        MouseScrollUnit::Pixel => input.scroll.delta.y / 60.0,
    };
    // A wheel is not on every keyboard; the keys zoom to the middle, for the mouse may be anywhere.
    let keyed = (f32::from(input.keys.pressed(PageUp)) - f32::from(input.keys.pressed(PageDown))) * 9.0 * dt;
    let wheel = if pointer.on_panel { 0.0 } else { lines };
    if wheel != 0.0 || keyed != 0.0 {
        let lines = wheel + keyed;
        let was = view.want.far;
        let far = (was * 0.87_f32.powf(lines.clamp(-6.0, 6.0))).clamp(CLOSEST, FARTHEST);
        view.want.pitch = (view.want.pitch + tilt(far) - tilt(was)).clamp(0.5, 1.45);
        view.want.far = far;
        // What is under the mouse stays there.
        if wheel != 0.0
            && let Some(g) = pointer.ground
        {
            let g = Vec3::new(g.x, 0.0, g.z);
            view.want.focus = g + (view.want.focus - g) * (far / was);
        }
    }
}
