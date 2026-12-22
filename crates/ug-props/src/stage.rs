//! Turns items into entities and back. A group is a room, a tile's small things or one thing; it is drawn anew when its print changes.

use crate::item::{Item, Motion, Print};
use crate::kit::Parts;
use crate::models::Model;
use crate::motion::{Leaf, Moving, Sprung, Throb};
use crate::{layout, small, things};
use bevy::{light::NotShadowCaster, platform::collections::HashMap, prelude::*};
use ug_contract::{Event, Room, RoomId, ThingId, Tile};
use ug_view::{Game, Glow, Options, Paints, TownView, mesh};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Room(RoomId),
    Tile(Tile, u8),
    Thing(ThingId),
}
struct Drawn {
    print: u64,
    root: Entity,
    /// The last round of [`Stage::nr`] that wanted it.
    mark: u32,
}
#[derive(Clone, Copy)]
enum Paint {
    Solid,
    Metal,
    Glow,
    Water,
    Ghost,
    Spark,
}
struct Piece {
    mesh: Handle<Mesh>,
    paint: Paint,
    shadow: bool,
}
/// The top entity of a group.
#[derive(Component)]
pub(crate) struct Group;

#[derive(Resource, Default)]
pub(crate) struct Stage {
    round: Option<u32>,
    hidden: bool,
    /// When rooms and tiles are looked at again, in seconds.
    next: f32,
    nr: u32,
    models: HashMap<Model, Vec<Piece>>,
    drawn: HashMap<Key, Drawn>,
}

/// Rooms and tiles are compared twice a second, sooner when the ground has changed; things in every frame.
pub(crate) fn dress(
    mut commands: Commands,
    game: Res<Game>,
    paints: Res<Paints>,
    options: Res<Options>,
    town: Res<TownView>,
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut groups: Query<&mut Visibility, With<Group>>,
) {
    let stage = &mut *stage;
    let now = time.elapsed_secs();
    if stage.round != Some(game.round) {
        for (_, old) in stage.drawn.drain() {
            commands.entity(old.root).try_despawn();
        }
        (stage.round, stage.next) = (Some(game.round), 0.0);
    }
    if stage.hidden != town.0 {
        stage.hidden = town.0;
        for mut seen in &mut groups {
            *seen = shown(town.0);
        }
    }
    if game.events.iter().any(|e| matches!(e, Event::Tile(_) | Event::Built(..) | Event::Sold(..))) {
        stage.next = stage.next.min(now + 0.1);
    }
    stage.nr = stage.nr.wrapping_add(1);
    let mut maker = Maker { commands: &mut commands, paints: &paints, meshes: &mut meshes, now };
    let slow = now >= stage.next;
    if slow {
        stage.next = now + 0.5;
        for (id, room) in game.sim.rooms.iter() {
            let print = room_print(&game, room, options.quality);
            stage.want(Key::Room(id), print, &mut maker, || layout::furnish(game.map(), room, game.me, options.quality));
        }
        for wish in small::wishes(&game) {
            stage.want(Key::Tile(wish.tile, wish.layer), wish.print, &mut maker, || vec![wish.item]);
        }
    }
    for (id, thing) in game.sim.things.iter() {
        if let Some(print) = things::print(&game, thing) {
            stage.want(Key::Thing(id), print, &mut maker, || things::items(&game, id, thing));
        }
    }
    // What nobody wanted this time goes.
    let nr = stage.nr;
    stage.drawn.retain(|key, old| {
        let keep = old.mark == nr || (!slow && !matches!(key, Key::Thing(_)));
        if !keep {
            commands.entity(old.root).try_despawn();
        }
        keep
    });
}
fn shown(hidden: bool) -> Visibility {
    if hidden { Visibility::Hidden } else { Visibility::Inherited }
}

fn room_print(game: &Game, room: &Room, quality: u8) -> u64 {
    let mut p = Print::new().add(room.kind as u64).add(room.owner.0.into()).add(quality.into());
    let nr = |t: &Tile| u64::from(t.x) << 8 | u64::from(t.y);
    for t in &room.tiles {
        let mut open = u64::from(game.sees(*t));
        for side in game.map().around(*t) {
            let cell = &game.map()[side];
            open = open << 2 | u64::from(cell.ground.open()) << 1 | u64::from(cell.latch != ug_contract::Latch::None);
        }
        p = p.add(nr(t) << 32 | open);
    }
    for t in &room.spots {
        p = p.add(nr(t) | 1 << 20);
    }
    for t in &room.fittings {
        p = p.add(nr(t) | 1 << 21);
    }
    p.0
}

impl Stage {
    fn want(&mut self, key: Key, print: u64, maker: &mut Maker, items: impl FnOnce() -> Vec<Item>) {
        if let Some(old) = self.drawn.get_mut(&key) {
            old.mark = self.nr;
            if old.print == print {
                return;
            }
            maker.commands.entity(old.root).try_despawn();
        }
        let root = maker.commands.spawn((Group, Transform::IDENTITY, shown(self.hidden))).id();
        for item in items() {
            maker.spawn(&mut self.models, root, item);
        }
        self.drawn.insert(key, Drawn { print, root, mark: self.nr });
    }
}

struct Maker<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    paints: &'a Paints,
    meshes: &'a mut Assets<Mesh>,
    now: f32,
}
impl Maker<'_, '_, '_> {
    fn paint(&self, paint: Paint) -> Handle<StandardMaterial> {
        let p = self.paints;
        match paint {
            Paint::Solid => &p.solid,
            Paint::Metal => &p.metal,
            Paint::Glow => &p.glow,
            Paint::Water => &p.water,
            Paint::Ghost => &p.ghost,
            Paint::Spark => &p.spark,
        }
        .clone()
    }
    /// The first piece carries the place; the others hang on it.
    fn spawn(&mut self, models: &mut HashMap<Model, Vec<Piece>>, root: Entity, item: Item) {
        let pieces = models.entry(item.model).or_insert_with(|| pieces(item.model, self.meshes));
        let home = Transform { translation: item.at, rotation: Quat::from_rotation_y(item.yaw), scale: Vec3::splat(item.size) };
        let mut first = None;
        for piece in pieces.iter() {
            let (place, parent) = first.map_or((home, root), |first| (Transform::IDENTITY, first));
            let looks = (Mesh3d(piece.mesh.clone()), MeshMaterial3d(self.paint(piece.paint)), Visibility::Inherited);
            let mut new = self.commands.spawn((looks, place, ChildOf(parent)));
            if !piece.shadow {
                new.insert(NotShadowCaster);
            }
            first = first.or(Some(new.id()));
        }
        if let Some(first) = first {
            let mut first = self.commands.entity(first);
            match item.motion {
                Motion::Still => {}
                Motion::Leaf(door, side, bad) => {
                    first.insert(Leaf::new(door, side, bad, home));
                }
                Motion::Trap(trap, kind) => {
                    first.insert(Sprung::new(trap, kind, false, home));
                }
                Motion::Ready(trap, kind) => {
                    first.insert(Sprung::new(trap, kind, true, home));
                }
                motion => {
                    first.insert(Moving { motion, home, seed: item.at.x * 1.7 + item.at.z * 2.3 + item.yaw, born: self.now });
                }
            }
        }
        if let Some(lamp) = item.lamp {
            let colour = Color::linear_rgb(lamp.ink[0], lamp.ink[1], lamp.ink[2]);
            let glow = Glow { colour, reach: lamp.reach, power: lamp.power, flicker: lamp.flicker };
            let at = Transform::from_translation(item.at + Vec3::Y * lamp.up);
            let mut new = self.commands.spawn((glow, at, Visibility::Inherited, ChildOf(root)));
            if lamp.beat > 0.0 {
                new.insert(Throb { beat: lamp.beat, power: lamp.power });
            }
        }
    }
}

fn pieces(model: Model, meshes: &mut Assets<Mesh>) -> Vec<Piece> {
    let Parts { solid, metal, glow, water, ghost, spark } = model.build();
    let shadow = !model.flat();
    [
        (solid, Paint::Solid, shadow),
        (metal, Paint::Metal, shadow),
        (glow, Paint::Glow, false),
        (water, Paint::Water, false),
        (ghost, Paint::Ghost, false),
        (spark, Paint::Spark, false),
    ]
    .into_iter()
    .filter(|(shape, ..)| !shape.is_empty())
    .map(|(shape, paint, shadow)| Piece { mesh: meshes.add(mesh(shape)), paint, shadow })
    .collect()
}
