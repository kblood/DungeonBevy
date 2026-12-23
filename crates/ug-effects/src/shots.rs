//! Shots under way: a body for those that have one, the tail behind it, and the way between hand and goal.

use crate::{flying::*, looks::*, pool::*, stage::*};
use bevy::prelude::*;
use ug_contract::{HZ, Source, ThingId, ThingKind};
use ug_view::{Game, Mode, Paints, Rig, TownView, between, mesh, metres, place};

/// The bodies of all shots, made once.
#[derive(Resource)]
pub struct Quiver(Vec<(Way, Handle<Mesh>, Coat)>);
#[derive(Component)]
pub struct Flying;

pub fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let all = BODIES.map(|way| {
        let (shape, coat) = body(way);
        (way, meshes.add(mesh(shape)), coat)
    });
    commands.insert_resource(Quiver(all.into()));
}

/// Takes note of a new shot. It starts at the bone of the one who sent it.
pub fn leaves(fx: &mut Effects, stage: &Stage, bones: &Bones, id: ThingId) {
    let Some(t) = stage.game.sim.things.get(id) else { return };
    let ThingKind::Shot { from, by, .. } = t.kind else { return };
    if fx.flights.contains_key(&id) {
        return;
    }
    let first = place(t.was);
    let (look, start, rolls) = match from {
        Source::Attack(kind, slot) => {
            let Some(look) = fx.looks.of(kind, slot) else { return };
            // The hand has moved on when the shot is only seen later, after a load.
            let hand = by.and_then(|by| stage.blow(&fx.looks, bones, by, slot, None, 0)).map(|b| b.from);
            let start = hand.filter(|h| Vec2::new(h.x - first.x, h.z - first.z).length() < 1.8).unwrap_or(first + Vec3::Y * 1.1);
            (look.clone(), start, false)
        }
        Source::Trap(kind) => (trap_look(kind), first + Vec3::Y * 0.6, kind == ug_contract::TrapKind::Boulder),
        Source::Spell(_) => return,
    };
    if stage.shows(first) {
        sparks_of_start(&mut fx.pool, &look, start);
    }
    fx.flights.insert(id, Flight { look, start, first, age: 0.0, entity: None, rolls });
}
fn sparks_of_start(p: &mut Pool, l: &Look, at: Vec3) {
    if !matches!(l.way, Way::Arrow | Way::Bolt | Way::Pebble | Way::Boulder | Way::Bomb) {
        crate::basics::flash(p, at, l.ink, 0.35);
    }
}

pub fn fly(
    mut commands: Commands,
    game: Res<Game>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    paints: Res<Paints>,
    quiver: Res<Quiver>,
    bones: Bones,
    town: Res<TownView>,
    mut fx: ResMut<Effects>,
    mut bodies: Query<(&mut Transform, &mut Visibility), With<Flying>>,
) {
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let fx = &mut *fx;
    for (id, t) in game.sim.things.iter() {
        if matches!(t.kind, ThingKind::Shot { .. }) && !t.gone {
            leaves(fx, &stage, &bones, id);
        }
    }
    let dt = fx.pool.dt;
    let p = &mut fx.pool;
    fx.flights.retain(|id, f| {
        let Some((t, to, speed)) = game.sim.things.get(*id).and_then(|t| match t.kind {
            ThingKind::Shot { to, speed, .. } if !t.gone => Some((t, to, speed)),
            _ => None,
        }) else {
            if let Some(e) = f.entity {
                commands.entity(e).despawn();
            }
            return false;
        };
        f.age += dt;
        let (floor, end) = (between(t.was, t.at, game.part), place(to));
        let far = f.first.distance(end).max(0.1);
        let u = (f.first.distance(floor) / far).clamp(0.0, 1.0);
        // Out of the hand it joins the straight way over the floor.
        let side = Vec3::new(f.start.x - f.first.x, 0.0, f.start.z - f.first.z) * (1.0 - u);
        let at = floor + side + Vec3::Y * height(f, u, far);
        let way = (end - f.first).normalize_or(Vec3::Z);
        let next = way * 0.4 + Vec3::Y * (height(f, u + 0.4 / far, far) - height(f, u, far));
        let speed = metres(speed) * HZ as f32;
        let go = next.normalize_or(Vec3::Z) * speed;
        let shown = stage.shows(at);
        if shown {
            tail(p, &f.look, at, go);
        }
        let flat = Vec3::new(go.x, 0.0, go.z).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_y(flat.x.atan2(flat.z));
        let turn = if f.rolls {
            turn * Quat::from_rotation_x(f.age * speed / 0.8)
        } else {
            let steep = (go.y / speed.max(0.1)).clamp(-1.0, 1.0).asin();
            turn * Quat::from_rotation_x(f.age * tumble(f.look.way) - steep)
        };
        let scale = if f.rolls { 1.8 } else { 1.25 };
        let pose = Transform { translation: at, rotation: turn, scale: Vec3::splat(scale) };
        let seen = if shown && !town.0 { Visibility::Inherited } else { Visibility::Hidden };
        match f.entity {
            Some(e) => {
                if let Ok((mut place, mut visible)) = bodies.get_mut(e) {
                    *place = pose;
                    visible.set_if_neq(seen);
                }
            }
            None => {
                let Some((_, shape, coat)) = quiver.0.iter().find(|b| b.0 == f.look.way) else { return true };
                let paint = match coat {
                    Coat::Solid => &paints.solid,
                    Coat::Metal => &paints.metal,
                    Coat::Glow => &paints.glow,
                };
                f.entity = Some(commands.spawn((Mesh3d(shape.clone()), MeshMaterial3d(paint.clone()), pose, seen, Flying)).id());
            }
        }
        true
    });
}
