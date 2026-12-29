//! All effects side by side at one chosen moment, for pictures: nobody plays, nothing runs, each frame builds the same moment anew.
//! Automatic runs only (`--shots fx:<page>:<hundredths of a second after the hit>`, see `src/play.rs` of the program).

use crate::{areas, basics::*, breath, draw, flying, happenings as h, hits, hits::Blow, looks::*, paper::*, pool::*, spells, stage::Effects};
use bevy::prelude::*;
use std::f32::consts::PI;
use ug_contract::{Act, AttackKind, CreatureId, SpellKind, Status, TrapKind};
use ug_shape::{Ink, Shape};
use ug_view::Game;

/// Page and hundredths of a second after the hit. Pages 0 to 5: the attacks, two creatures a row; 6: spells; 7: all else; 8: the map that a hero takes home.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parade(pub Option<(u8, i16)>);

/// Far outside of every map; the floor under it is drawn by [`stand`].
pub const PLACE: Vec3 = Vec3::new(-120.0, 0.0, -120.0);
/// Attacks on a page.
const PER: usize = 18;
const STEP: f32 = 1.0 / 60.0;
const SPELLS: [SpellKind; 11] = [
    SpellKind::CallWorker,
    SpellKind::Possess,
    SpellKind::Reveal,
    SpellKind::Mend,
    SpellKind::Hurry,
    SpellKind::Ward,
    SpellKind::Spark,
    SpellKind::Firestorm,
    SpellKind::Frost,
    SpellKind::CaveIn,
    SpellKind::Dread,
];
const TRAPS: [TrapKind; 6] = [TrapKind::Gong, TrapKind::Dart, TrapKind::Gas, TrapKind::Frost, TrapKind::Boulder, TrapKind::Snap];

/// Columns, rows, and the size of one place in metres.
fn grid(page: u8) -> (usize, usize, Vec2) {
    match page {
        6 => (4, 3, Vec2::new(11.0, 9.0)),
        7 => (6, 5, Vec2::new(6.4, 5.0)),
        8 => (3, 2, Vec2::new(4.0, 4.0)),
        _ => (6, PER / 6, Vec2::new(5.8, 5.0)),
    }
}
/// How far the camera has to be to see a page.
pub fn far(page: u8) -> f32 {
    let (columns, _, size) = grid(page);
    columns as f32 * size.x * 0.82
}
fn spot(page: u8, nr: usize) -> Vec3 {
    let (columns, rows, size) = grid(page);
    let (x, z) = ((nr % columns) as f32 - (columns - 1) as f32 / 2.0, (nr / columns) as f32 - (rows - 1) as f32 / 2.0);
    PLACE + Vec3::new(x * size.x, 0.0, z * size.y)
}

pub(crate) fn show(parade: Option<Res<Parade>>, game: Res<Game>, mut was: Local<bool>, mut fx: ResMut<Effects>) {
    let now = parade.and_then(|p| p.0);
    if now.is_none() && !*was {
        return;
    }
    *was = now.is_some();
    let Effects { pool: p, looks, papers, .. } = &mut *fx;
    p.clear();
    papers.clear();
    let Some((page, moment)) = now else { return };
    if page == 8 {
        papers.push(sheet(f32::from(moment) / 100.0));
        return;
    }
    let (columns, rows, _) = grid(page);
    let (rich, most) = (p.rich, p.most);
    // The creatures of the player are the mine ones.
    let own = of_keeper(game.me);
    (p.rand, p.most, p.now) = (Rand(77), 30_000, 1.0);
    let end = f32::from(moment) / 100.0;
    let mut t = -1.0;
    while t < end {
        p.step(STEP);
        t += STEP;
        let due = |when: f32| when > t - STEP && when <= t;
        for i in 0..columns * rows {
            let at = spot(page, i);
            match page {
                6 => {
                    if let Some(kind) = SPELLS.get(i).filter(|_| due(0.0)) {
                        spells::cast(p, *kind, at, None, 4.0, 1.7);
                    }
                }
                7 => rest(p, i, at, t, &due, own),
                _ => attack(p, looks, usize::from(page) * PER + i, at, t, &due),
            }
        }
    }
    (p.rich, p.most) = (rich, most);
    p.shakes.clear();
}

/// A made-up dungeon: a hall with an Ember, corridors and rooms.
fn sheet(age: f32) -> Paper {
    let square = 0.085;
    let mut spots = Vec::new();
    for y in -8..=8i32 {
        for x in -9..=9i32 {
            let what = match (x, y) {
                (3, 2) => Spot::Ember,
                (1..=5, 0..=4) => Spot::Room,
                (-6..=-3, 3..=6) | (-7..=-4, -6..=-3) => Spot::Room,
                (-1, -8..=6) | (-7..=1, 1) | (-3..=6, -4) => Spot::Floor,
                (6..=7, -5..=-3) => Spot::Danger,
                _ => continue,
            };
            spots.push((x as f32 * square / 1.35, y as f32 * square, what));
        }
    }
    let tiles = spots.len() as u32;
    Paper { from: PLACE, age, spots, square, tiles, calm: false }
}

/// One attack as the game sends it: `t` is 0 when the first blow hits.
fn attack(p: &mut Pool, looks: &Looks, nr: usize, at: Vec3, t: f32, due: &impl Fn(f32) -> bool) {
    let slot = [ug_contract::Slot::A, ug_contract::Slot::B, ug_contract::Slot::Special][nr % 3];
    let kind = ug_contract::KindId((nr / 3) as _);
    let (Some(l), Some(tall)) = (looks.of(kind, slot), looks.tall.get(nr / 3)) else { return };
    let (feet, foe) = pair(l, at);
    let turn = PI / 2.0;
    let from = feet + Quat::from_rotation_y(turn) * l.from;
    let blow = |nr: usize| Blow { feet, turn, tall: *tall, from, aim: foe, nr };
    let first = l.first();
    let last = l.last() - first;
    let gathers = l.element != ug_contract::Element::Physical;
    match l.kind {
        AttackKind::Melee if due(-0.3) => glint(p, from, l.ink),
        AttackKind::Area | AttackKind::Leap if due(-crate::events::WARNS) => areas::before(p, l, &blow(0), crate::events::WARNS),
        _ => {}
    }
    for (i, when) in l.times.iter().map(|x| x - first).enumerate() {
        if l.kind == AttackKind::Melee && due(when - 0.1) {
            hits::swing(p, l, &blow(i));
        }
        if !due(when) {
            continue;
        }
        match l.kind {
            AttackKind::Melee => hits::melee(p, l, &blow(i)),
            AttackKind::Cone => breath::puff(p, l, &blow(i)),
            AttackKind::Area => areas::area(p, l, &blow(i)),
            AttackKind::Leap => hits::land(p, l, &blow(i)),
            AttackKind::OnSelf => hits::own(p, l, &blow(i), None),
            AttackKind::Beam => flash(p, from, l.ink, 0.5),
            AttackKind::Projectile => {
                flying::burst(p, l, foe + Vec3::Y * if flying::lob(l.way) > 1.5 { 0.25 } else { 0.9 });
            }
        }
    }
    match l.kind {
        AttackKind::Leap if due(-first * 0.55) => hits::jump(p, l, &blow(0)),
        AttackKind::Cone if t > -0.12 && t < last + 0.18 => breath::flow(p, l, &blow(0)),
        AttackKind::Area if l.way == Way::Whirl && t > -0.25 && t < last + 0.15 => breath::flow(p, l, &blow(0)),
        AttackKind::Beam if t > -0.1 && t < last + 0.35 => breath::beam(p, l, from, foe + Vec3::Y * 0.9),
        AttackKind::Projectile if t > -0.4 && t < 0.0 => {
            let u = t / 0.4 + 1.0;
            let end = foe + Vec3::Y * 0.9;
            let up = Vec3::Y * flying::lob(l.way) * 2.0 * u * (1.0 - u);
            flying::tail(p, l, from.lerp(end, u) + up, (end - from) / 0.4);
        }
        _ => {}
    }
    let gather_at = if l.kind == AttackKind::Projectile { -0.8 } else { -0.4 };
    if gathers && matches!(l.kind, AttackKind::Projectile | AttackKind::Area | AttackKind::Beam) && due(gather_at) {
        gather(p, from, 12.0, l.ink, 0.8);
    }
}
/// Where the two stand.
fn pair(l: &Look, at: Vec3) -> (Vec3, Vec3) {
    let far = match l.kind {
        AttackKind::Projectile | AttackKind::Beam => 3.4,
        _ if l.reach < 0.1 => 1.2,
        _ => (l.reach * 0.7 + 0.5).clamp(1.0, 3.0),
    };
    (at - Vec3::X * 1.5, at + Vec3::X * (far - 1.5))
}

fn rest(p: &mut Pool, i: usize, at: Vec3, t: f32, due: &impl Fn(f32) -> bool, own: Ink) {
    let id = CreatureId(0);
    if let Some(kind) = TRAPS.get(i) {
        if due(0.0) {
            h::trap(p, *kind, at, at + Vec3::X);
        }
        return;
    }
    // Work goes on; the withered rises half a second later.
    if matches!(i, 8 | 9) && [-0.9, -0.45, 0.0, 0.45, 0.9].into_iter().any(due) {
        h::stroke(p, at, at + Vec3::X * 1.5, if i == 8 { Act::Dig } else { Act::Mine }, i == 9, own);
    }
    if i == 22 && due(0.0) {
        h::rises(p, at);
    }
    if !due(0.0) || t < -0.1 {
        return;
    }
    let up = at + Vec3::Y;
    match i {
        6 => h::level_up(p, at, 1.7, id),
        7 => h::dug(p, at),
        10 => h::claimed(p, at, own),
        11 => (0..4).for_each(|k| h::built(p, at + Vec3::new((k % 2) as f32 * 2.0 - 1.0, 0.0, (k / 2) as f32 * 2.0 - 1.0), k)),
        12 => h::coins(p, up, 9.0),
        13 => h::learned(p, at),
        14 => h::came(p, at, own),
        15 => h::left(p, at),
        16 => h::downed(p, at, 1.7),
        17 => h::died(p, at, own),
        18 => h::jailed(p, at),
        19 => h::broke_out(p, at),
        20 => h::turned(p, at, 1.7, own),
        21 => h::withers(p, at),
        23 => h::door_broken(p, at),
        24 => h::core_hit(p, at, 0.0),
        25 => h::core_lost(p, at),
        26 => h::scolded(p, at + Vec3::Y * 1.7),
        27 => h::picked(p, at),
        28 => h::wave(p, at, 6),
        29 => {
            for (k, status) in [Status::Burn, Status::Poison, Status::Stun, Status::Blind, Status::Haste].into_iter().enumerate() {
                h::afflicted(p, at + Vec3::X * (k as f32 - 2.0), 1.6, status);
            }
        }
        _ => {}
    }
}

/// A dark floor and grey pegs as tall as the fighters, so that sizes can be judged.
pub(crate) fn stand(page: u8, looks: &Looks, s: &mut Shape, eye: Vec3) {
    let (columns, rows, size) = grid(page);
    let peg = |s: &mut Shape, at: Vec3, tall: f32, c| {
        draw::lump(s, at + Vec3::Y * tall * 0.45, Vec3::new(0.16 * tall, tall * 0.45, 0.13 * tall), Quat::from_rotation_y(0.4), c, eye);
    };
    for i in 0..columns * rows {
        let at = spot(page, i);
        let shade = if (i + i / columns).is_multiple_of(2) { 0.012 } else { 0.017 };
        let (x, z) = (Vec3::X * size.x / 2.0, Vec3::Z * size.y / 2.0);
        draw::face(s, [at - x - z, at + x - z, at + x + z, at - x + z], [[shade, shade * 0.95, shade * 1.1, 1.0]; 4]);
    }
    for i in 0..columns * rows {
        let at = spot(page, i);
        if page < 6 {
            let nr = usize::from(page) * PER + i;
            let slot = [ug_contract::Slot::A, ug_contract::Slot::B, ug_contract::Slot::Special][nr % 3];
            let (Some(l), Some(tall)) = (looks.of(ug_contract::KindId((nr / 3) as _), slot), looks.tall.get(nr / 3)) else { continue };
            let (feet, foe) = pair(l, at);
            peg(s, feet, *tall, [0.05, 0.06, 0.08, 1.0]);
            peg(s, foe, 1.6, [0.07, 0.05, 0.05, 1.0]);
        } else if page == 6 {
            peg(s, at, 1.7, [0.05, 0.06, 0.08, 1.0]);
        }
    }
}
