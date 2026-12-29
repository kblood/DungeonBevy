//! Chunks on the screen: built anew when the map changes under them, a few each frame.

use crate::{
    build,
    look::{CHUNK, LampAt, Site, Spot},
    paint::{Flame, Halo, Stuff},
    town,
};
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    light::NotShadowCaster,
    prelude::*,
};
use ug_contract::{Ground as Soil, NOBODY, Order, RoomKind, Rumour, Tile};
use ug_shape::Shape;
use ug_view::{Game, Glow, Rig, TILE, TownView};

const LAYERS: usize = 7;
const MARKS: usize = 6;
/// Turns world metres into places of the painted grain; `None` for layers without a picture.
const GRAIN: [Option<f32>; LAYERS] = [Some(0.4), None, None, Some(0.2), Some(0.16), Some(0.2), None];
/// Chunks built in one frame once the game runs.
const EACH_FRAME: usize = 2;

/// All chunks hang under it.
#[derive(Component)]
pub struct Ground;

type Layer = Option<(Entity, Handle<Mesh>)>;
#[derive(Default)]
struct Chunk {
    /// Its first tile.
    x: i32,
    z: i32,
    old: bool,
    old_marks: bool,
    layers: [Layer; LAYERS],
    /// Lamps by place in eighths of a metre: one that stays keeps its entity and so its light.
    lamps: Vec<(IVec3, Entity)>,
}
#[derive(Resource, Default)]
pub struct Drawn {
    round: Option<u32>,
    w: i32,
    h: i32,
    wide: i32,
    spots: Vec<Spot>,
    chunks: Vec<Chunk>,
    root: Option<Entity>,
    row: i32,
}
/// The mark of mine that is ordered on this tile and not yet carried out, the newest order first. It shows at once.
fn ordered_mark(game: &Game, t: Tile) -> Option<bool> {
    game.ordered().rev().find_map(|order| match order {
        // The world skips a mark it would refuse, so the one before it counts: this is the same test.
        Order::Mark { from, to, on }
            if (from.x.min(to.x)..=from.x.max(to.x)).contains(&t.x)
                && (from.y.min(to.y)..=from.y.max(to.y)).contains(&t.y)
                && (!*on || markable(game, t)) =>
        {
            Some(*on)
        }
        _ => None,
    })
}

/// Whether the world takes a dig mark of mine here. The same test as `ug_land::markable`, which this crate cannot name.
fn markable(game: &Game, t: Tile) -> bool {
    let map = game.map();
    let cell = &map[t];
    if !cell.seen.has(game.me) {
        return t.x > 0 && t.y > 0 && t.x + 1 < map.w && t.y + 1 < map.h;
    }
    cell.ground.diggable() && (cell.ground != Soil::Wall || cell.owner == game.me)
}

/// What the tile looks like now: the world, and the dig marks that are ordered but not yet carried out.
fn look_now(game: &Game, t: Tile) -> Spot {
    let mut spot = Spot::of(&game.sim, t, game.me);
    if let Some(on) = ordered_mark(game, t) {
        spot.marked = on;
    }
    spot
}

impl Drawn {
    fn note(&mut self, game: &Game, t: Tile) {
        let nr = i32::from(t.y) * self.w + i32::from(t.x);
        let new = look_now(game, t);
        let Some(spot) = self.spots.get_mut(nr as usize) else { return };
        if *spot == new {
            return;
        }
        let only_mark = Spot { marked: new.marked, ..*spot } == new;
        *spot = new;
        // How far the look of a tile reaches: shades and softened edges, or only the rim of a mark.
        let reach = if only_mark { 1 } else { 2 };
        let (x, z) = (i32::from(t.x), i32::from(t.y));
        for b in (z - reach).max(0) / CHUNK..=(z + reach).min(self.h - 1) / CHUNK {
            for a in (x - reach).max(0) / CHUNK..=(x + reach).min(self.w - 1) / CHUNK {
                if let Some(chunk) = self.chunks.get_mut((b * self.wide + a) as usize) {
                    chunk.old |= !only_mark;
                    chunk.old_marks = true;
                }
            }
        }
    }
}

pub fn draw(
    mut commands: Commands,
    game: Res<Game>,
    rig: Res<Rig>,
    stuff: Res<Stuff>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<Drawn>,
) {
    let drawn = &mut *drawn;
    let map = game.map();
    let mut budget = EACH_FRAME;
    if drawn.round != Some(game.round) {
        if let Some(root) = drawn.root.take() {
            commands.entity(root).despawn();
        }
        let (w, h) = (i32::from(map.w), i32::from(map.h));
        let (wide, high) = ((w + CHUNK - 1) / CHUNK, (h + CHUNK - 1) / CHUNK);
        let chunk = |i: i32| Chunk { x: i % wide * CHUNK, z: i / wide * CHUNK, old: true, old_marks: true, ..Chunk::default() };
        let root = commands.spawn((Ground, Transform::default(), Visibility::default())).id();
        *drawn = Drawn {
            round: Some(game.round),
            w,
            h,
            wide,
            spots: map.tiles().map(|t| look_now(&game, t)).collect(),
            chunks: (0..wide * high).map(chunk).collect(),
            root: Some(root),
            row: 0,
        };
        budget = usize::MAX;
    } else {
        // Dig marks of mine show as soon as they are ordered: every tile of each ordered rectangle is looked at again.
        let rects: Vec<(Tile, Tile)> = game
            .ordered()
            .filter_map(|order| match order {
                Order::Mark { from, to, .. } => Some((*from, *to)),
                _ => None,
            })
            .collect();
        for (from, to) in rects {
            for y in from.y.min(to.y)..=from.y.max(to.y) {
                for x in from.x.min(to.x)..=from.x.max(to.x) {
                    if let Some(t) = map.at(i32::from(x), i32::from(y)) {
                        drawn.note(&game, t);
                    }
                }
            }
        }
        for event in &game.events {
            if let ug_contract::Event::Tile(t) = event {
                drawn.note(&game, *t);
            }
        }
        // Whatever no event told of is found within a second or two, a row each frame.
        if drawn.h > 0 {
            drawn.row = (drawn.row + 1) % drawn.h;
            for x in 0..drawn.w {
                if let Some(t) = map.at(x, drawn.row) {
                    drawn.note(&game, t);
                }
            }
        }
    }
    let Some(root) = drawn.root else { return };

    let middle = |c: &Chunk| Vec3::new((c.x + CHUNK / 2) as f32, 0.0, (c.z + CHUNK / 2) as f32) * TILE;
    let mut waiting: Vec<(f32, usize)> = (drawn.chunks.iter().enumerate())
        .filter(|(_, c)| c.old || c.old_marks)
        .map(|(i, c)| (middle(c).distance_squared(rig.focus), i))
        .collect();
    if budget < waiting.len() {
        waiting.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    let (w, h) = (drawn.w, drawn.h);
    for (_, i) in waiting.into_iter().take(budget) {
        let chunk = &mut drawn.chunks[i];
        let inside = |x: i32, z: i32| (0..w).contains(&x) && (0..h).contains(&z);
        let spots = &drawn.spots;
        let site = Site::new(chunk.x, chunk.z, |x, z| if inside(x, z) { spots[(z * w + x) as usize] } else { Spot::NOTHING });
        let at = middle(chunk);
        let mut set = |layer: usize, slot: &mut Layer, shape: Shape| {
            if shape.is_empty() {
                if let Some((entity, _)) = slot.take() {
                    commands.entity(entity).despawn();
                }
                return;
            }
            let mesh = to_mesh(shape, GRAIN[layer], at);
            if let Some((_, handle)) = slot {
                _ = meshes.insert(&*handle, mesh);
                return;
            }
            let handle = meshes.add(mesh);
            let paint = [&stuff.ground, &stuff.metal, &stuff.glow, &stuff.water, &stuff.lava, &stuff.glint, &stuff.marks][layer];
            let half = CHUNK as f32 * TILE / 2.0 + 0.6;
            let mut entity = commands.spawn((
                Mesh3d(handle.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_translation(at),
                Aabb::from_min_max(Vec3::new(-half, -1.2, -half), Vec3::new(half, 4.2, half)),
                NoAutoAabb,
                ChildOf(root),
            ));
            if layer > 1 {
                entity.insert(NotShadowCaster);
            }
            *slot = Some((entity.id(), handle));
        };
        if chunk.old {
            let parts = build::chunk(&site, inside);
            for (layer, shape) in [parts.solid, parts.metal, parts.glow, parts.water, parts.lava, parts.glint].into_iter().enumerate() {
                set(layer, &mut chunk.layers[layer], shape);
            }
            set(MARKS, &mut chunk.layers[MARKS], build::marks(&site));
            lamps(&mut commands, &stuff, root, &mut chunk.lamps, &parts.lamps);
        } else {
            set(MARKS, &mut chunk.layers[MARKS], build::marks(&site));
        }
        (chunk.old, chunk.old_marks) = (false, false);
    }
}

fn lamps(commands: &mut Commands, stuff: &Stuff, root: Entity, have: &mut Vec<(IVec3, Entity)>, want: &[LampAt]) {
    let key = |l: &LampAt| (l.at * 8.0).round().as_ivec3();
    have.retain(|(place, entity)| {
        let stays = want.iter().any(|l| key(l) == *place);
        if !stays {
            commands.entity(*entity).despawn();
        }
        stays
    });
    for l in want {
        if have.iter().all(|(place, _)| *place != key(l)) {
            let colour = Color::linear_rgb(l.ink[0], l.ink[1], l.ink[2]);
            let glow = Glow { colour, reach: l.reach, power: l.power, flicker: l.flicker };
            let looks = (Transform::from_translation(l.at), Visibility::Inherited);
            let mut lamp = commands.spawn((glow, looks, ChildOf(root)));
            if let Some(foot) = l.flame {
                let (home, seed) = (foot - l.at, l.at.x * 1.7 + l.at.z * 2.9);
                lamp.with_children(|lamp| {
                    let at = Transform::from_translation(home);
                    lamp.spawn((Flame(seed), Mesh3d(stuff.flame.clone()), MeshMaterial3d(stuff.glow.clone()), at, NotShadowCaster));
                    lamp.spawn((Halo { home, seed }, Mesh3d(stuff.halo.clone()), MeshMaterial3d(stuff.spark.clone()), at, NotShadowCaster));
                });
            }
            have.push((key(l), lamp.id()));
        }
    }
}

/// Places in the mesh are counted from `at`, so that see-through layers are sorted rightly.
fn to_mesh(mut shape: Shape, grain: Option<f32>, at: Vec3) -> Mesh {
    let places = grain.map(|by| build::grain_places(&shape, by));
    for p in &mut shape.places {
        *p = [p[0] - at.x, p[1] - at.y, p[2] - at.z];
    }
    let mesh = ug_view::mesh(shape);
    match places {
        Some(places) => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, places),
        None => mesh,
    }
}

/// The sheet of the town while the player looks at it.
#[derive(Resource, Default)]
pub struct Sheet {
    round: u32,
    known: Vec<Rumour>,
    entity: Option<(Entity, Handle<Mesh>)>,
}

/// What only the player knows: open ground he has seen that is his or nobody's, the rooms on it, and where his Ember burns.
fn mine(game: &Game) -> (Vec<town::Mine>, Vec<(RoomKind, town::Place)>, Option<town::Place>) {
    let (map, me) = (game.map(), game.me);
    let mates = map.mates_of(me);
    let tiles = map.tiles().map(|t| {
        let cell = &map[t];
        let own = mates.has(cell.owner) || cell.owner == NOBODY;
        if !own || !game.sees(t) || !cell.ground.open() || matches!(cell.ground, Soil::Water | Soil::Lava) {
            return town::Mine::No;
        }
        cell.room.and_then(|id| game.sim.rooms.get(id)).map_or(town::Mine::Floor, |r| town::Mine::Room(r.kind))
    });
    let place = |t: Tile| (i32::from(t.x), i32::from(t.y));
    let mut marks = Vec::new();
    for (_, r) in game.sim.rooms.iter().filter(|(_, r)| (mates.has(r.owner) || r.owner == NOBODY) && r.kind != RoomKind::Core) {
        // The tile nearest to the middle: a room may be bent.
        let n = r.tiles.len().max(1) as i32;
        let sum = r.tiles.iter().map(|t| place(*t)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let off = |t: &&Tile| (i32::from(t.x) * n - sum.0).pow(2) + (i32::from(t.y) * n - sum.1).pow(2);
        marks.extend(r.tiles.iter().min_by_key(off).map(|t| (r.kind, place(*t))));
    }
    (tiles.collect(), marks, game.sim.core(me).map(place))
}

/// In place of the ground: parchment. Drawn anew when a hero has brought home more, and not for every tile that is dug meanwhile.
pub fn town_map(
    mut commands: Commands,
    view: Res<TownView>,
    game: Res<Game>,
    stuff: Res<Stuff>,
    mut sheet: ResMut<Sheet>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ground: Query<&mut Visibility, With<Ground>>,
) {
    let wanted = if view.0 { Visibility::Hidden } else { Visibility::Inherited };
    for mut v in &mut ground {
        v.set_if_neq(wanted);
    }
    if !view.0 {
        if let Some((entity, _)) = sheet.entity.take() {
            commands.entity(entity).despawn();
        }
        return;
    }
    let known = &game.sim.town.known;
    if sheet.entity.is_some() && sheet.round == game.round && sheet.known == *known {
        return;
    }
    if let Some((entity, _)) = sheet.entity.take() {
        commands.entity(entity).despawn();
    }
    let (w, h) = (i32::from(game.map().w), i32::from(game.map().h));
    let (own, marks, ember) = mine(&game);
    let handle = meshes.add(ug_view::mesh(town::sheet(known, &own, &marks, ember, w, h)));
    let (low, high) = (Vec3::new(-3.0, -1.0, -3.0), Vec3::new(w as f32 * TILE + 3.0, 0.5, h as f32 * TILE + 3.0));
    let entity = commands
        .spawn((
            Mesh3d(handle.clone()),
            MeshMaterial3d(stuff.paper.clone()),
            Transform::default(),
            Aabb::from_min_max(low, high),
            NoAutoAabb,
            NotShadowCaster,
        ))
        .id();
    *sheet = Sheet { round: game.round, known: known.clone(), entity: Some((entity, handle)) };
}
