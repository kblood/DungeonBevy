//! Shows what a click would do: one see-through mesh, made anew only when what it shows is another; a number beside it; and a turning
//! ring under whom a spell would hit and round gold (`ug-figures` has rings for all others).

use crate::{
    Live, eyes_of,
    outlines::{self, alpha, hue},
    point::height,
    signs::sign,
    plans::waits,
    solid,
    tools::{Drag, Task, aim, devices, rectangle, within},
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use ug_contract::{Creature, Device, Goods, ThingKind, Tile};
use ug_shape::{Ink, Shape, ink};
use ug_view::{Bodies, Body, Eye, Game, Paints, Pointer, TILE, Tool, WALL, between, metres, middle, place};

#[derive(Component)]
pub(crate) struct Marks;
#[derive(Component)]
pub(crate) struct Count;
#[derive(Component)]
pub(crate) struct Halo;

#[derive(Resource)]
pub(crate) struct Drawn {
    marks: Handle<Mesh>,
    count: Handle<Mesh>,
    /// For a spell and for gold.
    rings: [Handle<Mesh>; 2],
    key: Option<Key>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    tool: Tool,
    task: Option<Task>,
    from: Tile,
    to: Tile,
    /// Whether the mouse is on somebody one can take: then the tile stays plain.
    on_creature: bool,
    full_hand: bool,
    whom: Option<ug_contract::CreatureId>,
    /// The map and the gold move on under a still mouse.
    round: u32,
    beat: u32,
}
/// What to draw: shape, number and its colour.
#[derive(Default)]
struct Sketch {
    shape: Shape,
    text: String,
    bad: bool,
}

pub(crate) fn prepare(mut commands: Commands, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    // A mesh may not be empty; this one is hidden anyway.
    let nothing = || {
        let mut s = Shape::default();
        s.tri([Vec3::ZERO, Vec3::X * 0.001, Vec3::Z * 0.001], [0.0; 4]);
        ug_view::mesh(s)
    };
    let (marks, count) = (meshes.add(nothing()), meshes.add(nothing()));
    let rings = [hue::SPELL, hue::PLAIN].map(|c| {
        let mut s = Shape::default();
        outlines::dashes(&mut s, Vec3::ZERO, [0.86, 1.0], 36, 4, 6, [alpha(ink(c), 0.95); 2]);
        outlines::ring(&mut s, Vec3::ZERO, [0.35, 0.86], 24, [alpha(ink(c), 0.0), alpha(ink(c), 0.35)]);
        meshes.add(ug_view::mesh(s))
    });
    let ghost = || (MeshMaterial3d(paints.ghost.clone()), Visibility::Hidden, NoFrustumCulling, NotShadowCaster);
    commands.spawn((Marks, Mesh3d(marks.clone()), Transform::default(), ghost()));
    commands.spawn((Count, Mesh3d(count.clone()), Transform::default(), ghost()));
    commands.spawn((Halo, Mesh3d(rings[0].clone()), Transform::default(), ghost()));
    commands.insert_resource(Drawn { marks, count, rings, key: None });
}

pub(crate) fn marks(
    game: Res<Game>,
    live: Res<Live>,
    pointer: Res<Pointer>,
    tool: Res<Tool>,
    drag: Res<Drag>,
    mut drawn: ResMut<Drawn>,
    mut meshes: ResMut<Assets<Mesh>>,
    eye: Query<&Transform, (With<Eye>, Without<Count>)>,
    mut shape: Single<&mut Visibility, (With<Marks>, Without<Count>)>,
    mut count: Single<(&mut Visibility, &mut Transform), With<Count>>,
) {
    let at = if drag.going() { Some(drag.to) } else { pointer.tile };
    let Some(to) = at.filter(|_| live.on && eyes_of(&game).is_none()) else {
        shape.set_if_neq(Visibility::Hidden);
        count.0.set_if_neq(Visibility::Hidden);
        drawn.key = None;
        return;
    };
    let magic = &game.mine().magic;
    let key = Key {
        tool: *tool,
        task: drag.task,
        from: if drag.going() { drag.from } else { to },
        to,
        on_creature: pointer.creature.is_some_and(|id| mine(&game, id)),
        full_hand: !magic.hand.is_empty() || magic.hand_gold > 0,
        whom: pointer.creature.filter(|_| matches!(*tool, Tool::Cast(_))),
        round: game.round,
        beat: game.sim.tick / 10,
    };
    let empty = |s: &Shape| if s.is_empty() { Visibility::Hidden } else { Visibility::Inherited };
    if drawn.key != Some(key) {
        drawn.key = Some(key);
        let made = sketch(&game, &key);
        shape.set_if_neq(empty(&made.shape));
        if !made.shape.is_empty() {
            let _ = meshes.insert(&drawn.marks, ug_view::mesh(made.shape));
        }
        let colour = ink(if made.bad { hue::BAD } else { hue::PLAIN });
        count.0.set_if_neq(if made.text.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
        if !made.text.is_empty() {
            let _ = meshes.insert(&drawn.count, ug_view::mesh(sign(&made.text, colour)));
        }
    }
    if let Ok(eye) = eye.single() {
        let on = middle(to) + Vec3::Y * if solid(&game, to) { WALL } else { 0.4 };
        let far = eye.translation.distance(on);
        *count.1 = Transform {
            translation: on + eye.rotation * Vec3::new(0.05, -0.012, 0.0) * far + Vec3::Y * 0.3,
            rotation: eye.rotation,
            scale: Vec3::splat(far * 0.021),
        };
    }
}

fn mine(game: &Game, id: ug_contract::CreatureId) -> bool {
    game.sim.creatures.get(id).is_some_and(|c| c.keeper == game.me)
}
fn span(a: u8, b: u8) -> [f32; 2] {
    [f32::from(a.min(b)) * TILE, (f32::from(a.max(b)) + 1.0) * TILE]
}
fn square(t: Tile, by: f32) -> ([f32; 2], [f32; 2]) {
    let (x, z) = (span(t.x, t.x), span(t.y, t.y));
    ([x[0] + by, x[1] - by], [z[0] + by, z[1] - by])
}
const FLOOR: f32 = 0.05;
/// The tops of the blocks are lumpy; this clears the lumps.
const TOP: f32 = WALL + 0.28;

fn sketch(game: &Game, key: &Key) -> Sketch {
    let mut out = Sketch::default();
    let (s, w, me) = (&mut out.shape, &game.sim, game.me);
    let (x, z) = (span(key.from.x, key.to.x), span(key.from.y, key.to.y));
    let tiles = || rectangle(key.from, key.to);
    let on_floor = |t: Tile| if solid(game, t) { TOP } else { FLOOR };
    match key.tool {
        Tool::Hand if key.task.is_none() || key.from == key.to && !solid(game, key.to) => {
            let t = key.to;
            if key.on_creature {
                return out;
            }
            if solid(game, t) {
                let marked = w.map[t].marked.has(me);
                if marked || ug_land::markable(w, me, t) {
                    block(game, s, t, |o| o != t, ink(if marked { hue::UNDIG } else { hue::DIG }), 0.16);
                }
            } else {
                let (x, z) = square(t, 0.1);
                let lands = ug_magic::may_drop(w, me, t);
                let c = if key.full_hand { alpha(ink(if lands { hue::GOOD } else { hue::BAD }), 0.8) } else { alpha(ink(hue::PLAIN), 0.32) };
                outlines::corners(s, x, z, FLOOR, 0.07, 0.42, c);
                if key.full_hand {
                    outlines::plate(s, x, z, FLOOR, alpha(c, 0.14));
                }
            }
        }
        Tool::Hand => {
            let on = key.task == Some(Task::Mark(true));
            let c = ink(if on { hue::DIG } else { hue::UNDIG });
            let fits = |t: Tile| solid(game, t) && w.map[t].marked.has(me) != on && (!on || ug_land::markable(w, me, t));
            let mut count = 0;
            for t in tiles().filter(|t| fits(*t)) {
                block(game, s, t, |o| !(within(o, key.from, key.to) && fits(o)), c, 0.3);
                count += 1;
            }
            if key.from != key.to {
                outlines::frame(s, x, z, on_floor(key.from) + 0.03, 0.1, alpha(c, 0.95));
                out.text = count.to_string();
                out.bad = count == 0;
            }
        }
        Tool::Build(room) => {
            let (fit, cost) = ug_rooms::plan(w, &game.rules, me, room, key.from, key.to);
            let later = tiles().filter(|t| waits(game, *t, false)).count() as u32;
            out.bad = fit.is_empty() && later == 0 || cost > game.mine().stock.gold || !game.mine().knows(Goods::Room(room));
            let c = ink(if out.bad { hue::BAD } else { hue::GOOD });
            for t in tiles() {
                let (x, z) = square(t, 0.06);
                if fit.contains(&t) {
                    outlines::plate(s, x, z, on_floor(t), alpha(c, 0.26));
                    outlines::frame(s, x, z, on_floor(t) + 0.01, 0.05, alpha(c, 0.55));
                } else if waits(game, t, false) {
                    // Is dug and claimed first.
                    let c = ink(if out.bad { hue::BAD } else { hue::DIG });
                    outlines::plate(s, x, z, on_floor(t), alpha(c, 0.24));
                    outlines::frame(s, x, z, on_floor(t) + 0.01, 0.05, alpha(c, 0.5));
                } else {
                    cross(s, t, on_floor(t), ink(hue::BAD));
                }
            }
            let top = if tiles().any(|t| solid(game, t)) { TOP } else { FLOOR };
            outlines::frame(s, x, z, top + 0.03, 0.1, alpha(c, 0.95));
            let cost = cost + later * game.rules.room(room).cost;
            if cost > 0 {
                out.text = format!("${cost}");
            }
        }
        Tool::Sell => {
            let c = ink(hue::SELL);
            let mut back = 0;
            for t in tiles() {
                if let Some((_, room)) = w.room_at(t).filter(|(_, r)| r.owner == me) {
                    let cost = game.rules.room(room.kind).cost;
                    let (x, z) = square(t, 0.06);
                    outlines::plate(s, x, z, FLOOR, alpha(c, if cost > 0 { 0.34 } else { 0.08 }));
                    back += cost / 2;
                }
            }
            for (t, thing) in devices(w, me, key.from, key.to) {
                let (x, z) = square(t, 0.2);
                outlines::frame(s, x, z, FLOOR + 0.02, 0.12, alpha(c, 0.95));
                back += match thing {
                    ThingKind::Door { kind, .. } => game.rules.device(Device::Door(*kind)).cost / 2,
                    ThingKind::Trap { kind, .. } => game.rules.device(Device::Trap(*kind)).cost / 2,
                    ThingKind::Blueprint { what, .. } => game.rules.device(*what).cost,
                    _ => 0,
                };
            }
            outlines::frame(s, x, z, on_floor(key.to) + 0.03, 0.1, alpha(c, 0.95));
            if back > 0 {
                out.text = format!("+${back}");
            }
        }
        Tool::Place(what) => {
            let t = key.to;
            let row = game.rules.device(what);
            out.bad = ug_craft::fits(w, &game.rules, me, what, t).is_err();
            let c = ink(if out.bad { hue::BAD } else { hue::GOOD });
            let ((x, z), y) = (square(t, 0.06), on_floor(t));
            outlines::plate(s, x, z, y, alpha(c, 0.2));
            outlines::frame(s, x, z, y + 0.01, 0.08, alpha(c, 0.9));
            // A door stands across the way: walls east and west, the way goes north and south.
            let side = |dx: i32| w.map.at(i32::from(t.x) + dx, t.y.into()).is_none_or(|t| solid(game, t));
            outlines::device(s, what, middle(t) + Vec3::Y * y, !(side(-1) && side(1)), c);
            if row.radius > 0 && matches!(what, Device::Trap(_)) {
                reach(s, t, y, row.radius, c);
            }
            out.text = format!("${}", row.cost);
        }
        Tool::Cast(spell) => {
            let t = key.to;
            let good = aim(game, spell, t, key.whom);
            // One that needs a creature says so by the ring under it, not by red floor.
            let bad = good.is_err_and(|why| !matches!(why, ug_contract::Why::NotThere | ug_contract::Why::NotYours));
            let c = ink(if bad { hue::BAD } else { hue::SPELL });
            let ((x, z), y) = (square(t, 0.1), on_floor(t));
            outlines::corners(s, x, z, y, 0.09, 0.5, alpha(c, 0.9));
            let radius = game.rules.spell(spell).radius;
            if radius > 0 {
                reach(s, t, y, radius, c);
            } else {
                outlines::dashes(s, middle(t) + Vec3::Y * y, [0.55, 0.68], 24, 2, 3, [alpha(c, 0.8); 2]);
            }
        }
        Tool::Flag => {
            let (t, y) = (key.to, on_floor(key.to));
            let c = ink(hue::DIG);
            outlines::dashes(s, middle(t) + Vec3::Y * y, [0.7, 0.85], 24, 2, 3, [alpha(c, 0.9); 2]);
            outlines::flag(s, middle(t) + Vec3::Y * y, c);
        }
    }
    out
}

/// A block under the hand: its top, and those sides that can be seen. `edge` says whether a neighbour does not belong to it.
fn block(game: &Game, s: &mut Shape, t: Tile, edge: impl Fn(Tile) -> bool, c: Ink, a: f32) {
    let (x, z) = square(t, 0.0);
    outlines::plate(s, x, z, TOP, alpha(c, a));
    let (x, z) = square(t, 0.05);
    outlines::frame(s, x, z, TOP + 0.01, 0.06, alpha(c, 0.7));
    let open = [(0, -1), (1, 0), (0, 1), (-1, 0)]
        .map(|(dx, dy)| game.map().at(i32::from(t.x) + dx, i32::from(t.y) + dy).is_some_and(|o| edge(o) && !solid(game, o)));
    outlines::skirt(s, middle(t), open, alpha(c, a + 0.12));
}
/// Here not.
fn cross(s: &mut Shape, t: Tile, y: f32, c: Ink) {
    let c = alpha(c, 0.5);
    for turn in [1.0, -1.0] {
        let along = Vec3::new(0.32, 0.0, 0.32 * turn);
        let wide = Vec3::new(-0.05 * turn, 0.0, 0.05);
        let m = middle(t) + Vec3::Y * y;
        s.quad([m - along - wide, m - along + wide, m + along + wide, m + along - wide], c);
    }
}
fn reach(s: &mut Shape, t: Tile, y: f32, tiles: u8, c: Ink) {
    let r = (f32::from(tiles) + 0.5) * TILE;
    let m = middle(t) + Vec3::Y * y;
    outlines::ring(s, m, [r - 0.12, r], 64, [alpha(c, 0.8); 2]);
    outlines::ring(s, m, [r * 0.55, r - 0.12], 48, [alpha(c, 0.0), alpha(c, 0.2)]);
}

/// The ring turns slowly.
pub(crate) fn ring(
    time: Res<Time>,
    game: Res<Game>,
    live: Res<Live>,
    pointer: Res<Pointer>,
    tool: Res<Tool>,
    drawn: Res<Drawn>,
    bodies: Res<Bodies>,
    figures: Query<&Transform, (With<Body>, Without<Halo>)>,
    halo: Single<(&mut Transform, &mut Visibility, &mut Mesh3d), With<Halo>>,
) {
    let (mut at, mut seen, mut mesh) = halo.into_inner();
    let creature =
        pointer.creature.filter(|_| live.on && matches!(*tool, Tool::Cast(_))).and_then(|id| Some((id, game.sim.creatures.get(id)?)));
    let gold = pointer.thing.filter(|_| live.on).and_then(|id| game.sim.things.get(id)).filter(|t| matches!(t.kind, ThingKind::Gold(_)));
    let (foot, wide, which) = if let Some((id, c)) = creature {
        let foot = bodies.0.get(&id).and_then(|e| figures.get(*e).ok()).map(|t| t.translation);
        let foot = foot.unwrap_or_else(|| between(c.walk.was, c.walk.at, game.part));
        (
            foot,
            girth(&game, c),
            if c.keeper == game.me {
                0
            } else if c.captive.is_some() {
                2
            } else {
                1
            },
        )
    } else if let Some(gold) = gold {
        (place(gold.at), 0.55, 1)
    } else {
        seen.set_if_neq(Visibility::Hidden);
        return;
    };
    seen.set_if_neq(Visibility::Inherited);
    let breath = 1.0 + (time.elapsed_secs() * 4.0).sin() * 0.04;
    *at = Transform {
        translation: foot + Vec3::Y * 0.07,
        rotation: Quat::from_rotation_y(time.elapsed_secs() * 0.9),
        scale: Vec3::new(wide * breath, 1.0, wide * breath),
    };
    if mesh.0 != drawn.rings[which] {
        mesh.0 = drawn.rings[which].clone();
    }
}
fn girth(game: &Game, c: &Creature) -> f32 {
    (metres(game.rules.kind(c.kind).radius) * 1.35).max(height(game, c) * 0.3).clamp(0.45, 1.6)
}
