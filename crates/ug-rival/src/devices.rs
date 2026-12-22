//! Doors in narrow entries, traps in the corridors before them.

use crate::{errands::joined, note, view::View};
use ug_contract::*;

/// Own floor without a room, solid on two sides across from each other and open on the others.
fn narrow(w: &World, v: &View, t: Tile) -> bool {
    let cell = &w.map[t];
    let open = |dx: i32, dy: i32| w.map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).is_some_and(|n| w.map[n].ground.open());
    let (up, down, left, right) = (open(0, -1), open(0, 1), open(-1, 0), open(1, 0));
    cell.owner == v.me && cell.ground == Ground::Land && cell.room.is_none() && up == down && left == right && up != left
}

pub fn place(w: &mut World, rules: &Rules, mind: &mut Rival, v: &mut View) {
    if w.tick < mind.next_device || w.rooms_of(v.me, RoomKind::Forge).next().is_none() {
        return;
    }
    mind.next_device = w.tick + secs(8);
    let (mut doors, mut traps, mut waiting) = (0, 0, 0);
    let mut used: Vec<Tile> = Vec::new();
    for (_, t) in w.things.iter().filter(|(_, t)| t.owner == v.me && !t.gone) {
        match t.kind {
            ThingKind::Door { .. } => doors += 1,
            ThingKind::Trap { .. } => traps += 1,
            ThingKind::Blueprint { .. } => waiting += 1,
            _ => continue,
        }
        used.push(t.at.tile());
    }
    let (most_doors, most_traps) = match mind.manner {
        Manner::Miser => (4, 9),
        Manner::Smith => (2, 3),
        Manner::Committee => (3, 5),
    };
    // Who swims in gold puts some of it into the corridors.
    let most_traps = most_traps + (v.purse / 2000).min(6) as usize;
    if waiting > 1 {
        return;
    }
    let door = doors < most_doors && (doors <= traps || traps >= most_traps);
    // No neck for another door: then a trap, or nothing would ever be set.
    if door && set(w, rules, mind, v, true, traps, &used) {
        return;
    }
    if traps < most_traps {
        set(w, rules, mind, v, false, traps, &used);
    }
}

fn set(w: &mut World, rules: &Rules, mind: &mut Rival, v: &mut View, door: bool, traps: usize, used: &[Tile]) -> bool {
    let state = w.state(v.me);
    let choice: &[Device] = if door {
        &[Device::Door(DoorKind::Rune), Device::Door(DoorKind::Iron), Device::Door(DoorKind::Wood)]
    } else {
        // A boulder and the clouds hurt friends too, so the dart comes first.
        &[
            Device::Trap(TrapKind::Dart),
            Device::Trap(TrapKind::Frost),
            Device::Trap(TrapKind::Gas),
            Device::Trap(TrapKind::Snap),
            Device::Trap(TrapKind::Gong),
        ]
    };
    let spare = v.purse.saturating_sub(v.reserve(w));
    let what = choice.iter().copied().filter(|d| state.knows(Goods::Device(*d)) && rules.device(*d).cost * 2 <= spare);
    // Not the same trap everywhere.
    let what: Vec<Device> = what.collect();
    let Some(what) = what.get(if door { 0 } else { traps % what.len().max(1) }).copied() else { return false };
    let Some(at) = spot(w, v, door, used) else { return false };
    let fits = ug_craft::fits(w, rules, v.me, what, at).is_ok();
    if fits {
        v.purse = v.purse.saturating_sub(rules.device(what).cost);
        note(mind, w.tick, format!("{what:?} at {},{}", at.x, at.y));
        w.send(v.me, Order::Place { what, at });
    }
    fits
}

/// On the way strangers take: from the gate, the heroes' entrance if it was seen, or the neighbour.
fn spot(w: &World, v: &View, door: bool, used: &[Tile]) -> Option<Tile> {
    let entrance = w.town.entrance.filter(|t| w.map[*t].seen.has(v.me));
    let me = Traveller { keeper: v.me, fireproof: false, breaks: true };
    let free = |t: &Tile| w.map[*t].latch == Latch::None && used.iter().all(|u| u.far(*t) > if door { 60 } else { 28 });
    for end in [entrance, v.foe_core, v.my_gate, v.gate].into_iter().flatten().filter(|t| joined(w, v, *t, true)) {
        let Some(way) = way_to(&w.map, &w.links, me, v.core, end) else { continue };
        // The door near home, traps farther out: nobody stands in them who only walks about at home.
        let floor = |t: &Tile| w.map[*t].owner == v.me && w.map[*t].ground == Ground::Land && w.map[*t].room.is_none();
        let fit = |t: &Tile| free(t) && if door { narrow(w, v, *t) } else { floor(t) };
        if let Some(t) = way.tiles.iter().copied().skip(if door { 4 } else { 7 }).find(fit) {
            return Some(t);
        }
    }
    // Else the neck of a vault.
    if !door {
        return None;
    }
    let vaults = w.rooms_of(v.me, RoomKind::Vault).flat_map(|(_, r)| r.tiles.iter().copied());
    vaults.flat_map(|t| w.map.sides(t)).find(|t| narrow(w, v, *t) && free(t))
}
