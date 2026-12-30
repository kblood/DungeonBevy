//! Fills [`Pointer`]: what the mouse is on.

use crate::{Input, camera::FOV, eyes_of, pick::Beam, solid, tools::Drag};
use bevy::prelude::*;
use ug_contract::{Creature, CreatureId, Driver, ThingId, ThingKind, Tile};
use ug_view::{Bodies, Body, Eye, Game, Mode, Pointer, Screen, TownView, between, metres, middle, place, pos_at};

/// Height of a creature in metres; the sheet knows it, else a guess by its width.
pub(crate) fn height(game: &Game, c: &Creature) -> f32 {
    let sheet = game.sheets.get(usize::from(c.kind.0)).and_then(|s| s.as_ref());
    sheet.map_or_else(|| (metres(game.rules.kind(c.kind).radius) * 3.0).clamp(0.6, 2.2), |s| s.height.clamp(0.3, 2.4))
}

/// Tells the table where my hand is, every frame: the other person of my dungeon sees it there. Through the game's own method, so
/// that nobody who watches the game for changes is woken for it.
pub(crate) fn share(mut game: ResMut<Game>, mode: Res<Mode>, pointer: Res<Pointer>) {
    let over = (*mode == Mode::Play && eyes_of(&game).is_none() && !pointer.on_panel).then_some(pointer.ground).flatten();
    game.bypass_change_detection().point(over.map(pos_at));
}

pub(crate) fn point(
    game: Res<Game>,
    mode: Res<Mode>,
    screen: Res<Screen>,
    input: Input,
    bodies: Res<Bodies>,
    figures: Query<&Transform, With<Body>>,
    eye: Query<(&Transform, &Projection), With<Eye>>,
    drag: Res<Drag>,
    town: Res<TownView>,
    mut pointer: ResMut<Pointer>,
) {
    let on_panel = pointer.on_panel;
    let (from, say) = (pointer.from, pointer.say);
    *pointer = Pointer { on_panel, from, say, ..default() };
    let beam = || {
        let (at, lens) = eye.single().ok()?;
        let fov = if let Projection::Perspective(p) = lens { p.fov } else { FOV };
        let size = screen.size.as_vec2();
        let dot = input.mouse.0.filter(|_| size.min_element() > 0.0)?;
        Some(Beam::new(at.translation, at.rotation, fov, dot, size))
    };
    if *mode != Mode::Play || eyes_of(&game).is_some() {
        return;
    }
    let Some(beam) = beam() else { return };

    // While a rectangle is drawn the mouse stays on the level where it began: else the corner would jump at every edge.
    if let Some(level) = drag.level() {
        if let Some(at) = beam.at_height(level) {
            pointer.ground = Some(at);
            let (x, y) = ((at.x / ug_view::TILE).floor() as i32, (at.z / ug_view::TILE).floor() as i32);
            let map = game.map();
            pointer.tile = map.at(x.clamp(0, i32::from(map.w) - 1), y.clamp(0, i32::from(map.h) - 1));
        }
        return;
    }
    if on_panel {
        return;
    }
    let hit = beam.meet(|t| game.map().at(t.x, t.y).is_none_or(|t| solid(&game, t)));
    let Some((tile, at)) = hit else { return };
    pointer.ground = Some(at);
    pointer.tile = game.map().at(tile.x, tile.y);
    let far = at.distance(beam.from);
    // Workers dig close to the walls; whoever aims at the wall means the wall.
    let walls = diggable(&game, pointer.tile);
    // On the map of the town nobody is drawn, so nobody can be grabbed there either.
    pointer.creature = if town.0 { None } else { creature(&game, &beam, far, &bodies, &figures, walls) };
    if let Some(t) = pointer.tile
        && !solid(&game, t)
    {
        pointer.thing = thing(&game, t, at);
    }
}

/// Whether the mouse is on earth that can be marked.
fn diggable(game: &Game, tile: Option<Tile>) -> bool {
    tile.is_some_and(|t| solid(game, t) && ug_land::markable(&game.sim, game.me, t))
}

fn creature(
    game: &Game,
    beam: &Beam,
    far: f32,
    bodies: &Bodies,
    figures: &Query<&Transform, With<Body>>,
    walls: bool,
) -> Option<CreatureId> {
    let mut best = (1.0, None);
    for (id, c) in game.sim.creatures.iter() {
        if c.gone || c.driver == Driver::Hand {
            continue;
        }
        let feet = match bodies.0.get(&id).and_then(|e| figures.get(*e).ok()) {
            Some(t) => t.translation,
            // Whoever is not drawn is hidden, unless nobody is drawn at all.
            None if bodies.0.is_empty() && game.sees(c.tile()) => between(c.walk.was, c.walk.at, game.part),
            None => continue,
        };
        // Generous, because a small thing that runs is hard to hit.
        let kind = game.rules.kind(c.kind);
        let wide = metres(kind.radius).max(0.35) + if walls && kind.worker { -0.08 } else { 0.12 };
        let (miss, along) = beam.passes(feet, height(game, c));
        let share = miss / wide;
        if share < best.0 && along < far + 1.5 {
            best = (share, Some(id));
        }
    }
    best.1
}

/// Gold right under the mouse, else what stands on the tile.
fn thing(game: &Game, t: Tile, at: Vec3) -> Option<ThingId> {
    let mut gold = (0.8, None);
    let mut other = None;
    for (id, thing) in game.sim.things.iter().filter(|(_, t)| !t.gone) {
        match thing.kind {
            ThingKind::Gold(_) => {
                let d = place(thing.at).distance(at);
                if d < gold.0 {
                    gold = (d, Some(id));
                }
            }
            ThingKind::Shot { .. } | ThingKind::Cloud { .. } | ThingKind::Food | ThingKind::Corpse { .. } => {}
            ThingKind::Core { .. } | ThingKind::Gate => {
                // Three tiles wide.
                let d = (middle(t) - place(thing.at)).abs();
                if d.x.max(d.z) < 2.5 {
                    other = other.or(Some(id));
                }
            }
            _ if thing.at.tile() == t => other = Some(id),
            _ => {}
        }
    }
    gold.1.or(other)
}
