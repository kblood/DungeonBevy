//! What moves: flames, the Ember, doors, traps. Only places change, never meshes.

use crate::item::Motion;
use bevy::prelude::*;
use std::f32::consts::TAU;
use ug_contract::{Event, Foe, Latch, ThingId, ThingKind, TrapKind};
use ug_view::{Game, Glow, Options, Rig, between};

#[derive(Component)]
pub(crate) struct Moving {
    pub motion: Motion,
    pub home: Transform,
    pub seed: f32,
    pub born: f32,
}
/// A lamp that beats with the Ember.
#[derive(Component)]
pub(crate) struct Throb {
    pub beat: f32,
    pub power: f32,
}
#[derive(Component)]
pub(crate) struct Leaf {
    door: ThingId,
    side: f32,
    bad: f32,
    home: Transform,
    /// 0 shut, 1 open; and to which side it opens.
    open: f32,
    way: f32,
    jolt: f32,
}
impl Leaf {
    pub fn new(door: ThingId, side: f32, bad: f32, home: Transform) -> Leaf {
        Leaf { door, side, bad, home, open: 0.0, way: 1.0, jolt: 0.0 }
    }
}
#[derive(Component)]
pub(crate) struct Sprung {
    trap: ThingId,
    kind: TrapKind,
    /// Only the lights that say that it is ready.
    eyes: bool,
    home: Transform,
    /// Seconds since it went off.
    since: f32,
    /// 0 to 1: how far it is ready again.
    ready: f32,
}
impl Sprung {
    pub fn new(trap: ThingId, kind: TrapKind, eyes: bool, home: Transform) -> Sprung {
        Sprung { trap, kind, eyes, home, since: 99.0, ready: 1.0 }
    }
}

/// Two thumps and a rest, 0 to 1.
fn thump(beats: f32) -> f32 {
    let p = beats.rem_euclid(1.0);
    let one = |at: f32| if p >= at { (-(p - at) * 11.0).exp() } else { 0.0 };
    (one(0.0) + 0.65 * one(0.27)).min(1.0)
}

fn pose(m: &Moving, now: f32) -> Transform {
    let (t, s) = (now + m.seed * 3.1, m.seed);
    let mut to = m.home;
    match m.motion {
        Motion::Pop => {
            let p = ((now - m.born) / 0.35).clamp(0.0, 1.0);
            // A little too large, then right.
            let over = 1.0 + 1.9 * (p - 1.0).powi(3) + 0.9 * (p - 1.0).powi(2);
            to.scale *= (0.4 + 0.6 * over).max(0.05);
        }
        Motion::Flame => {
            let (a, b) = ((t * 11.0).sin() * (t * 7.3).cos(), (t * 5.1).sin());
            to.scale *= Vec3::new(1.0 - 0.09 * a, 1.0 + 0.2 * a + 0.09 * b, 1.0 + 0.08 * b);
            to.rotation *= Quat::from_rotation_y(t * 0.9) * Quat::from_rotation_x(0.1 * b);
        }
        Motion::Bob(high) => {
            to.translation.y += high * (t * 1.3).sin();
            to.rotation *= Quat::from_rotation_y(0.25 * (t * 0.4).sin());
        }
        Motion::Float => {
            to.translation.y += 0.13 * (t * 2.0).sin();
            to.rotation *= Quat::from_rotation_y(t * 1.4);
        }
        Motion::Spin(by) => to.rotation *= Quat::from_rotation_y((t * by).rem_euclid(TAU)),
        Motion::Orbit(r, by) => {
            let a = m.home.rotation.to_euler(EulerRot::YXZ).0 + now * by;
            to.translation += Vec3::new(a.sin() * r, 0.16 * (t * 1.7).sin(), a.cos() * r);
            to.rotation = Quat::from_rotation_y(a * 2.0) * Quat::from_rotation_x(t * 0.6);
        }
        Motion::Beat(beat) => {
            to.scale *= 1.0 + 0.11 * thump(now * beat);
            to.translation.y += 0.07 * (now * 0.9).sin();
            to.rotation *= Quat::from_rotation_y(-now * 0.3);
        }
        Motion::Crust(beat) => {
            to.scale *= 1.0 + 0.055 * thump(now * beat - 0.05);
            to.translation.y += 0.07 * (now * 0.9).sin();
            to.rotation *= Quat::from_rotation_y(now * 0.16);
        }
        Motion::Rise(high) => {
            let p = (now * 0.22 + s * 0.37).rem_euclid(1.0);
            let a = s * 2.0 + p * 3.0;
            to.translation += Vec3::new(a.sin() * 0.3 * p, high * p, a.cos() * 0.3 * p);
            to.scale *= (p * (1.0 - p) * 4.0).max(0.01);
        }
        Motion::Breathe => {
            // Slowly up, quickly down.
            let p = (now * 0.55 + s).rem_euclid(1.0);
            let up = if p < 0.7 { p / 0.7 } else { 1.0 - (p - 0.7) / 0.3 };
            to.scale.y *= 0.35 + 0.85 * up * up * (3.0 - 2.0 * up);
        }
        Motion::Tickle => {
            to.rotation *= Quat::from_rotation_z(0.2 * (t * 9.0).sin() * (t * 0.8).sin().max(0.0) + 0.07 * (t * 1.4).sin());
            to.rotation *= Quat::from_rotation_y(0.2 * (t * 1.1).sin());
        }
        Motion::Sway => to.rotation *= Quat::from_rotation_z(0.02 * (t * 1.1).sin()) * Quat::from_rotation_x(0.016 * (t * 0.83).cos()),
        Motion::Roll(by) => to.rotation *= Quat::from_rotation_x((t * by).rem_euclid(TAU)),
        Motion::Swing(far) => to.rotation *= Quat::from_rotation_z(far * (t * 3.1).sin()),
        Motion::Gush => {
            to.scale *= Vec3::new(1.0 + 0.04 * (t * 5.3).sin(), 1.0 + 0.06 * (t * 7.9).sin() + 0.04 * (t * 3.1).sin(), 1.0 + 0.04 * (t * 6.1).cos());
            to.rotation *= Quat::from_rotation_y(0.1 * (t * 0.7).sin());
        }
        Motion::Drift => {
            to.translation += Vec3::new(0.11 * (t * 0.7).sin(), 0.0, 0.11 * (t * 0.53 + 1.0).cos());
            to.scale *= Vec3::new(1.0 + 0.07 * (t * 0.9).sin(), 1.0, 1.0 + 0.07 * (t * 1.1).cos());
        }
        Motion::Still | Motion::Leaf(..) | Motion::Trap(..) | Motion::Ready(..) => {}
    }
    to
}

/// Only what is near the camera's focus moves; on low quality only what lives.
pub(crate) fn stir(time: Res<Time>, rig: Res<Rig>, options: Res<Options>, mut all: Query<(&Moving, &mut Transform)>) {
    let now = time.elapsed_secs();
    let far = if options.quality == 0 { 18.0 } else { 26.0 } + rig.far;
    for (m, mut at) in &mut all {
        let near = m.home.translation.distance_squared(rig.focus) < far * far;
        let plain = matches!(m.motion, Motion::Sway | Motion::Bob(_) | Motion::Drift | Motion::Swing(_)) && options.quality == 0;
        if (near && !plain) || m.motion == Motion::Pop {
            let to = pose(m, now);
            if *at != to {
                *at = to;
            }
        }
    }
}
pub(crate) fn throb(time: Res<Time>, mut all: Query<(&Throb, &mut Glow)>) {
    for (t, mut glow) in &mut all {
        glow.power = t.power * (0.8 + 0.4 * thump(time.elapsed_secs() * t.beat));
    }
}

/// Doors open for friends who come near, away from them, and shake under blows.
pub(crate) fn doors(time: Res<Time>, game: Res<Game>, mut all: Query<(&mut Leaf, &mut Transform)>) {
    let step = time.delta_secs().min(0.1);
    for (mut leaf, mut at) in &mut all {
        let Some(door) = game.sim.things.get(leaf.door) else { continue };
        if game.events.iter().any(|e| matches!(e, Event::Hit { whom: Foe::Thing(id), .. } if *id == leaf.door)) {
            leaf.jolt = 1.0;
        }
        let tile = door.at.tile();
        let latch = game.map().at(i32::from(tile.x), i32::from(tile.y)).map_or(Latch::None, |t| game.map()[t].latch);
        let mut friend = None;
        if latch != Latch::Locked {
            friend = game.sim.crowd.near(door.at, 1450).find_map(|(id, _)| {
                let c = game.sim.creatures.get(id)?;
                let kin = game.sim.company.friends(c.keeper, door.owner) || c.captive.is_some_and(|k| k.of == door.owner);
                kin.then(|| between(c.walk.was, c.walk.at, game.part))
            });
        }
        if let Some(friend) = friend
            && leaf.open < 0.15
        {
            // The way through the door, whichever leaf this is: both must go to the same side.
            let through = leaf.home.rotation * Vec3::Z * leaf.side;
            leaf.way = if (friend - ug_view::place(door.at)).dot(through) >= 0.0 { 1.0 } else { -1.0 };
        }
        let want = if friend.is_some() { 1.0 } else { 0.0 };
        let speed = if friend.is_some() { 9.0 } else { 3.5 };
        let mut open = leaf.open + (want - leaf.open) * (1.0 - (-speed * step).exp());
        if (open - want).abs() < 0.002 {
            open = want;
        }
        leaf.open = open;
        leaf.jolt = if leaf.jolt < 0.02 { 0.0 } else { leaf.jolt * (-6.0 * step).exp() };
        let shake = leaf.jolt * 0.14 * (time.elapsed_secs() * 47.0).sin();
        let turn = Quat::from_rotation_y(open * leaf.way * leaf.side * 1.42 + shake + 0.07 * leaf.bad * leaf.side);
        let hang = Quat::from_rotation_z(-0.045 * leaf.bad) * Quat::from_rotation_x(0.03 * leaf.bad * leaf.side);
        let to = Transform { rotation: leaf.home.rotation * turn * hang, ..leaf.home };
        if *at != to {
            *at = to;
        }
    }
}

pub(crate) fn traps(time: Res<Time>, game: Res<Game>, mut all: Query<(&mut Sprung, &mut Transform)>) {
    let step = time.delta_secs().min(0.1);
    let now = time.elapsed_secs();
    for (mut s, mut at) in &mut all {
        let Some(thing) = game.sim.things.get(s.trap) else { continue };
        let ThingKind::Trap { shots, ready_at, .. } = thing.kind else { continue };
        s.since += step;
        if game.events.iter().any(|e| matches!(e, Event::TrapSprung(id, ..) if *id == s.trap)) {
            (s.since, s.ready) = (0.0, 0.0);
        }
        // Armed again during the last second of the wait; without shots left not at all.
        let armed = shots > 0 && ready_at <= game.sim.tick + ug_contract::HZ;
        let want = if armed { 1.0 } else { 0.0 };
        if s.since > 0.6 {
            s.ready += (want - s.ready).clamp(-step * 2.0, step * 1.4);
        }
        let (t, ready) = (s.since, s.ready);
        let mut to = s.home;
        if s.eyes {
            to.scale *= if ready > 0.95 { 1.0 } else { 0.001 };
            if *at != to {
                *at = to;
            }
            continue;
        }
        match s.kind {
            TrapKind::Gong => to.rotation *= Quat::from_rotation_x(0.6 * (t * 15.0).sin() * (-t * 1.3).exp()),
            TrapKind::Dart => to.scale *= Vec3::new(1.0, ready.max(0.01), ready.max(0.01)),
            TrapKind::Gas => {
                let puff = 0.62 * (-t * 1.6).exp();
                let live = 0.03 * (now * 2.1 + s.home.translation.x).sin();
                let full = 0.6 + 0.4 * ready;
                to.scale *= Vec3::new(1.0 + 0.45 * puff, (1.0 - puff + live) * full, 1.0 + 0.45 * puff);
            }
            TrapKind::Frost => {
                // Small crystals, until they shoot up and stay for a moment.
                let out = if t < 0.12 { t / 0.12 } else { (1.0 - (t - 1.6).max(0.0) / 1.2).clamp(0.0, 1.0) };
                let high = 0.32 + 0.25 * ready + 1.15 * out;
                to.scale *= Vec3::new(0.7 + 0.8 * out, high, 0.7 + 0.8 * out);
            }
            TrapKind::Boulder => {
                to.scale *= if t < 0.6 { 0.001 } else { ready.max(0.001) };
                to.rotation *= Quat::from_rotation_z(0.05 * (now * 1.2).sin() * ready);
            }
            TrapKind::Snap => {
                let shut = if t < 0.6 { (t / 0.07).min(1.0) } else { 1.0 - ready };
                to.rotation *= Quat::from_rotation_x(-1.42 * shut);
            }
        }
        if *at != to {
            *at = to;
        }
    }
}
