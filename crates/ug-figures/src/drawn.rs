//! Two meshes made anew in each frame: marks on the floor, and everything over heads and round bodies. Two draws for any number.

use crate::{
    actor::Actor,
    marks::{self, Ring, owner},
    muster::Stands,
    people::Moves,
    signs::{self, Pen, Thought},
    states::{self, Ailing},
    title::Walker,
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use ug_contract::{Act, Creature, Driver, Fate, Status};
use ug_shape::Shape;
use ug_view::{Body, Eye, Game, Mode, Pointer, WALL};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    Floor,
    Over,
}

pub fn sheets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let paint = StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, ..default() };
    for (sheet, paint) in [(Sheet::Floor, StandardMaterial { depth_bias: 2.0, ..paint.clone() }), (Sheet::Over, paint)] {
        commands.spawn((
            sheet,
            Mesh3d(meshes.add(ug_view::mesh(nothing()))),
            MeshMaterial3d(materials.add(paint)),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}
/// An empty mesh is more trouble than one with a triangle that nobody sees.
fn nothing() -> Shape {
    let mut s = Shape::default();
    for _ in 0..3 {
        marks::push(&mut s, Vec3::ZERO, [0.0; 4]);
    }
    s.corners.extend([0, 1, 2]);
    s
}

fn roomy((places, corners): (usize, usize)) -> Shape {
    let mut s = nothing();
    if places > 3 {
        let more = places + places / 4;
        s.places.reserve(more);
        s.normals.reserve(more);
        s.colours.reserve(more);
        s.corners.reserve(corners + corners / 4);
    }
    s
}

pub fn draw(
    game: Res<Game>,
    mode: Res<Mode>,
    time: Res<Time>,
    pointer: Res<Pointer>,
    mut meshes: ResMut<Assets<Mesh>>,
    eye: Single<&Transform, (With<Eye>, Without<Sheet>)>,
    people: Query<(&Body, &Moves)>,
    mut sheets: Query<(&Sheet, &Mesh3d, &mut Transform, &mut Visibility)>,
    mut order: Local<Vec<(f32, Entity)>>,
    bodies: Query<(Entity, &Moves), With<Body>>,
    mut room: Local<[(usize, usize); 2]>,
    muster: Query<(&Stands, &Transform, &InheritedVisibility), (Without<Sheet>, Without<Eye>)>,
    parade: Query<(&Actor, &Transform), (With<Walker>, Without<Sheet>, Without<Eye>)>,
) {
    let on = *mode != Mode::Title;
    // The buffers go to the graphics card for good; made at once as large as the last ones they never have to grow.
    let (mut floor, mut over) = (roomy(room[0]), roomy(room[1]));
    let from = eye.translation;
    let (ahead, right, up) = (*eye.forward(), *eye.right(), *eye.up());
    // See-through things are drawn far ones first, by the middle of their mesh: so rings come after the water and signs after rings.
    let (low, base) = (from + ahead * 6.0, from + ahead * 0.5);
    if on {
        order.clear();
        order.extend(bodies.iter().filter(|(_, m)| m.shown).filter_map(|(e, m)| {
            let to = m.floor - from;
            let far = to.length();
            (far < 90.0 && (far < 6.0 || to.dot(ahead) > far * 0.55)).then_some((far, e))
        }));
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (far, e) in order.iter() {
            let Ok((Body(id), m)) = people.get(*e) else { continue };
            let Some(who) = game.sim.creatures.get(*id) else { continue };
            let worker = game.rules.kinds.get(usize::from(who.kind.0)).is_some_and(|k| k.worker);
            let hover = pointer.creature == Some(*id) && !pointer.on_panel;
            // Its own beat, or all signs of a crowd would nod together.
            let t = time.elapsed_secs() + (who.seed % 100) as f32 * 0.37;
            let r = m.wide * m.size;
            let lies = m.lies();
            let keeper = who.captive.map_or(who.keeper, |c| c.of);
            let (at, ink) = (m.floor + Vec3::Y * 0.05 - low, owner(keeper));
            let foe = game.sim.foes(game.me, keeper);
            if lies && !hover && !game.sim.company.friends(game.me, keeper) {
                // Out of the fight: a ring says that somebody has to be reckoned with, unless he is a friend.
                marks::shadow(&mut floor, at, r, m.high, if *far < 14.0 { 28 } else { 18 });
            } else {
                marks::ring(&mut floor, &Ring { at, r, yaw: m.yaw(), high: m.high, ink, worker, foe, hover, far: *far });
            }
            let tall = m.tall * m.size * if lies { 0.45 } else { 1.0 };
            let feet = m.floor + Vec3::Y * m.high - base;
            for e in who.body.effects.iter().take(3) {
                states::draw(&mut over, &Ailing { at: feet, r, tall, t }, e.status);
            }
            // Signs grow with the distance, but slower than the world shrinks.
            let one = (far / 20.0).powf(0.6).clamp(0.45, 1.5);
            let mut head = feet + Vec3::Y * (tall + 0.22);
            // Behind a wall on the near side the signs rise until they are seen over it, with an arrow for who is hidden there.
            let clear = over_walls(&game, m.floor, from);
            if clear > m.high + tall * if worker { 0.7 } else { 0.5 } && (!lies || game.sim.company.friends(game.me, keeper)) {
                head.y = head.y.max(m.floor.y + clear - base.y);
                let big = if worker { 0.7 } else { 1.0 };
                signs::behind(&mut Pen { s: &mut over, at: head, right, up, one }, ink, big);
                head += up * (0.36 * big * one);
            }
            over_head(&mut Pen { s: &mut over, at: head, right, up, one }, &game, who, &Near { hover, far: *far, r, lies }, t);
        }
    }
    for (stands, at, seen) in &muster {
        let Some(kind) = game.rules.kinds.get(usize::from(stands.0.0)).filter(|_| on && seen.get()) else { continue };
        let r = ug_view::metres(kind.radius).max(0.25);
        let (at, ink) = (at.translation + Vec3::Y * 0.05, owner(ug_contract::Keeper(if kind.hero { 4 } else { 0 })));
        let far = at.distance(from);
        let ring = Ring { at: at - low, r, yaw: 0.0, high: 0.0, ink, worker: kind.worker, foe: kind.hero, hover: false, far };
        marks::ring(&mut floor, &ring);
    }
    for (actor, at) in &parade {
        let r = game.rules.kinds.get(usize::from(actor.kind.0)).map_or(0.4, |k| ug_view::metres(k.radius)).max(0.25);
        marks::shadow(&mut floor, at.translation + Vec3::Y * 0.03 - low, r * 1.15, 0.0, 28);
    }
    for (sheet, mesh, mut spot, mut visible) in &mut sheets {
        let on = on || *sheet == Sheet::Floor;
        let wish = if on { Visibility::Visible } else { Visibility::Hidden };
        if *visible != wish {
            *visible = wish;
        }
        if !on {
            continue;
        }
        let (at, shape) = if *sheet == Sheet::Floor { (low, &mut floor) } else { (base, &mut over) };
        spot.translation = at;
        let shape = std::mem::take(shape);
        room[usize::from(*sheet == Sheet::Over)] = (shape.places.len(), shape.corners.len());
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            *m = ug_view::mesh(shape);
        }
    }
}

/// How high over `floor` something must be to be seen over the walls between there and the eye; 0 in the open.
fn over_walls(game: &Game, floor: Vec3, eye: Vec3) -> f32 {
    // With the capstones, and a little air.
    let top = WALL + 0.2;
    let way = Vec2::new(eye.x - floor.x, eye.z - floor.z);
    let long = way.length();
    if eye.y <= top || long < 0.1 {
        return 0.0;
    }
    // A wall farther off than this hides nothing at all.
    let last = top / eye.y * long;
    let mut far = 0.15;
    while far < last {
        let at = Vec3::new(floor.x + way.x / long * far, 0.0, floor.z + way.y / long * far);
        let tile = ug_view::tile_at(at).and_then(|(x, z)| game.map().at(x, z));
        if tile.is_none_or(|t| !game.map()[t].ground.open()) {
            let part = far / long;
            return ((top - eye.y * part) / (1.0 - part)).max(0.0);
        }
        far += 0.15;
    }
    0.0
}

struct Near {
    hover: bool,
    far: f32,
    r: f32,
    lies: bool,
}
/// Nearer than this the player looks at single ones, and sees their levels.
const CLOSE: f32 = 9.0;
/// Seconds after the last blow for which the health is shown.
const SMARTS: f32 = 5.0;

fn over_head(pen: &mut Pen, game: &Game, who: &Creature, n: &Near, t: f32) {
    if let Some(p) = who.captive {
        signs::fate(pen, p.fate, f32::from(p.done) / 1000.0);
        if p.fate == Fate::Persuade {
            signs::laughs(pen, t);
        }
        return;
    }
    let hover = n.hover;
    let half = (0.22 + 0.42 * n.r).min(0.5);
    if n.lies {
        // Only my own can still be saved by me.
        let left = who.body.dies_at.saturating_sub(game.sim.tick) as f32 / game.rules.base.down.max(1) as f32;
        if who.driver == Driver::Down && (hover || game.sim.company.friends(game.me, who.keeper)) {
            signs::waits(pen, left, half);
        }
        return;
    }
    let share = who.body.share() as f32 / 100.0;
    // Bars only for the hurt: long enough to follow a fight, and as long as it is in danger.
    let ago = game.sim.tick.saturating_sub(who.body.hurt_at) as f32 / ug_contract::HZ as f32;
    let fresh = if who.body.hurt_at == 0 { 0.0 } else { (1.0 - (ago - SMARTS)).clamp(0.0, 1.0) };
    let alpha = match () {
        _ if hover => 1.0,
        _ if share >= 0.985 || who.act == Act::Sleep => 0.0,
        _ if share < 0.35 => 0.95,
        _ => 0.95 * fresh,
    };
    if alpha > 0.02 {
        signs::health(pen, share, owner(who.keeper), game.sim.foes(game.me, who.keeper), half, alpha, t);
    }
    if hover || (n.far < CLOSE && who.act != Act::Sleep) {
        signs::level(pen, who.level);
    }
    if who.act == Act::Sleep {
        signs::sleeps(pen, t);
        return;
    }
    let thought = match () {
        _ if who.body.has(Status::Fear) => Some(Thought::Afraid),
        // What goes on in the heads of others is their business.
        _ if who.keeper != game.me || who.act == Act::Eat || who.driver == Driver::Fight => None,
        _ if who.life.missed > 0 => Some(Thought::Unpaid),
        _ if who.life.mood < 250 && who.life.mood > 0 => Some(Thought::Angry),
        _ if who.life.hunger > 800 => Some(Thought::Hungry),
        _ if who.life.tired > 900 => Some(Thought::Tired),
        _ => None,
    };
    if let Some(what) = thought
        && (hover || what == Thought::Afraid || (t * 0.16).fract() < 0.55)
    {
        signs::thinks(pen, what, t);
    }
}
