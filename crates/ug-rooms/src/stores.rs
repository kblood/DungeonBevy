//! Meals that grow, corpses that rise, and the numbers for HUD and computer keeper.

use crate::{household, money, say, wage};
use std::collections::BTreeSet;
use ug_contract::*;

/// A corpse on the keeper's ground lies so long before it is brought to a free grave, and there so long before it rises.
const WAKE: u32 = secs(20);
const GRAVE: u32 = secs(45);

/// So hungry somebody must be before an empty larder is news.
const HUNGRY: u16 = 600;

/// Once a second.
pub fn count(w: &mut World, rules: &Rules, k: Keeper, out: &mut Vec<Event>) {
    let territory = w.map.cells.iter().filter(|c| c.owner == k && matches!(c.ground, Ground::Land | Ground::Bridge)).count() as u32;
    let meals = w.things.iter().filter(|(_, t)| t.owner == k && t.kind == ThingKind::Food && !t.gone).count() as u16;
    let beds: usize = w.rooms_of(k, RoomKind::Den).map(|(_, r)| r.spots.len()).sum();
    let (mut sleepers, mut due, mut owed, mut hungry) = (0, 0, 0, false);
    for (_, c) in household(w, rules, k) {
        sleepers += usize::from(rules.kind(c.kind).sleeps > 0);
        due += wage(rules, c.kind, c.level);
        owed += c.life.owed;
        hungry |= c.life.hunger >= HUNGRY;
    }
    let room_for_gold = money::capacity(w, rules, k);
    let stock = &mut w.keeper(k).stock;
    (stock.territory, stock.meals, stock.beds_free) = (territory, meals, beds.saturating_sub(sleepers) as u16);
    (stock.due, stock.owed, stock.room_for_gold) = (due, owed, room_for_gold);
    if hungry && meals == 0 {
        let at = w.core(k).unwrap_or_default();
        say(w, k, at, News::NoFood, out);
    }
}

/// Each larder has its turn once a second; a tile holds one meal.
pub fn grow(w: &mut World, rules: &Rules) {
    let turn: Vec<RoomId> = w.rooms.iter().filter(|(id, r)| r.kind == RoomKind::Larder && w.turn_of(id.0, HZ)).map(|(id, _)| id).collect();
    let stale = w.turn_of(7, HZ);
    if turn.is_empty() && !stale {
        return;
    }
    let mut full: BTreeSet<Tile> = BTreeSet::new();
    for (_, t) in w.things.iter_mut().filter(|(_, t)| t.kind == ThingKind::Food && !t.gone) {
        let at = t.at.tile();
        let larder = w.map.cells.get(w.map.nr(at)).and_then(|c| w.rooms.get(c.room?));
        if larder.is_some_and(|r| r.kind == RoomKind::Larder && r.owner == t.owner) {
            full.insert(at);
        } else {
            // Its larder was sold or lost.
            t.gone = true;
        }
    }
    for id in turn {
        let Some(room) = w.rooms.get(id) else { continue };
        let (owner, free) = (room.owner, room.tiles.iter().copied().filter(|t| !full.contains(t)).collect::<Vec<_>>());
        let mut dice = w.dice(Stream::Rooms, 1000 + id.0);
        // Thousandths of a meal this second in the whole room.
        let ripe = free.len() as u64 * 1000 * u64::from(HZ) * u64::from(room.worth) / 1024 / u64::from(rules.base.meal.max(1));
        if dice.chance(ripe.min(1000) as u32)
            && let Some(at) = dice.pick(&free)
        {
            w.add_thing(ThingKind::Food, at.middle(), owner);
        }
    }
}

/// Once a second: the dead find a grave, and the oldest of them rises if the crypt can keep one more.
pub fn bury(w: &mut World, rules: &Rules, k: Keeper) {
    let Some(guard) = rules.kinds.iter().position(|r| r.has(Trick::OnlyRises)).map(|i| KindId(i as u8)) else { return };
    let mut graves: Vec<Tile> = w.rooms_of(k, RoomKind::Crypt).flat_map(|(_, r)| r.spots.iter().copied()).collect();
    if graves.is_empty() {
        return;
    }
    let tiles: usize = w.rooms_of(k, RoomKind::Crypt).map(|(_, r)| r.tiles.len()).sum();
    let risen = household(w, rules, k).filter(|(_, c)| c.kind == guard).count();
    let tick = w.tick;
    // Bones do not rise twice.
    let corpse = |t: &Thing| match t.kind {
        ThingKind::Corpse { of, level } if !t.gone && of != guard => Some(level),
        _ => None,
    };
    let laid = |w: &World, t: &Thing| w.room_at(t.at.tile()).is_some_and(|(_, r)| r.kind == RoomKind::Crypt && r.owner == k);
    for (_, t) in w.things.iter().filter(|(_, t)| corpse(t).is_some()) {
        graves.retain(|g| *g != t.at.tile());
    }
    let mut full = risen >= tiles.div_ceil(2);
    for id in w.things.ids() {
        let Some(t) = w.things.get(id) else { continue };
        let Some(level) = corpse(t) else { continue };
        let (at, age) = (t.at.tile(), tick - t.since.min(tick));
        if laid(w, t) {
            if !full && age >= GRAVE {
                full = true;
                w.asks.arrive.push(Arrive { kind: guard, level: level.div_ceil(2).max(1), keeper: k, at });
                if let Some(t) = w.things.get_mut(id) {
                    t.gone = true;
                }
            }
        } else if w.map[at].owner == k
            && age >= WAKE
            && let Some(grave) = graves.pop()
            && let Some(t) = w.things.get_mut(id)
        {
            (t.at, t.was, t.since) = (grave.middle(), grave.middle(), tick);
        }
    }
}
