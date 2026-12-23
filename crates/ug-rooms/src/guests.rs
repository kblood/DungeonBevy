//! Gates: whose they are, and who comes through.

use crate::{household, say, say_after};
use ug_contract::*;

/// Until a keeper has so many creatures, guests come this many times as often.
const FEW: usize = 3;
const QUICK: u32 = 3;
/// After a gate is won the first one tries so soon.
const FIRST: u32 = secs(4);
/// Between two news of a full dungeon: it stays full for long.
const FULL_AGAIN: u32 = secs(300);

fn middle(room: &Room) -> Tile {
    room.tiles.get(room.tiles.len() / 2).copied().unwrap_or_default()
}

/// A gate belongs to whoever has claimed its middle.
pub fn owners(w: &mut World, out: &mut Vec<Event>) {
    let map = &w.map;
    for (_, room) in w.rooms.iter_mut().filter(|(_, r)| r.kind == RoomKind::Gate) {
        let owner = map[middle(room)].owner;
        if room.owner != owner {
            room.owner = owner;
            out.extend(room.tiles.iter().map(|t| Event::Tile(*t)));
        }
    }
}

/// How gladly this kind would come to this keeper now, 0 for not at all. Beds and the number of creatures are not looked at.
pub fn drawn(w: &World, rules: &Rules, k: Keeper, kind: KindId) -> u32 {
    let row = rules.kind(kind);
    if row.worker || row.hero || row.has(Trick::OnlyRises) || row.common == 0 || w.state(k).stock.refused.contains(&kind) {
        return 0;
    }
    let same = household(w, rules, k).filter(|(_, c)| c.kind == kind).count() as u32;
    if row.has(Trick::Unique) && same > 0 {
        return 0;
    }
    let tiles = |room| w.rooms_of(k, room).map(|(_, r)| r.tiles.len() as u32).sum::<u32>();
    // Hundredths: how far the scarcest wish is met. Twice as much as asked for draws twice as many, more does nothing.
    let met = row.wants.iter().map(|(room, n)| tiles(*room) * 100 / u32::from(*n).max(1)).min().unwrap_or(100);
    if met < 100 {
        return 0;
    }
    // Those who are here already make room for others: a motley household is the fun of it.
    u32::from(row.common) * met.min(200) / (1 + same)
}

pub fn come(w: &mut World, rules: &Rules, k: Keeper, out: &mut Vec<Event>) {
    let tick = w.tick;
    if w.state(k).stock.next_guest > tick && !w.turn_of(u32::from(k.0), HZ) {
        return;
    }
    let gates: Vec<Tile> = w.rooms_of(k, RoomKind::Gate).map(|(_, r)| middle(r)).collect();
    let mut dice = w.dice(Stream::Rooms, u32::from(k.0));
    let Some(gate) = dice.pick(&gates).copied() else {
        w.keeper(k).stock.next_guest = tick + FIRST;
        return;
    };
    if w.state(k).stock.next_guest > tick {
        return;
    }
    let mine = w.lodgers(rules, k);
    let quick = if mine < FEW { QUICK } else { 1 };
    // A second gate brings half as many again.
    w.keeper(k).stock.next_guest = tick + (rules.base.guest * 2 / (1 + gates.len() as u32) / quick).max(HZ);
    let most = usize::from(rules.base.most_creatures).saturating_sub(mine);
    if most == 0 {
        if (0..rules.kinds.len() as u8).any(|kind| drawn(w, rules, k, KindId(kind)) > 0) {
            say_after(w, k, gate, News::GateFull, FULL_AGAIN, out);
        }
        return;
    }
    let who = Traveller { keeper: k, fireproof: false, breaks: false };
    let sleepers = household(w, rules, k).filter(|(_, c)| rules.kind(c.kind).sleeps > 0).count();
    let beds: usize =
        w.rooms_of(k, RoomKind::Den).filter(|(_, r)| w.links.joined(&w.map, who, gate, r.tiles[0])).map(|(_, r)| r.spots.len()).sum();
    let beds = beds.saturating_sub(sleepers);
    if beds == 0 {
        say(w, k, gate, News::NoBeds, out);
        return;
    }
    let weights: Vec<(KindId, u32)> =
        (0..rules.kinds.len() as u8).map(KindId).map(|kind| (kind, drawn(w, rules, k, kind))).filter(|c| c.1 > 0).collect();
    let mut roll = dice.below(weights.iter().map(|c| c.1).sum());
    for (kind, weight) in weights {
        if roll >= weight {
            roll -= weight;
            continue;
        }
        let gang = rules.kind(kind).tricks.iter().find_map(|t| if let Trick::Gang(n) = t { Some(usize::from(*n)) } else { None });
        for _ in 0..gang.unwrap_or(1).min(beds).min(most) {
            // Now and then one with experience.
            let level = 1 + u8::from(dice.chance(200)) + u8::from(dice.chance(60));
            w.asks.arrive.push(Arrive { kind, level, keeper: k, at: gate });
        }
        return;
    }
}
