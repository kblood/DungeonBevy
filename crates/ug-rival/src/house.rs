//! Rooms, workers, study and prisoners.

use crate::{
    field::{can_dig, carve, markable},
    lack, note, sites,
    view::View,
};
use ug_contract::{RoomKind::*, *};

/// So long a site may lie without one more tile dug or claimed; twice as long when only the money is missing.
const SITE: u32 = secs(120);

struct Count {
    area: u32,
    solid: u32,
    unmarked: bool,
    path: u32,
    free: u32,
    built: u32,
}
fn tiles_of(from: Tile, to: Tile) -> impl Iterator<Item = Tile> {
    (from.y..=to.y).flat_map(move |y| (from.x..=to.x).map(move |x| Tile::new(x, y)))
}
fn count(w: &World, me: Keeper, kind: RoomKind, from: Tile, to: Tile) -> Count {
    let mut c = Count { area: 0, solid: 0, unmarked: false, path: 0, free: 0, built: 0 };
    for t in tiles_of(from, to) {
        let cell = &w.map[t];
        c.area += 1;
        if can_dig(cell, me) {
            c.solid += 1;
            c.unmarked |= markable(cell, me) && !cell.marked.has(me);
        } else if let Some((_, room)) = w.room_at(t) {
            c.built += u32::from(room.kind == kind && room.owner == me);
        } else if cell.ground == Ground::Path {
            c.path += 1;
        } else if cell.ground == Ground::Land && cell.owner == me && cell.latch == Latch::None {
            c.free += 1;
        }
    }
    c
}
/// Tick of the last progress on a site.
fn progress(mind: &mut Rival, from: Tile, left: u32, tick: u32) -> u32 {
    match mind.left.iter_mut().find(|l| l.0 == from) {
        Some(l) if left < l.1 => {
            (l.1, l.2) = (left, tick);
            tick
        }
        Some(l) => l.2,
        None => {
            mind.left.push((from, left, tick));
            tick
        }
    }
}
fn vital(kind: RoomKind) -> bool {
    matches!(kind, Den | Larder | Study)
}

/// Carries on with the sites: marks, digs a way there, builds, and gives up what does not get on.
pub fn tend(w: &mut World, rules: &Rules, mind: &mut Rival, v: &mut View) {
    let reserve = v.reserve(w);
    let projects = std::mem::take(&mut mind.projects);
    mind.left.retain(|l| projects.iter().any(|p| p.1 == l.0));
    for project in projects {
        let (kind, from, to, _) = project;
        let c = count(w, v.me, kind, from, to);
        let age = w.tick.saturating_sub(progress(mind, from, c.solid * 2 + c.path, w.tick));
        let left = c.solid + c.path + c.free;
        if c.built > 0 && (left == 0 || c.built * 4 >= c.area * 3) {
            note(mind, w.tick, format!("{kind:?} stands, {} tiles", c.built));
            continue;
        }
        let dug = c.solid + c.path == 0 && c.free > 0;
        // Rock or water came out of the dark, or nobody gets there.
        if (left + c.built) * 3 < c.area * 2 || age > SITE * 2 || age > SITE && c.free < 4 {
            note(mind, w.tick, format!("gives up a site for {kind:?} at {},{}", from.x, from.y));
            mind.bad.push((from, w.tick + secs(300)));
            if c.solid > 0 {
                w.send(v.me, Order::Mark { from, to, on: false });
            }
            continue;
        }
        if c.solid > 0 {
            if c.unmarked {
                w.send(v.me, Order::Mark { from, to, on: true });
            }
            let me = Traveller { keeper: v.me, fireproof: false, breaks: false };
            let door = tiles_of(from, to).min_by_key(|t| v.field.to(&w.map, *t).unwrap_or(u32::MAX));
            if let Some(door) = door.filter(|t| !w.links.joined(&w.map, me, v.core, *t)) {
                carve(w, v.me, &v.field, door, 12);
            }
        }
        if dug || age > SITE && c.free >= 4 {
            let purse = if vital(kind) { v.purse } else { v.purse.saturating_sub(reserve) };
            build(w, rules, v, project, purse, age);
        }
        mind.projects.push(project);
    }
}

/// The whole room, or after some waiting as many rows of it as there is money for.
fn build(w: &mut World, rules: &Rules, v: &mut View, (kind, from, to, _): (RoomKind, Tile, Tile, u32), purse: u32, age: u32) {
    for end in (from.y..=to.y).rev() {
        let to = Tile::new(to.x, end);
        let (tiles, cost) = ug_rooms::plan(w, rules, v.me, kind, from, to);
        if tiles.len() < 3 {
            return;
        }
        if cost <= purse {
            v.purse = v.purse.saturating_sub(cost);
            w.send(v.me, Order::Build { room: kind, from, to });
            return;
        }
        if age < SITE / 2 && !vital(kind) {
            return;
        }
    }
}

/// Begins a new site when there is something to wish for.
pub fn plan(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    let most = 1 + usize::from(mind.skill.min(1000)) / 400;
    if mind.projects.len() >= most || w.tick < mind.next_site || v.workers == 0 {
        return;
    }
    let Some((kind, tiles, why)) = wish(w, rules, mind, v) else { return };
    // A third of the price is enough to begin with, the rest is mined meanwhile.
    let cost = rules.room(kind).cost * u32::from(tiles);
    if !vital(kind) && v.purse.saturating_sub(v.reserve(w)) < cost / 3 {
        note(mind, w.tick, format!("saves for {kind:?}"));
        mind.next_site = w.tick + secs(4);
        return;
    }
    // A weak keeper sometimes takes a worse place.
    let second = w.dice(Stream::Rival, 100 + u32::from(v.me.0)).chance(lack(mind) / 3);
    if let Some((from, to)) = sites::find(w, mind, v, tiles, second) {
        note(mind, w.tick, format!("{kind:?} at {},{}: {why}", from.x, from.y));
        mind.projects.push((kind, from, to, w.tick));
    } else {
        note(mind, w.tick, format!("no place for {kind:?}"));
        mind.next_site = w.tick + secs(8);
    }
}

/// The room it needs most, how many tiles, and why.
fn wish(w: &World, rules: &Rules, mind: &Rival, v: &View) -> Option<(RoomKind, u16, &'static str)> {
    let have = |kind: RoomKind| {
        let built: usize = w.rooms_of(v.me, kind).map(|(_, r)| r.tiles.len()).sum();
        let planned: u32 =
            mind.projects.iter().filter(|p| p.0 == kind).map(|p| count(w, v.me, kind, p.1, p.2)).map(|c| c.area - c.built).sum();
        built as u32 + planned
    };
    let digging = |kind: RoomKind| mind.projects.iter().any(|p| p.0 == kind);
    let state = w.state(v.me);
    let known = |kind: RoomKind| state.knows(Goods::Room(kind));
    let heads = v.fighters.len() as u32;
    let stock = &state.stock;
    // Beds, food and a study first, whoever it is; then the household grows with those who come, and the list goes on.
    for (kind, why) in [(Den, "beds for those who come"), (Larder, "something to eat"), (Study, "somebody has to think")] {
        if have(kind) < 6 {
            return Some((kind, 9, why));
        }
    }
    let next: &[(RoomKind, u32)] = match mind.manner {
        Manner::Miser => &[(Vault, 9), (Cells, 9), (Forge, 9), (DrillYard, 9), (GuardPost, 6), (Vault, 25), (Larder, 18), (DrillYard, 18)],
        Manner::Smith => &[(DrillYard, 9), (Cells, 9), (Vault, 9), (Forge, 9), (Larder, 18), (DrillYard, 18), (GuardPost, 6), (Study, 18)],
        Manner::Committee => &[(Cells, 9), (DrillYard, 9), (Vault, 9), (Parlour, 9), (Forge, 9), (Larder, 18), (GuardPost, 6), (Study, 18)],
    };
    // How large a household it can keep in order:.
    let beds = 9 + u32::from(mind.skill) / 40;
    let missing = |(kind, tiles): &(RoomKind, u32)| known(*kind) && have(*kind) * 4 < tiles * 3;
    let listed = next.iter().position(missing);
    // Two rooms of the list, then beds for more: a full den without a yard and cells is only a full den.
    if stock.beds_free < 3 && !digging(Den) && (heads >= 6 && listed.is_none_or(|nr| nr >= 2)) && have(Den) < (heads + 9).min(beds) {
        return Some((Den, 9, "nearly every bed is taken"));
    }
    if stock.meals < 2 && heads > 8 && !digging(Larder) && have(Larder) < (heads * 3 / 2 + 9).min(36) {
        return Some((Larder, 9, "the larder is empty"));
    }
    if stock.gold * 10 > stock.room_for_gold * 8 && !digging(Vault) && have(Vault) < if mind.manner == Manner::Miser { 60 } else { 36 } {
        return Some((Vault, 9, "the vault is full"));
    }
    if let Some((kind, tiles)) = listed.map(|nr| next[nr]) {
        return Some((kind, (tiles - have(kind)).min(9) as u16, "the next one on the list"));
    }
    // Then what draws the strongest creatures for the least money.
    let lacks = |want: &(RoomKind, u16)| u32::from(want.1).saturating_sub(have(want.0));
    let company = rules
        .kinds
        .iter()
        .enumerate()
        .filter(|(_, k)| k.common > 0 && !k.hero && !k.worker && k.wants.iter().all(|n| known(n.0)))
        .filter_map(|(i, k)| {
            let cost: u32 = k.wants.iter().map(|n| lacks(n) * rules.room(n.0).cost).sum();
            let want = k.wants.iter().find(|n| lacks(n) > 0)?;
            Some((rules.strength(KindId(i as u8), 1) * u32::from(k.common) / (1 + cost / 100), want.0, lacks(want)))
        })
        .max_by_key(|n| (n.0, n.2))
        .map(|(_, kind, tiles)| (kind, tiles.max(6) as u16, "draws strong company"));
    // Rich, and nothing left to wish for: more of what makes them better.
    let more = [(Study, 18), (DrillYard, 25), (Forge, 16), (Shrine, 16), (Study, 27), (DrillYard, 40)];
    let more = more.into_iter().find(|(k, n)| known(*k) && have(*k) + 3 < *n && v.purse > v.reserve(w) + 1500);
    company.or(more.map(|(k, _)| (k, 9, "there is money left")))
}

/// Calls workers, and sells a room when there is nobody left and no money to call one.
pub fn hire(w: &mut World, rules: &Rules, mind: &mut Rival, v: &mut View) {
    let price = ug_magic::worker_price(w, rules, v.me);
    if v.workers == 0 && v.purse < price {
        let dear = w.rooms.iter().filter(|(_, r)| r.owner == v.me && RoomKind::BUILT.contains(&r.kind) && !r.tiles.is_empty());
        let dear = dear.max_by_key(|(id, r)| (!vital(r.kind), rules.room(r.kind).cost * r.tiles.len() as u32, *id));
        if let Some(tiles) = dear.map(|(_, r)| r.tiles.clone()) {
            note(mind, w.tick, "sells a room to pay a worker");
            for t in tiles {
                w.send(v.me, Order::Sell { from: t, to: t });
            }
        }
        return;
    }
    let land = w.state(v.me).stock.territory;
    let wanted = 5 + u32::from(mind.skill) / 250 + (land / 60).min(4) + u32::from(mind.manner == Manner::Miser);
    let keep = match v.workers {
        0..3 => 0,
        // Two more hands at the very beginning pay for themselves, then the first rooms come first.
        _ if v.workers < 6 && w.tick < secs(60) => 0,
        _ if w.rooms_of(v.me, Larder).next().is_none() => return,
        _ => v.reserve(w) + price * 3,
    };
    let at = v.core;
    if v.workers < wanted && v.purse >= price + keep && ug_magic::allowed(w, rules, v.me, SpellKind::CallWorker, at, None).is_ok() {
        v.purse -= price;
        note(mind, w.tick, format!("worker number {}", v.workers + 1));
        w.send(v.me, Order::Cast { spell: SpellKind::CallWorker, at, whom: None });
    }
}

const fn door(d: DoorKind) -> Goods {
    Goods::Device(Device::Door(d))
}
const fn trap(t: TrapKind) -> Goods {
    Goods::Device(Device::Trap(t))
}
const MISER: [Goods; 8] = [
    Goods::Room(Cells),
    Goods::Room(Forge),
    trap(TrapKind::Dart),
    door(DoorKind::Iron),
    Goods::Room(GuardPost),
    trap(TrapKind::Gas),
    Goods::Spell(SpellKind::Spark),
    trap(TrapKind::Boulder),
];
const SMITH: [Goods; 7] = [
    Goods::Room(Cells),
    Goods::Room(Forge),
    Goods::Spell(SpellKind::Spark),
    trap(TrapKind::Dart),
    Goods::Room(GuardPost),
    Goods::Spell(SpellKind::Hurry),
    Goods::Spell(SpellKind::Ward),
];
const COMMITTEE: [Goods; 8] = [
    Goods::Room(Cells),
    Goods::Room(Forge),
    Goods::Room(Parlour),
    Goods::Spell(SpellKind::Spark),
    Goods::Spell(SpellKind::Ward),
    Goods::Room(GuardPost),
    Goods::Room(Shrine),
    trap(TrapKind::Dart),
];

pub fn study(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    let state = w.state(v.me);
    if w.rooms_of(v.me, Study).next().is_none() {
        return;
    }
    let first: &[Goods] = match mind.manner {
        Manner::Miser => &MISER,
        Manner::Smith => &SMITH,
        Manner::Committee => &COMMITTEE,
    };
    let rooms = RoomKind::BUILT.into_iter().map(Goods::Room);
    let all = rooms.chain(SpellKind::ALL.map(Goods::Spell)).chain(Device::ALL.map(Goods::Device));
    let next = first.iter().copied().find(|g| !state.knows(*g));
    let next = next.or_else(|| all.filter(|g| !state.knows(*g) && rules.study(*g) > 0).min_by_key(|g| (rules.study(*g), *g)));
    // The study goes on by itself with something else when a topic is done; its points are kept.
    if let Some(what) = next.filter(|n| state.craft.topic != Some(*n)) {
        note(mind, w.tick, format!("studies {what:?}"));
        w.send(v.me, Order::Study { what });
    }
}

/// What becomes of the beaten, by manner.
pub fn prison(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    if w.rooms_of(v.me, Cells).next().is_none() {
        return;
    }
    let jail = &w.state(v.me).jail;
    let fate = match mind.manner {
        // Keeps them for show until the cells are full.
        Manner::Miser if jail.places_free > 1 => Fate::Hold,
        Manner::Miser | Manner::Smith => Fate::Wither,
        Manner::Committee if w.rooms_of(v.me, Parlour).next().is_some() => Fate::Persuade,
        Manner::Committee => Fate::Hold,
    };
    if jail.rule != fate {
        note(mind, w.tick, format!("captives: {fate:?}"));
        w.send(v.me, Order::CellRule { fate });
    }
    if fate != Fate::Hold {
        // Those who sit there since before the rule was changed. Hollow bones can't starve: they are held whatever one says.
        let deaf = |c: &Creature| fate == Fate::Wither && rules.kind(c.kind).has(Trick::NeedsNothing);
        let old = |c: &Creature| c.captive.is_some_and(|p| p.of == v.me && p.fate == Fate::Hold) && !deaf(c);
        let first = w.creatures.iter().find(|(_, c)| old(c)).map(|c| c.0);
        if let Some(captive) = first {
            w.send(v.me, Order::Judge { captive, fate });
        }
    }
}
