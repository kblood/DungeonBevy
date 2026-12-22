//! Few real lights for many glows: the nearest [`Glow`]s have them. What the player looks at is lit at once; only far away, at the
//! edge of the picture, does a light fade in and out when it changes hands.

use bevy::prelude::*;
use ug_contract::Keeper;
use ug_view::{Eye, Game, Glow, Options, Pointer, Rig, middle};

/// Real lights by quality: low, middle, high. With the lantern never more than 28.
const POOL: [usize; 3] = [10, 20, 27];
/// So many of them are only fading out.
const SPARE: usize = 3;
/// Lumens of a torch at the usual exposure of the camera, and of the keeper's lantern.
const TORCH: f32 = 105_000.0;
const LANTERN: f32 = 60_000.0;
/// Spells and explosions are over this: they cannot wait for their light.
const STRONG: f32 = 2.0;
/// Seconds between two looks at who is near.
const PAUSE: f32 = 0.2;

/// A real light and to whom it is lent.
#[derive(Component)]
pub struct Lent {
    to: Option<Entity>,
    /// Still among the nearest; else it fades and is free afterwards.
    wanted: bool,
    strength: f32,
    /// Remembered, so that it can fade when its glow is gone.
    last: Glow,
}
/// Follows the mouse.
#[derive(Component)]
pub struct Lantern;
/// The beating light of an Ember.
#[derive(Component)]
pub struct Heart(Keeper);

pub fn hang(mut commands: Commands) {
    let none = Glow { colour: Color::WHITE, reach: 6.0, power: 0.0, flicker: 0.0 };
    for _ in 0..POOL[2] {
        commands.spawn((
            Lent { to: None, wanted: false, strength: 0.0, last: none },
            PointLight { intensity: 0.0, range: 6.0, radius: 0.08, ..default() },
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.spawn((
        Lantern,
        PointLight { color: Color::srgb(1.0, 0.86, 0.66), intensity: LANTERN, range: 10.0, radius: 0.1, ..default() },
        Transform::from_xyz(0.0, 2.6, 0.0),
    ));
    for k in 0..4 {
        commands.spawn((Heart(Keeper(k)), none, Transform::default()));
    }
}

/// Two thuds and a rest, faster when the Ember is hurt.
pub fn beat(game: Res<Game>, time: Res<Time>, mut hearts: Query<(&Heart, &mut Glow, &mut Transform)>, mut phase: Local<[f32; 4]>) {
    for (heart, mut glow, mut at) in &mut hearts {
        let Some(tile) = game.sim.core(heart.0) else {
            glow.power = 0.0;
            continue;
        };
        let hurt = game.events.iter().any(|e| matches!(e, ug_contract::Event::CoreHit(k) if *k == heart.0));
        let p = &mut phase[usize::from(heart.0.0) % 4];
        *p = (*p + time.delta_secs() * if hurt { 1.6 } else { 0.55 }).fract();
        let thud = |from: f32| (1.0 - ((*p - from) / 0.16).abs()).max(0.0);
        let beat = thud(0.16) + 0.6 * thud(0.42);
        *glow = Glow {
            colour: Color::linear_rgb(1.0, 0.46 + 0.08 * beat, 0.17 + 0.05 * beat),
            reach: 12.0,
            power: 2.0 + 1.0 * beat,
            flicker: 0.08,
        };
        at.translation = middle(tile) + Vec3::Y * 2.6;
    }
}

/// A few times a second, and at once when the camera jumps or something flares up: who is nearest to what the player looks at?
pub fn lend(
    time: Res<Time>,
    options: Res<Options>,
    rig: Res<Rig>,
    game: Res<Game>,
    eye: Query<&GlobalTransform, With<Eye>>,
    glows: Query<(Entity, &Glow, &GlobalTransform)>,
    mut lent: Query<&mut Lent>,
    mut near: Local<Vec<(f32, Entity)>>,
    mut last: Local<(f32, Vec3, f32)>,
) {
    let focus = match (rig.eyes, eye.iter().next()) {
        (Some(_), Some(eye)) => eye.translation(),
        _ => rig.focus,
    };
    let (wait, from, far) = &mut *last;
    *wait -= time.delta_secs();
    let jumped = focus.distance(*from) > 3.0 || (rig.far - *far).abs() > 6.0;
    let flares = |g: &Glow, e: Entity| g.power > STRONG && lent.iter().all(|l| l.to != Some(e));
    if *wait > 0.0 && !jumped && !glows.iter().any(|(e, g, _)| flares(g, e)) {
        return;
    }
    (*wait, *from, *far) = (PAUSE, focus, rig.far);
    near.clear();
    for (entity, glow, at) in &glows {
        let at = at.translation();
        // One frame old at least, or it has no place yet; and nothing unseen gives itself away.
        if glow.power <= 0.0 || at == Vec3::ZERO || !game.inside(at).is_some_and(|t| game.sees(t)) {
            continue;
        }
        let far = at.distance(focus) - 2.0 * glow.power.min(4.0) - if glow.power > STRONG { 6.0 } else { 0.0 };
        if far < rig.far * 1.7 + 12.0 {
            near.push((far, entity));
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let count = POOL[usize::from(options.quality).min(2)];
    let most = count - SPARE;
    // Who has a light keeps it until somebody is clearly nearer.
    let limit = near.get(most).map_or(f32::MAX, |n| n.0);
    near.retain(|(far, entity)| *far < limit || (*far < limit + 2.5 && lent.iter().any(|l| l.to == Some(*entity))));
    near.truncate(most);

    for (nr, mut l) in lent.iter_mut().enumerate() {
        l.wanted = nr < count && l.to.is_some_and(|e| near.iter().any(|n| n.1 == e));
        if let Some(e) = l.to.filter(|_| l.wanted) {
            near.retain(|n| n.1 != e);
        }
    }
    for (far, e) in near.iter() {
        // The one that has faded most.
        let free = lent.iter_mut().take(count).filter(|l| !l.wanted).min_by(|a, b| a.strength.total_cmp(&b.strength));
        let Some(mut l) = free else { break };
        (l.to, l.wanted) = (Some(*e), true);
        l.strength = if jumped || *far < rig.far * 0.8 { 1.0 } else { 0.0 };
    }
}

pub fn shine(
    time: Res<Time>,
    options: Res<Options>,
    glows: Query<(&Glow, &GlobalTransform), Without<Lent>>,
    mut lent: Query<(&mut Lent, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let (t, step) = (time.elapsed_secs_wrapped(), time.delta_secs() * 4.0);
    for (nr, (mut l, mut light, mut at, mut visible)) in lent.iter_mut().enumerate() {
        match l.to.and_then(|e| glows.get(e).ok()) {
            Some((glow, place)) => {
                l.last = *glow;
                at.translation = place.translation();
            }
            None => l.wanted = false,
        }
        // One that is out and stays out is left alone.
        if !l.wanted && l.strength <= 0.0 && *visible == Visibility::Hidden {
            continue;
        }
        let goal = if l.wanted { 1.0 } else { 0.0 };
        l.strength += (goal - l.strength).clamp(-step, step);
        if l.strength <= 0.0 {
            l.to = None;
        }
        // Three waves that never meet: no two flames move alike.
        let n = nr as f32 * 1.7;
        let wave = (t * 9.1 + n).sin() * 0.4 + (t * 15.7 + n * 2.3).sin() * 0.3 + (t * 3.3 + n * 4.1).sin() * 0.3;
        let calm = if options.calm { 0.3 } else { 1.0 };
        let flicker = 1.0 - l.last.flicker * calm * (0.16 + 0.16 * wave);
        // Pure orange light turns every colour into orange; a little white leaves cloth, skin and stone their own.
        let c = l.last.colour.to_linear();
        let most = c.red.max(c.green).max(c.blue) * 0.16;
        light.color = Color::linear_rgb(c.red * 0.84 + most, c.green * 0.84 + most, c.blue * 0.84 + most);
        light.range = l.last.reach;
        light.intensity = TORCH * l.last.power * l.strength * flicker;
        visible.set_if_neq(if l.strength > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The keeper's lantern: over the place the mouse is on, a little behind it.
pub fn lantern(
    time: Res<Time>,
    options: Res<Options>,
    pointer: Res<Pointer>,
    rig: Res<Rig>,
    eye: Query<&GlobalTransform, With<Eye>>,
    mut lantern: Query<(&mut PointLight, &mut Transform), With<Lantern>>,
) {
    for (mut light, mut at) in &mut lantern {
        let goal = match (rig.eyes, eye.iter().next()) {
            (Some(_), Some(eye)) => Some(eye.translation() + Vec3::Y * 0.3),
            _ => pointer.ground.filter(|_| !pointer.on_panel).map(|p| Vec3::new(p.x, 3.4, p.z)),
        };
        if let Some(goal) = goal {
            let there = at.translation.lerp(goal, 1.0 - (-9.0 * time.delta_secs()).exp());
            if there.is_finite() {
                at.translation = there;
            }
        }
        let t = time.elapsed_secs_wrapped();
        light.intensity = LANTERN * (1.0 + 0.05 * (t * 7.3).sin() + 0.04 * (t * 12.9).sin());
        light.shadow_maps_enabled = options.quality >= 2;
    }
}
