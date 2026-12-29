//! What heroes see and what the town believes: the hook of the game.

use ug_contract::*;

/// Nobody notes tiles farther away than this; keeps looking cheap.
const FAR: i32 = 7;
const WIDE: usize = 2 * FAR as usize + 1;

/// Now and then each hero notes what is in sight.
pub fn look(w: &mut World, rules: &Rules) {
    let eyes: Vec<CreatureId> = w
        .creatures
        .iter()
        .filter(|(id, c)| c.keeper == HEROES && c.about() && w.turn_of(id.0, crate::THINK))
        // Who stands still looks again only every fourth time.
        .filter(|(id, c)| c.raid.looked != Some(c.tile()) || w.turn_of(id.0, crate::THINK * 4))
        .map(|(id, _)| id)
        .collect();
    if eyes.is_empty() {
        return;
    }
    let traps = traps(w);
    for id in eyes {
        look_round(w, rules, id, &traps);
    }
}

type Traps = Vec<(Tile, TrapKind, bool)>;
/// Where traps are, and whether they have just gone off, so that everybody sees them.
fn traps(w: &World) -> Traps {
    let trap = |t: &Thing| match t.kind {
        ThingKind::Trap { kind, ready_at, .. } if !t.gone => Some((t.at.tile(), kind, ready_at > w.tick)),
        _ => None,
    };
    w.things.iter().filter_map(|(_, t)| trap(t)).collect()
}

fn look_round(w: &mut World, rules: &Rules, id: CreatureId, traps: &Traps) {
    let Some(c) = w.creatures.get_mut(id) else { return };
    let here = c.tile();
    if w.map.at(i32::from(here.x), i32::from(here.y)).is_none() {
        return;
    }
    let row = rules.kind(c.kind);
    let sight = if c.body.has(Status::Blind) { 1 } else { i32::from(row.sight).min(FAR) };
    c.raid.looked = Some(here);
    let mut seen = [false; WIDE * WIDE];
    let nr = |t: Tile| {
        let (dx, dy) = (i32::from(t.x) - i32::from(here.x), i32::from(t.y) - i32::from(here.y));
        (dx * dx + dy * dy <= sight * sight).then(|| (dy + FAR) as usize * WIDE + (dx + FAR) as usize)
    };
    let mut open = vec![here];
    let mut next = 0;
    if let Some(i) = nr(here) {
        seen[i] = true;
    }
    while let Some(&t) = open.get(next) {
        next += 1;
        let cell = &w.map[t];
        let place = c.raid.seen.binary_search_by_key(&t, |s| s.0);
        let before = place.ok().map(|i| c.raid.seen[i].1);
        let trap = traps.iter().find(|x| x.0 == t);
        let what = match trap {
            Some((_, kind, sprung)) if *sprung || row.has(Trick::Disarms) || matches!(before, Some(Rumour::Trap(_))) => Rumour::Trap(*kind),
            _ if !cell.ground.open() => Rumour::Solid,
            _ if cell.latch != Latch::None => Rumour::Door,
            _ => cell.room.and_then(|r| w.rooms.get(r)).map_or(Rumour::Floor, |r| Rumour::Room(r.kind)),
        };
        match place {
            Ok(i) => c.raid.seen[i].1 = what,
            Err(i) => c.raid.seen.insert(i, (t, what)),
        }
        // Nobody sees through earth or doors, but one who stands in a door sees both sides.
        if cell.ground.open() && (cell.latch == Latch::None || t == here) {
            for side in w.map.sides(t) {
                if let Some(i) = nr(side)
                    && !seen[i]
                {
                    seen[i] = true;
                    open.push(side);
                }
            }
        }
    }
}

/// What a hero thinks is there: his own eyes first, then what they say in town.
pub fn believes(w: &World, c: &Creature, t: Tile) -> Rumour {
    match c.raid.seen.binary_search_by_key(&t, |s| s.0) {
        Ok(i) => c.raid.seen[i].1,
        Err(_) => w.town.known.get(w.map.nr(t)).copied().unwrap_or_default(),
    }
}

/// What a party knows together, for each tile of the map.
pub fn shared(w: &World, members: &[CreatureId]) -> Vec<Rumour> {
    let mut all = w.town.known.clone();
    for (t, what) in members.iter().filter_map(|id| w.creatures.get(*id)).flat_map(|c| &c.raid.seen) {
        if let Some(old) = all.get_mut(w.map.nr(*t))
            && !(matches!(old, Rumour::Trap(_)) && *what == Rumour::Floor)
        {
            *old = *what;
        }
    }
    all
}

/// A hero is out: all he saw is on the map of the town now.
pub fn escape(w: &mut World, id: CreatureId, out: &mut Vec<Event>) {
    // Out is out: nobody gets home twice in one tick.
    let Some(c) = w.creatures.get_mut(id).filter(|c| !c.gone) else { return };
    c.gone = true;
    c.raid.gold = 0;
    let seen = std::mem::take(&mut c.raid.seen);
    let traps = traps(w);
    let mut tiles = 0;
    for (t, what) in seen {
        let nr = w.map.nr(t);
        tiles += u16::from(what != Rumour::Solid && counted(w, w.map[t].owner));
        if let Some(old) = w.town.known.get_mut(nr) {
            // Walking over a trap that did not go off doesn't prove that there is none.
            let still = matches!(old, Rumour::Trap(_)) && what == Rumour::Floor && traps.iter().any(|x| x.0 == t);
            if !still {
                *old = what;
            }
        }
    }
    w.town.escaped = w.town.escaped.saturating_add(1);
    count(w);
    out.push(Event::Escaped(id, tiles));
    out.push(Event::Left(id, HEROES));
}

/// Whose dungeon the town wants to know: the player's; when several play, everybody's who is still in.
fn counted(w: &World, owner: Keeper) -> bool {
    if w.company.alone() { owner == Keeper(0) } else { owner < HEROES && w.state(owner).plays }
}

/// [`Town::knowledge`] anew: the player may have dug since.
pub fn count(w: &mut World) {
    let (mut open, mut known) = (0u32, 0u32);
    for (cell, rumour) in w.map.cells.iter().zip(&w.town.known) {
        if counted(w, cell.owner) && cell.ground.open() {
            open += 1;
            known += u32::from(!matches!(rumour, Rumour::Unknown | Rumour::Solid));
        }
    }
    w.town.knowledge = (known * 1000 / open.max(1)) as u16;
}
