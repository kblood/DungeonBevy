//! Two meshes made anew in each frame: marks on the floor, and everything over heads and round bodies. Two draws for any number.

use crate::{
    marks::{self, Ring, owner},
    people::Moves,
    signs::{self, Pen, Thought},
    states::{self, Ailing},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use ug_contract::{Act, Creature, Driver, Fate, Status};
use ug_shape::Shape;
use ug_view::{Body, Eye, Game, Mode, Pointer};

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
            marks::ring(
                &mut floor,
                &Ring {
                    at: m.floor + Vec3::Y * 0.05 - low,
                    r,
                    yaw: m.yaw(),
                    high: m.high,
                    ink: owner(who.captive.map_or(who.keeper, |c| c.of)),
                    worker,
                    hover,
                },
            );
            let lies = m.lies();
            let tall = m.tall * m.size * if lies { 0.45 } else { 1.0 };
            let feet = m.floor + Vec3::Y * m.high - base;
            for e in who.body.effects.iter().take(3) {
                states::draw(&mut over, &Ailing { at: feet, r, tall, t }, e.status);
            }
            // Signs grow with the distance, but slower than the world shrinks.
            let one = (far / 20.0).powf(0.6).clamp(0.45, 1.5);
            let head = feet + Vec3::Y * (tall + 0.22);
            over_head(&mut Pen { s: &mut over, at: head, right, up, one }, &game, who, hover, lies, t);
        }
    }
    for (sheet, mesh, mut spot, mut visible) in &mut sheets {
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

fn over_head(pen: &mut Pen, game: &Game, who: &Creature, hover: bool, lies: bool, t: f32) {
    if let Some(p) = who.captive {
        signs::fate(pen, p.fate, f32::from(p.done) / 1000.0);
        if p.fate == Fate::Persuade {
            signs::laughs(pen, t);
        }
        return;
    }
    let share = who.body.share() as f32 / 100.0;
    let healed = who.act == Act::Sleep && share > 0.9;
    if hover || (share < 0.985 && !healed) {
        signs::health(pen, if lies { 0.0 } else { share }, owner(who.keeper), if lies { 0.6 } else { 1.0 });
        if hover || who.driver == Driver::Fight {
            signs::level(pen, who.level);
        }
    }
    if lies {
        return;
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
