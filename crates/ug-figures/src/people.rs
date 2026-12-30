//! The creatures of the simulation on the screen: who is there, where, which way, how high, and what each does.

use crate::{
    actor::{Actor, Holder, enter, passed},
    cast::{Cast, Role},
    choice::{Clip, Gait, Memory, Want, choose},
    elbows::{self, Elbows},
    flesh::Skin,
    sight::Sight,
};
use bevy::prelude::*;
use ug_view::{Beside, Bodies, Body, Eye, Game, Mode, Options, Paints, Pointer, Rig, TILE, TownView, c, metres, place};

/// Feet of those in the hand of another keeper, over the floor.
const HANG: f32 = 1.15;
/// Most new models in one frame.
const DOORWAY: usize = 10;

/// What my side sees now.
#[derive(Resource, Default)]
pub struct Seen {
    sight: Sight,
    elbows: Elbows,
    tick: u32,
    round: u32,
    /// Where the other person's lantern was last, on the floor: the grip of their hand.
    theirs: Vec3,
}

/// A lantern that a hand hangs under: whose hand, where it is held on the floor, how high it hangs, and how it is moved.
#[derive(Clone, Copy)]
struct Lamp<'a> {
    hand: &'a [c::CreatureId],
    grip: Vec3,
    lamp: f32,
    pull: Vec3,
}

/// Beside [`Actor`] on a body: how it moves in the picture.
#[derive(Component)]
pub struct Moves {
    /// On the floor, without height.
    pub floor: Vec3,
    /// Over the floor.
    pub high: f32,
    /// Of the model, for this one.
    pub size: f32,
    pub tall: f32,
    pub wide: f32,
    /// Metres for a unit of the model: the stand-in is one high.
    stretch: f32,
    pub shown: bool,
    pub held: bool,
    fresh: bool,
    yaw: f32,
    lean: Vec2,
    pace: f32,
    drop: f32,
    /// Still to go from where the hand let it loose to where it is.
    slip: Vec3,
    /// Drawn so far from where it is, to leave room for others.
    aside: Vec2,
    swing: Vec2,
    swings: Vec2,
    /// Pressed together by a landing, 1 to 0.
    squash: f32,
    memory: Memory,
    /// What it looks like: frost comes and goes slowly.
    skin: Skin,
}
impl Moves {
    pub fn yaw(&self) -> f32 {
        self.yaw
    }
    pub fn lies(&self) -> bool {
        self.memory.lay
    }
}
/// Sinks into the floor and is gone.
#[derive(Component)]
pub struct Sinks(f32);

pub fn census(
    mut commands: Commands,
    game: Res<Game>,
    mode: Res<Mode>,
    cast: Res<Cast>,
    paints: Res<Paints>,
    mut bodies: ResMut<Bodies>,
    mut round: Local<Option<u32>>,
    actors: Query<(&Actor, &Moves)>,
    sinking: Query<Entity, With<Sinks>>,
) {
    if *mode == Mode::Title || *round != Some(game.round) {
        *round = Some(game.round);
        for (_, e) in bodies.0.drain() {
            commands.entity(e).despawn();
        }
        for e in &sinking {
            commands.entity(e).despawn();
        }
    }
    if *mode == Mode::Title {
        return;
    }
    bodies.0.retain(|id, e| {
        let old = actors.get(*e).ok();
        match game.sim.creatures.get(*id) {
            Some(now) if old.is_none_or(|(a, _)| a.kind == now.kind) => true,
            now => {
                // Those who were lying there sink; whoever left through a gate or door is simply gone.
                if now.is_none() && old.is_some_and(|(_, m)| m.shown && m.memory.lay) {
                    commands.entity(*e).remove::<Body>().insert(Sinks(0.0));
                } else {
                    commands.entity(*e).despawn();
                }
                false
            }
        }
    });
    let mut left = DOORWAY;
    for (id, who) in game.sim.creatures.iter() {
        if left == 0 {
            break;
        }
        if bodies.0.contains_key(&id) {
            continue;
        }
        let Some(part) = cast.part(who.kind) else { continue };
        let Some(e) = enter(&mut commands, &cast, &paints, who.kind, who.seed, Transform::from_translation(place(who.walk.at))) else {
            continue;
        };
        left -= 1;
        let wide = game.rules.kinds.get(usize::from(who.kind.0)).map_or(0.5, |k| metres(k.radius)).max(0.25);
        commands.entity(e).insert((
            Body(id),
            Moves {
                floor: place(who.walk.at),
                high: 0.0,
                size: 1.0,
                tall: part.height,
                wide,
                stretch: if matches!(part.role, Role::Missing) { part.height } else { 1.0 },
                shown: false,
                held: false,
                fresh: true,
                yaw: 0.0,
                lean: Vec2::ZERO,
                pace: 0.0,
                drop: 0.0,
                slip: Vec3::ZERO,
                aside: Vec2::ZERO,
                swing: Vec2::ZERO,
                swings: Vec2::ZERO,
                squash: 0.0,
                memory: Memory::default(),
                skin: Skin::default(),
            },
        ));
        bodies.0.insert(id, e);
    }
}

pub fn follow(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    cast: Res<Cast>,
    rig: Res<Rig>,
    pointer: Res<Pointer>,
    town: Res<TownView>,
    options: Res<Options>,
    beside: Option<Res<Beside>>,
    mut seen: ResMut<Seen>,
    mut grip: Local<Vec3>,
    mut frame: Local<u32>,
    eye: Single<&Transform, (With<Eye>, Without<Body>, Without<Holder>)>,
    mut people: Query<(&Body, &mut Transform, &mut Visibility, &mut Actor, &mut Moves)>,
    mut holders: Query<&mut Transform, (With<Holder>, Without<Body>)>,
) {
    if *mode == Mode::Title {
        return;
    }
    let (real, dt) = (time.delta_secs().min(0.05), passed(&time, *mode, &game));
    let sim = &game.sim;
    let now = sim.tick as f32 + game.part;
    *frame = frame.wrapping_add(1);
    if seen.round != game.round || sim.tick >= seen.tick + 5 || sim.tick < seen.tick {
        (seen.round, seen.tick) = (game.round, sim.tick);
        seen.sight.look(sim, &game.rules, game.me);
    }
    seen.elbows.turn();
    let before = *grip;
    if let Some(at) = pointer.ground {
        *grip = at;
    }
    let pull = if real > 0.0 { ((*grip - before) / real).clamp_length_max(14.0) } else { Vec3::ZERO };
    let hand = game.hand();
    // The lantern of `ug-control` hangs so high that the tallest fits under it; their heads are at its foot.
    // The same height for the hand of the other person, so that theirs hangs under their lantern as ours under ours.
    let tall = |k: c::KindId| cast.part(k).map_or(1.4, |p| p.height);
    let lamp_of = |hand: &[c::CreatureId]| {
        let tallest = hand.iter().filter_map(|id| sim.creatures.get(*id)).map(|c| tall(c.kind)).fold(0.0, f32::max);
        0.95 * (rig.far / 24.0).clamp(0.6, 1.5) + (tallest - 0.4).max(0.0)
    };
    let lamp = lamp_of(hand);
    // The other person's lantern, while it is there: their hand hangs under it as ours under ours.
    let beside = beside.and_then(|b| b.0);
    let before_theirs = seen.theirs;
    if let Some(at) = beside {
        seen.theirs = Vec3::new(at.x, 0.0, at.z);
    }
    let theirs_pull =
        if beside.is_some() && real > 0.0 { ((seen.theirs - before_theirs) / real).clamp_length_max(14.0) } else { Vec3::ZERO };
    let other_hand = game.mine().magic.hand_of(if game.person == 0 { 1 } else { 0 });
    let lamps = [
        Some(Lamp { hand, grip: *grip, lamp, pull }),
        beside.map(|_| Lamp { hand: other_hand, grip: seen.theirs, lamp: lamp_of(other_hand), pull: theirs_pull }),
    ];
    let (from, ahead) = (eye.translation, *eye.forward());
    // From this distance on every other frame is enough.
    let near = [16.0, 34.0, 60.0][usize::from(options.quality.min(2))];

    for (Body(id), mut spot, mut visible, mut actor, mut moves) in &mut people {
        let (Some(who), Some(part)) = (sim.creatures.get(*id), cast.part(actor.kind)) else { continue };
        let m = &mut *moves;
        let kind = game.rules.kinds.get(usize::from(who.kind.0));
        let flies = kind.is_some_and(|k| k.flies);
        m.size = (0.95 + (who.seed % 11) as f32 * 0.01) * (1.0 + 0.012 * f32::from(who.level.clamp(1, 10) - 1));

        // ---- Where
        let (was, at) = (place(who.walk.was), place(who.walk.at));
        let step = was.distance(at);
        let there = if step > TILE * 1.4 { at } else { was.lerp(at, game.part) };
        let blinked = m.floor.distance(there) > TILE * 1.4;
        let held_by = lamps.iter().flatten().find_map(|l| Some((l, l.hand.iter().position(|h| h == id)?)));
        if let Some((l, i)) = held_by {
            // The last one hangs in front, the others in a bunch round it.
            let nth = l.hand.len() - 1 - i;
            let turn = nth as f32 * 2.4;
            let aside = Vec3::new(turn.sin(), 0.0, turn.cos()) * if nth == 0 { 0.0 } else { 0.5 + 0.08 * nth as f32 };
            let goal = l.grip + aside;
            let quick = 1.0 - (-22.0 * real).exp();
            if !m.held {
                (m.held, m.swings, m.slip, m.drop) = (true, Vec2::new(2.0, 1.2), Vec3::ZERO, 0.0);
                m.aside = Vec2::ZERO;
            }
            m.floor = if m.fresh || m.floor.distance(goal) > 12.0 { goal } else { m.floor.lerp(goal, quick) };
            // The clip lifts them by another 0.3 m or so.
            let feet = (l.lamp - 0.3 - m.tall * m.size - 0.14 * (nth % 3) as f32).max(0.1);
            m.high += (feet - m.high) * (1.0 - (-12.0 * real).exp());
            // A pendulum: what the hand does, the feet do later.
            let push = Vec2::new(l.pull.x, l.pull.z) * 1.9;
            let force = -m.swing * 42.0 - m.swings * 3.2 - push;
            m.swings += force * real;
            m.swing = (m.swing + m.swings * real).clamp_length_max(0.95);
        } else {
            if m.held {
                m.held = false;
                m.slip = if blinked { Vec3::ZERO } else { m.floor - there };
                m.drop = 0.0;
            }
            m.slip *= (-9.0 * real).exp();
            // The rules know a foot; the shoulders of the tall ones are far wider.
            let r = m.wide.max(0.38 * m.tall) * m.size;
            let most = Elbows::gives(who, r);
            m.aside = match () {
                _ if most > 0.0 && blinked => Vec2::ZERO,
                _ if most > 0.0 => seen.elbows.aside(|x, z| elbows::open(sim, x, z), id.0, there, m.aside, r, most, dt),
                _ => m.aside * (-5.0 * dt).exp(),
            };
            m.floor = there + m.slip + Vec3::new(m.aside.x, 0.0, m.aside.y);
            if who.act != c::Act::Lie {
                seen.elbows.stands(id.0, m.floor, r, most > 0.0);
            }
            m.swing *= (-8.0 * real).exp();
            let others_hand = who.driver == c::Driver::Hand && sim.keepers.iter().any(|k| k.magic.holds(*id));
            let still = matches!(who.act, c::Act::Sleep | c::Act::Eat | c::Act::Lie | c::Act::Rise) || who.captive.is_some();
            let aim = match () {
                _ if others_hand => HANG,
                _ if flies && !still => {
                    let wave = (now * 0.12 + who.seed as f32 % 7.0).sin();
                    (if m.pace > 0.4 { 0.34 } else { 0.14 }) + 0.07 * wave
                }
                _ => 0.0,
            };
            if m.high > aim + 0.25 && !others_hand {
                m.drop += 16.0 * real;
                m.high -= m.drop * real;
                if m.high <= aim + 0.25 && m.drop > 2.0 {
                    (m.high, m.squash) = (aim, 1.0);
                }
            } else {
                m.drop = 0.0;
                m.high += (aim - m.high) * (1.0 - (-6.0 * real).exp());
            }
        }
        m.squash = (m.squash - real * 3.5).max(0.0);

        // ---- Which way
        let look = who.walk.look;
        if look != c::Pos::default() {
            let to = (look.x as f32).atan2(look.y as f32);
            let off = (to - m.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            if m.fresh || blinked {
                m.yaw = to;
            } else {
                let turn = off * (1.0 - (-11.0 * dt).exp());
                m.yaw += turn;
                // Leans into the bend, the flying ones more.
                let bank = if flies { 0.5 } else { 0.14 };
                let quick = 1.0 - (-7.0 * dt).exp();
                m.lean.x += (-off.clamp(-1.0, 1.0) * bank * (m.pace * 0.4).min(1.0) - m.lean.x) * quick;
            }
        }
        let pace = if step > TILE * 1.4 { 0.0 } else { step * c::HZ as f32 };
        m.pace += (pace - m.pace) * if m.fresh { 1.0 } else { 1.0 - (-14.0 * dt).exp() };

        // ---- What it does
        let gait = Gait { walk: part.gait.walk * m.size, run: part.gait.run * m.size, ..part.gait };
        let mut want = choose(who, id.0, now, m.pace, dt, &gait, &mut m.memory);
        if m.held {
            want = Want::round(Clip::Carried, 1.0);
        }
        actor.want = want;
        let goal = skin(who, now, options.calm, m.held || pointer.creature == Some(*id) && !pointer.on_panel);
        let slow = 1.0 - (-5.0 * real).exp();
        m.skin = Skin {
            cold: m.skin.cold + (goal.cold - m.skin.cold) * slow,
            grey: m.skin.grey + (goal.grey - m.skin.grey) * slow,
            lit: m.skin.lit + (goal.lit - m.skin.lit) * (slow * 2.5).min(1.0),
            ..goal
        };
        actor.skin = m.skin;

        // ---- Whether anybody sees it
        let mine = game.sim.company.friends(game.me, who.captive.map_or(who.keeper, |p| p.of));
        let tile = who.tile();
        let open = sim.map.at(i32::from(tile.x), i32::from(tile.y)).is_some_and(|t| game.sees(t)) && seen.sight.sees(sim, tile);
        // The town's map shows what the town believes, and it does not know them.
        m.shown = (m.held || mine || open) && rig.eyes != Some(*id) && !town.0;
        let wish = if m.shown { Visibility::Inherited } else { Visibility::Hidden };
        if *visible != wish {
            *visible = wish;
        }
        let to = m.floor + Vec3::Y - from;
        let far = to.length();
        let in_view = far < 6.0 || to.dot(ahead) > far * 0.6;
        actor.awake = m.shown && in_view && (far < near || (*frame).wrapping_add(id.0).is_multiple_of(2));

        // ---- Put it there
        // Whoever stands still wakes none of his bones.
        let there = Transform { translation: m.floor + Vec3::Y * m.high, rotation: Quat::from_rotation_y(m.yaw), scale: Vec3::ONE };
        spot.set_if_neq(there);
        if m.shown
            && let Ok(mut model) = holders.get_mut(actor.holder)
        {
            *model = bearing(who, m, now);
        }
        m.fresh = false;
    }
}

/// Swinging, breathing, drooping: what no clip has. In the axes of the body.
fn bearing(who: &c::Creature, m: &Moves, now: f32) -> Transform {
    let mut scale = Vec3::splat(m.size * m.stretch);
    let mut turn = Quat::from_rotation_z(m.lean.x);
    if m.swing != Vec2::ZERO {
        // The swing is in the axes of the world; it hangs from its top.
        let back = Quat::from_rotation_y(-m.yaw);
        turn = back * Quat::from_rotation_z(m.swing.x) * Quat::from_rotation_x(-m.swing.y) * back.inverse() * turn;
    }
    // Each blow shoves it back a little, the small ones more, whatever else it does.
    let since = (now - who.body.hurt_at as f32) / c::HZ as f32;
    if who.body.hurt_at > 0 && (0.0..0.3).contains(&since) && !m.memory.lay {
        let shove = (since / 0.05).min(1.0) * (1.0 - since / 0.3);
        turn *= Quat::from_rotation_x(-0.2 * shove / m.tall.clamp(0.8, 2.5));
    }
    let press = m.squash * m.squash * (m.squash * 9.0).cos();
    scale *= Vec3::new(1.0 + 0.14 * press, 1.0 - 0.22 * press, 1.0 + 0.14 * press);
    if m.memory.lay {
        scale.y *= 1.0 + 0.035 * (now * 0.13 + who.seed as f32 % 6.0).sin();
    } else if who.captive.is_some_and(|p| p.fate != c::Fate::Persuade) && !m.held {
        turn *= Quat::from_rotation_x(0.16);
        scale.y *= 0.95;
    }
    let top = Vec3::Y * m.tall * m.size;
    let hangs = if m.swing == Vec2::ZERO { Vec3::ZERO } else { top - turn * top };
    Transform { translation: hangs, rotation: turn, scale }
}

fn skin(who: &c::Creature, now: f32, calm: bool, lit: bool) -> Skin {
    // A short flash, brightest at the blow.
    let since = (now - who.body.hurt_at as f32) / c::HZ as f32;
    let flash = if who.body.hurt_at > 0 && since > -0.06 { (1.0 - since.max(0.0) / 0.2).max(0.0) } else { 0.0 };
    let grey = match who.captive {
        Some(p) if p.fate == c::Fate::Wither => (f32::from(p.done) / 1000.0 * 1.15).min(1.0),
        // Beaten: the colours belong to those who still fight.
        None if who.driver == c::Driver::Down => 0.9,
        _ => 0.0,
    };
    Skin {
        flash: flash * if calm { 0.35 } else { 1.0 },
        // The spell and the cold touch slow; mud and ink do too, and look the same.
        cold: if who.body.has(c::Status::Slow) { 1.0 } else { 0.0 },
        grey,
        lit: if lit { 1.0 } else { 0.0 },
        faint: who.body.has(c::Status::Unseen),
    }
}

pub fn sink(time: Res<Time>, mut commands: Commands, mut sinking: Query<(Entity, &mut Sinks, &mut Transform)>) {
    for (e, mut sinks, mut at) in &mut sinking {
        sinks.0 += time.delta_secs();
        at.translation.y -= time.delta_secs() * (0.3 + sinks.0);
        if sinks.0 > 1.2 {
            commands.entity(e).despawn();
        }
    }
}
