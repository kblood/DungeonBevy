//! Rooms drawn where the ground is not ready yet. The rectangle is remembered: its earth is marked for digging, and what is dug and
//! claimed gets built by itself, so nobody has to come back and draw it again. Only a memory of the hand: the world gets ordinary
//! orders, and a loaded game has forgotten it.

use crate::{
    Live,
    outlines::{self, alpha, hue},
    solid,
    tools::{rectangle, within},
};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use ug_contract::{Ground, HZ, NOBODY, Order, RoomKind, Tile};
use ug_shape::{Shape, ink};
use ug_view::{Game, Paints, TILE, WALL};

struct Drawing {
    room: RoomKind,
    from: Tile,
    to: Tile,
    /// Its marks are in the world a tick later.
    since: u32,
    /// Since when some of it could be built.
    ripe: Option<u32>,
}
#[derive(Resource, Default)]
pub(crate) struct Plans {
    all: Vec<Drawing>,
    /// Counts changes, for the picture.
    version: u32,
    last: u32,
    /// The game they are drawn in, [`Game::land`].
    land: u32,
}
/// So long the ready part waits for the rest.
const PATIENCE: u32 = 6 * HZ;

/// Whether a room can stand here once the workers have been: diggable earth, or floor that is nobody's. With `drawn` the earth must
/// still be marked: who takes the mark away takes the room away, too.
pub(crate) fn waits(game: &Game, t: Tile, drawn: bool) -> bool {
    let cell = &game.map()[t];
    if solid(game, t) {
        cell.marked.has(game.me) || !drawn && ug_land::markable(&game.sim, game.me, t)
    } else {
        cell.room.is_none() && matches!(cell.ground, Ground::Path | Ground::Land) && cell.owner == NOBODY
    }
}

impl Plans {
    pub fn clear(&mut self) {
        self.all.clear();
        self.version += 1;
    }
    /// The room is wanted here: gives the orders for now and keeps the rest in mind.
    pub fn draw(&mut self, game: &mut Game, room: RoomKind, from: Tile, to: Tile) {
        let later = game.mine().knows(ug_contract::Goods::Room(room)) && rectangle(from, to).any(|t| waits(game, t, false));
        let now = !ug_rooms::plan(&game.sim, &game.rules, game.me, room, from, to).0.is_empty();
        if later {
            if rectangle(from, to).any(|t| solid(game, t) && !game.map()[t].marked.has(game.me)) {
                game.order(Order::Mark { from, to, on: true });
            }
            self.all.retain(|p| (p.room, p.from, p.to) != (room, from, to));
            self.all.push(Drawing { room, from, to, since: game.sim.tick, ripe: None });
            self.version += 1;
        }
        // If nothing can come of it, the answer says why.
        if now || !later {
            game.order(Order::Build { room, from, to });
        }
    }
    /// Forgets what is drawn in the rectangle, and its digging, too; says whether there was any.
    pub fn wipe(&mut self, game: &mut Game, from: Tile, to: Tile) -> bool {
        let before = self.all.len();
        self.all.retain(|p| {
            let hit = rectangle(p.from, p.to).any(|t| within(t, from, to));
            if hit {
                game.order(Order::Mark { from: p.from, to: p.to, on: false });
            }
            !hit
        });
        self.version += u32::from(self.all.len() != before);
        self.all.len() != before
    }
    pub fn at(&self, game: &Game, t: Tile) -> bool {
        self.all.iter().any(|p| within(t, p.from, p.to)) && waits(game, t, true)
    }
}

/// Twice a second: what has become ready is built, as far as the gold goes.
pub(crate) fn fulfil(live: Res<Live>, mut game: ResMut<Game>, mut plans: ResMut<Plans>) {
    if plans.land != game.land {
        plans.land = game.land;
        plans.clear();
        plans.last = game.sim.tick;
        return;
    }
    // The same game sent anew by the host: the plans hold, but its clock may be a little behind.
    if live.new {
        plans.last = game.sim.tick;
        plans.version += 1;
        return;
    }
    let tick = game.sim.tick;
    if plans.all.is_empty() || tick < plans.last + HZ / 2 {
        return;
    }
    let mut orders = Vec::new();
    let plans = &mut *plans;
    plans.last = tick;
    plans.all.retain_mut(|p| {
        if tick < p.since + 3 {
            return true;
        }
        // At a table orders take a moment: nothing is judged, and nothing sent twice, while they are on the way.
        let pending = |o: &Order| match *o {
            Order::Mark { from, to, on: true } => (from, to) == (p.from, p.to),
            Order::Build { room, from, to } => (room, from, to) == (p.room, p.from, p.to),
            _ => false,
        };
        if game.shared() && game.ordered().any(pending) {
            return true;
        }
        let (fit, cost) = ug_rooms::plan(&game.sim, &game.rules, game.me, p.room, p.from, p.to);
        let waiting = rectangle(p.from, p.to).any(|t| waits(&game, t, true));
        if fit.is_empty() {
            p.ripe = None;
            return waiting;
        }
        let ripe = *p.ripe.get_or_insert(tick);
        if (!waiting || tick >= ripe + PATIENCE) && game.mine().stock.gold >= cost {
            orders.push(Order::Build { room: p.room, from: p.from, to: p.to });
            p.ripe = None;
            return waiting;
        }
        true
    });
    plans.version += 1;
    for order in orders {
        game.order(order);
    }
}

#[derive(Component)]
pub(crate) struct Sheet;

pub(crate) fn unroll(mut commands: Commands, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    let mut s = Shape::default();
    s.tri([Vec3::ZERO, Vec3::X * 0.001, Vec3::Z * 0.001], [0.0; 4]);
    let mesh = Mesh3d(meshes.add(ug_view::mesh(s)));
    let look = (MeshMaterial3d(paints.ghost.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster);
    commands.spawn((Sheet, mesh, look));
}

/// A green border round what is still to come.
pub(crate) fn show(
    game: Res<Game>,
    plans: Res<Plans>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<u32>,
    sheet: Single<(&Mesh3d, &mut Visibility), With<Sheet>>,
) {
    if *drawn == plans.version {
        return;
    }
    *drawn = plans.version;
    let (mesh, mut seen) = sheet.into_inner();
    let c = ink(hue::GOOD);
    let mut s = Shape::default();
    for p in &plans.all {
        for t in rectangle(p.from, p.to).filter(|t| waits(&game, *t, true)) {
            // Above the picks on the marked blocks.
            let y = if solid(&game, t) { WALL + 0.32 } else { 0.06 };
            let (x, z) = (f32::from(t.x) * TILE, f32::from(t.y) * TILE);
            outlines::plate(&mut s, [x, x + TILE], [z, z + TILE], y, alpha(c, 0.13));
            let line = alpha(c, 0.85);
            let w = 0.1;
            let edge = |dx: i32, dy: i32| {
                let (nx, ny) = (i32::from(t.x) + dx, i32::from(t.y) + dy);
                game.map().at(nx, ny).is_none_or(|o| !within(o, p.from, p.to))
            };
            if edge(0, -1) {
                outlines::plate(&mut s, [x, x + TILE], [z, z + w], y + 0.01, line);
            }
            if edge(0, 1) {
                outlines::plate(&mut s, [x, x + TILE], [z + TILE - w, z + TILE], y + 0.01, line);
            }
            if edge(-1, 0) {
                outlines::plate(&mut s, [x, x + w], [z, z + TILE], y + 0.01, line);
            }
            if edge(1, 0) {
                outlines::plate(&mut s, [x + TILE - w, x + TILE], [z, z + TILE], y + 0.01, line);
            }
        }
    }
    seen.set_if_neq(if s.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
    if !s.is_empty() {
        let _ = meshes.insert(&mesh.0, ug_view::mesh(s));
    }
}
