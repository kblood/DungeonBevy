//! Doors and traps that stand: repair and wrecks. That a rune door strikes back is in `ug-fight`, where blows land.

use crate::place::take_away;
use ug_contract::*;

/// A tinker this near mends, in parts; so many hundredths of the full health each second.
const MENDS_NEAR: i32 = 4 * ONE;
const MENDS: i32 = 3;
/// So long after a blow a tinker keeps its hands off.
const PEACE: u32 = secs(5);

/// Once a second.
pub fn upkeep(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for id in w.things.ids() {
        let Some(t) = w.things.get(id).filter(|t| !t.gone) else { continue };
        let (at, owner) = (t.at, t.owner);
        let (what, health) = match t.kind {
            ThingKind::Door { kind, health } => (Device::Door(kind), health),
            ThingKind::Trap { kind, health, .. } => (Device::Trap(kind), health),
            _ => continue,
        };
        let tile = at.tile();
        let cell = w.map[tile];
        if health <= 0 || !cell.ground.open() {
            take_away(w, id, out);
            if matches!(what, Device::Door(_)) {
                out.push(Event::DoorBroken(tile));
            }
            continue;
        }
        if matches!(what, Device::Door(_)) {
            // The door goes with the floor.
            if cell.owner != owner
                && cell.owner != NOBODY
                && let Some(t) = w.things.get_mut(id)
            {
                t.owner = cell.owner;
            }
            if cell.latch == Latch::None {
                w.asks.land.push(LandAsk::Latch { at: tile, latch: Latch::Shut });
            }
        }
        let full = rules.device(what).health;
        if health >= full {
            continue;
        }
        // Heroes who take traps apart are in `ug-invade`.
        let tinkers = w
            .crowd
            .near(at, MENDS_NEAR)
            .filter_map(|(who, _)| w.creatures.get(who))
            .filter(|c| c.keeper == owner && c.driver == Driver::Life && rules.kind(c.kind).has(Trick::Tinkers))
            .filter(|c| c.body.hurt_at == 0 || w.tick > c.body.hurt_at + PEACE)
            .count() as i32;
        if tinkers > 0
            && let Some(ThingKind::Door { health, .. } | ThingKind::Trap { health, .. }) = w.things.get_mut(id).map(|t| &mut t.kind)
        {
            *health = (*health + (full * MENDS / 100).max(1) * tinkers).min(full);
        }
    }
}
