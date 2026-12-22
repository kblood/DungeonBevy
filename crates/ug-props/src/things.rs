//! Things on the floor as items: the Ember, gates, doors, traps, blueprints, gold, meals, bones, finds.

use crate::gear;
use crate::item::{Item, Motion, Print, look};
use crate::kit::{Vec3, chance, ink, round, ry, v};
use crate::models::Model;
use ug_contract::{Device, DoorKind, FindKind, Keeper, Latch, Map, Rules, Thing, ThingId, ThingKind, Tile, TrapKind};
use ug_view::{Game, place};

/// How badly the Ember is hurt: 0 to 3.
fn worn(health: i32, full: i32) -> u8 {
    match i64::from(health.max(0)) * 100 / i64::from(full.max(1)) {
        75.. => 0,
        50.. => 1,
        25.. => 2,
        _ => 3,
    }
}
/// How crooked a door hangs: 0 to 3.
fn hurt(health: i32, full: i32) -> u8 {
    worn(health, full)
}
fn gold_size(gold: u16) -> u8 {
    match gold {
        0..80 => 0,
        80..300 => 1,
        _ => 2,
    }
}
/// Twelfths of the work that are done, and whether the forge is through with it.
fn progress(rules: &Rules, what: Device, left: u32, built: u16) -> (u8, bool) {
    if left > 0 {
        let craft = rules.device(what).craft.max(left);
        (((craft - left) * 12 / craft) as u8, false)
    } else {
        ((u32::from(built) * 12 / 1000).min(12) as u8, true)
    }
}
/// The turn of what stands across a passage: 0 when it runs north and south.
pub fn across(map: &Map, t: Tile) -> f32 {
    let solid = |x: i32, y: i32| map.at(i32::from(t.x) + x, i32::from(t.y) + y).is_none_or(|n| !map[n].ground.open());
    let (we, ns) = (u8::from(solid(-1, 0)) + u8::from(solid(1, 0)), u8::from(solid(0, -1)) + u8::from(solid(0, 1)));
    if ns > we { std::f32::consts::FRAC_PI_2 } else { 0.0 }
}

/// Another number means another look; `None` for what others draw or nobody can see.
pub fn print(game: &Game, thing: &Thing) -> Option<u64> {
    let t = thing.at.tile();
    let inside = game.map().at(i32::from(t.x), i32::from(t.y)).is_some();
    if thing.gone || !inside || !game.sees(t) {
        return None;
    }
    let state = match thing.kind {
        ThingKind::Gold(n) => gold_size(n).into(),
        ThingKind::Food | ThingKind::Corpse { .. } | ThingKind::Gate | ThingKind::Find(_) => 0,
        ThingKind::Core { health } => worn(health, game.rules.base.core).into(),
        ThingKind::Door { kind, health } => {
            let locked = game.map()[t].latch == Latch::Locked;
            u64::from(hurt(health, game.rules.device(Device::Door(kind)).health)) * 2 + u64::from(locked)
        }
        ThingKind::Trap { kind, .. } => kind as u64,
        ThingKind::Blueprint { what, left, built } => {
            let (done, set) = progress(&game.rules, what, left, built);
            u64::from(done) * 2 + u64::from(set)
        }
        ThingKind::Shot { .. } | ThingKind::Cloud { .. } => return None,
    };
    let turned = match thing.kind {
        ThingKind::Door { .. } | ThingKind::Trap { .. } | ThingKind::Blueprint { .. } => across(game.map(), t) > 0.0,
        _ => false,
    };
    let sort = match thing.kind {
        ThingKind::Blueprint { .. } => 1,
        ThingKind::Door { .. } => 2,
        ThingKind::Trap { .. } => 3,
        _ => 0,
    };
    let at = u64::from(thing.at.x as u32) << 32 | u64::from(thing.at.y as u32);
    Some(Print::new().add(state).add(turned.into()).add(sort).add(at).add(thing.owner.0.into()).0)
}

pub fn items(game: &Game, id: ThingId, thing: &Thing) -> Vec<Item> {
    let (at, tile) = (place(thing.at), thing.at.tile());
    let any = |nr: u32| chance(id.0, nr);
    let yaw = any(1) * 6.28;
    match thing.kind {
        ThingKind::Core { health } => ember(at, thing.owner, worn(health, game.rules.base.core)),
        ThingKind::Gate => gate(at),
        ThingKind::Gold(n) => vec![Item::new(Model::Loose(gold_size(n)), at, yaw).moves(Motion::Pop)],
        ThingKind::Food => {
            // Beside whatever large thing stands on the tile, and on the side of the camera.
            let a = (any(2) - 0.5) * 2.6;
            vec![
                Item::new(Model::Meal((id.0 % 4) as u8), at + v(a.sin() * 0.62, 0.02, a.cos() * 0.62), a * 0.5)
                    .size(1.15)
                    .moves(Motion::Pop),
            ]
        }
        ThingKind::Corpse { .. } => vec![Item::new(Model::Bones((id.0 % 3) as u8), at, yaw).size(1.1)],
        ThingKind::Find(kind) => {
            let (nr, light) = match kind {
                FindKind::Gold(_) => (0, ink(0xFFC040)),
                FindKind::LevelUp => (1, ink(0xFFE070)),
                FindKind::ShowMap => (2, ink(0x9FD0FF)),
                FindKind::Worker => (3, ink(0x9CFF8C)),
            };
            vec![Item::new(Model::Find(nr), at + v(0.0, 0.85, 0.0), yaw).size(1.15).moves(Motion::Float).lit(0.2, light, 4.5, 0.8, 0.05)]
        }
        ThingKind::Door { kind, health } => {
            let turn = across(game.map(), tile);
            let locked = game.map()[tile].latch == Latch::Locked;
            let bad = f32::from(hurt(health, game.rules.device(Device::Door(kind)).health));
            let side = ry(turn) * v(gear::HINGE, 0.0, 0.0);
            let mut out = vec![
                Item::new(Model::DoorFrame(kind), at, turn),
                Item::new(Model::DoorLeaf(kind), at - side, turn).moves(Motion::Leaf(id, 1.0, bad)),
                Item::new(Model::DoorLeaf(kind), at + side, turn + std::f32::consts::PI).moves(Motion::Leaf(id, -1.0, bad)),
            ];
            let bad = hurt(health, game.rules.device(Device::Door(kind)).health);
            if bad > 0 {
                out.extend([out[1], out[2]].map(|leaf| Item { model: Model::Wound(kind, bad), ..leaf }));
            }
            out[0] = match kind {
                DoorKind::Rune => out[0].lit(2.2, ink(0x9A6CFF), 5.0, 0.7, 0.05),
                DoorKind::Iron => out[0].lit(1.7, ink(0xFF7A40), 4.5, 0.5, 0.1),
                DoorKind::Wood => out[0].lit(1.7, ink(0xFFB860), 4.5, 0.55, 0.15),
            };
            if locked {
                out.push(Item::new(Model::Lock, at, turn));
            }
            out
        }
        ThingKind::Trap { kind, .. } => {
            let turn = across(game.map(), tile);
            let up = gear::trap_move(kind).0;
            let part = |more: f32| Item::new(Model::TrapMove(kind), at + up, turn + more).moves(Motion::Trap(id, kind));
            let mut out = vec![
                Item::new(Model::TrapBase(kind), at, turn),
                part(0.0),
                Item::new(Model::Eyes(false), at, turn),
                Item::new(Model::Eyes(true), at, turn).moves(Motion::Ready(id, kind)),
            ];
            match kind {
                TrapKind::Snap => out.push(part(std::f32::consts::PI)),
                TrapKind::Frost => out[0] = out[0].lit(0.8, ink(0x7CD0FF), 4.5, 0.6, 0.05),
                TrapKind::Gas => out[0] = out[0].lit(0.9, ink(0xB4E04A), 3.5, 0.4, 0.1),
                _ => {}
            }
            out
        }
        ThingKind::Blueprint { what, left, built } => {
            let turn = across(game.map(), tile);
            let (done, set) = progress(&game.rules, what, left, built);
            let mut out = vec![
                Item::new(Model::Site, at, 0.0),
                Item::new(Model::Drawing(what), at + v(0.0, 0.03, 0.0), turn).lit(0.8, ink(0x4FA8FF), 3.5, 0.4, 0.0),
            ];
            for i in 0..12u8 {
                let (side, along) = (f32::from(i / 3) * std::f32::consts::FRAC_PI_2, f32::from(i % 3) - 1.0);
                let state = match (i < done, set) {
                    (true, true) => 2,
                    (true, false) | (false, true) => 1,
                    _ => 0,
                };
                out.push(Item::new(Model::Tick(state), at + ry(side) * v(along * 0.5, 0.0, 0.8), side));
            }
            out
        }
        ThingKind::Shot { .. } | ThingKind::Cloud { .. } => Vec::new(),
    }
}

fn ember(at: Vec3, owner: Keeper, worn: u8) -> Vec<Item> {
    let beat = 0.9 + 0.45 * f32::from(worn);
    let high = at + v(0.0, crate::heart::EMBER_AT + 0.35, 0.0);
    let weak = 1.0 - 0.2 * f32::from(worn);
    let mut out = vec![
        Item::new(Model::EmberRing(owner.0), at, 0.0),
        Item::new(Model::EmberHeart(worn), high, 0.0).moves(Motion::Beat(beat)).lit(0.6, ink(0xFF8A3C), 15.0, 2.6 * weak, 0.12).beats(beat),
        Item::new(Model::EmberCrust(worn), high, 0.0).moves(Motion::Crust(beat)),
    ];
    for i in 0..6u32 {
        let r = 1.3 + 0.35 * chance(3, i);
        out.push(
            Item::new(Model::EmberShard((i % 3) as u8), high + v(0.0, chance(4, i) * 1.4 - 0.7, 0.0), i as f32 * 1.05)
                .moves(Motion::Orbit(r, 0.35 + 0.25 * chance(5, i))),
        );
    }
    for i in 0..5u32 {
        out.push(
            Item::new(Model::Fire((i % 3) as u8), at + round(i, 5, 0.42) + v(0.0, 0.28, 0.0), i as f32)
                .size(1.25 * weak)
                .moves(Motion::Flame),
        );
    }
    out
}
fn gate(at: Vec3) -> Vec<Item> {
    let mut out = vec![
        Item::new(Model::GateArch, at, look(0.0, 1.0)).lit(1.0, ink(0x9A7CFF), 11.0, 1.7, 0.15),
        Item::new(Model::GateHole, at + v(0.0, 0.05, 0.0), 0.0).moves(Motion::Spin(-0.7)),
    ];
    out.push(Item::new(Model::GateVeil, at + v(0.0, 0.08, 0.0), 0.0).moves(Motion::Beat(0.45)));
    for i in 0..11u32 {
        let place = round(i * 5, 11, 0.25 + 0.85 * chance(6, i)) + v(0.0, 0.15, 0.0);
        out.push(Item::new(Model::Mote((i % 3) as u8), at + place, i as f32).size(1.2).moves(Motion::Rise(2.6)));
    }
    out
}
