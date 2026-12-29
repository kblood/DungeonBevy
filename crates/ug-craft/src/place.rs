//! Orders, and the moment a blueprint becomes the real thing.

use crate::study;
use ug_contract::*;

/// Points of [`ThingKind::Blueprint`]'s `built` at which it stands.
const BUILT: u16 = 1000;

/// Whether this door or trap may be placed there now, and if not, why.
pub fn can_place(w: &World, rules: &Rules, by: Keeper, what: Device, at: Tile) -> Result<(), Why> {
    if at.x >= w.map.w || at.y >= w.map.h {
        return Err(Why::NotThere);
    }
    let Some(state) = w.keepers.get(usize::from(by.0)) else { return Err(Why::NotYours) };
    if !state.knows(Goods::Device(what)) || !state.knows(Goods::Room(RoomKind::Forge)) {
        return Err(Why::NotKnown);
    }
    ground(w, by, what, at)?;
    if standing(w, at).is_some() {
        return Err(Why::NotThere);
    }
    if state.stock.gold < rules.device(what).cost { Err(Why::NoGold) } else { Ok(()) }
}

/// Whether the ground is right for it.
fn ground(w: &World, by: Keeper, what: Device, at: Tile) -> Result<(), Why> {
    let cell = &w.map[at];
    let trap = matches!(what, Device::Trap(_));
    match cell.ground {
        Ground::Land if cell.owner != by => return Err(Why::NotYours),
        Ground::Land => {}
        Ground::Path if trap && cell.seen.has(by) => {}
        _ => return Err(Why::NotThere),
    }
    if cell.room.is_some() || !(trap || framed(&w.map, at)) { Err(Why::NotThere) } else { Ok(()) }
}

/// Solid on two opposite sides: a door has something to hang on.
fn framed(map: &Map, at: Tile) -> bool {
    let solid = |dx: i32, dy: i32| map.at(i32::from(at.x) + dx, i32::from(at.y) + dy).is_none_or(|t| !map[t].ground.open());
    (solid(-1, 0) && solid(1, 0)) || (solid(0, -1) && solid(0, 1))
}

/// What fills the tile already.
fn standing(w: &World, at: Tile) -> Option<ThingId> {
    let fills = |k: &ThingKind| {
        use ThingKind::*;
        matches!(k, Door { .. } | Trap { .. } | Blueprint { .. } | Core { .. } | Gate | Find(_))
    };
    w.things.iter().find(|(_, t)| !t.gone && t.at.tile() == at && fills(&t.kind)).map(|(id, _)| id)
}

pub fn orders(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for (by, person, order) in w.signed() {
        if !w.keepers.get(usize::from(by.0)).is_some_and(|k| k.plays) {
            continue;
        }
        let answer = match order {
            Order::Place { what, at } => place(w, rules, by, what, at, out),
            Order::Remove { at } => remove(w, rules, by, at, out),
            Order::Lock { door, on } => lock(w, by, door, on),
            Order::Study { what } => {
                study::choose(w, by, what);
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(why) = answer {
            out.push(Event::Refused(by, person, why));
        }
    }
}

fn place(w: &mut World, rules: &Rules, by: Keeper, what: Device, at: Tile, out: &mut Vec<Event>) -> Result<(), Why> {
    can_place(w, rules, by, what, at)?;
    let row = rules.device(what);
    if !w.keeper(by).spend(row.cost) {
        return Err(Why::NoGold);
    }
    w.add_thing(ThingKind::Blueprint { what, left: row.craft, built: 0 }, at.middle(), by);
    out.push(Event::Tile(at));
    Ok(())
}

fn remove(w: &mut World, rules: &Rules, by: Keeper, at: Tile, out: &mut Vec<Event>) -> Result<(), Why> {
    if at.x >= w.map.w || at.y >= w.map.h {
        return Err(Why::NotThere);
    }
    let id = standing(w, at).ok_or(Why::NotThere)?;
    let Some(t) = w.things.get(id) else { return Err(Why::NotThere) };
    if t.owner != by {
        return Err(Why::NotYours);
    }
    let money = match t.kind {
        ThingKind::Blueprint { what, .. } => rules.device(what).cost,
        ThingKind::Door { kind, .. } => rules.device(Device::Door(kind)).cost / 2,
        ThingKind::Trap { kind, .. } => rules.device(Device::Trap(kind)).cost / 2,
        _ => return Err(Why::NotThere),
    };
    take_away(w, id, out);
    pay_back(w, by, money, at);
    Ok(())
}

/// What the vaults can't hold lies on the floor.
fn pay_back(w: &mut World, to: Keeper, money: u32, at: Tile) {
    let rest = w.keeper(to).earn(money).min(u32::from(u16::MAX));
    if rest > 0 {
        w.add_thing(ThingKind::Gold(rest as u16), at.middle(), to);
    }
}

/// Removes a device and opens the tile when it was a door.
pub fn take_away(w: &mut World, id: ThingId, out: &mut Vec<Event>) {
    let Some(t) = w.things.get_mut(id) else { return };
    t.gone = true;
    let at = t.at.tile();
    if matches!(t.kind, ThingKind::Door { .. }) {
        w.asks.land.push(LandAsk::Latch { at, latch: Latch::None });
    }
    out.push(Event::Tile(at));
}

fn lock(w: &mut World, by: Keeper, at: Tile, on: bool) -> Result<(), Why> {
    if at.x >= w.map.w || at.y >= w.map.h {
        return Err(Why::NotThere);
    }
    let door = standing(w, at).and_then(|id| w.things.get(id)).filter(|t| matches!(t.kind, ThingKind::Door { .. }));
    let Some(door) = door else { return Err(Why::NotThere) };
    if door.owner != by {
        return Err(Why::NotYours);
    }
    // Nobody finds a way out of a locked tile.
    if on && somebody(w, at, |_| true) {
        return Err(Why::TooSoon);
    }
    let latch = if on { Latch::Locked } else { Latch::Shut };
    if w.map[at].latch != latch {
        w.asks.land.push(LandAsk::Latch { at, latch });
    }
    Ok(())
}

fn somebody(w: &World, at: Tile, who: impl Fn(&Creature) -> bool) -> bool {
    w.crowd.near(at.middle(), ONE).any(|(id, p)| p.tile() == at && w.creatures.get(id).is_some_and(&who))
}

/// Blueprints that are set up become doors and traps; those that lost their ground are paid back.
pub fn finish(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let look = w.tick.is_multiple_of(HZ);
    let drafts: Vec<_> = w
        .things
        .iter()
        .filter_map(|(id, t)| match t.kind {
            ThingKind::Blueprint { what, left, built } if !t.gone && (look || (left == 0 && built >= BUILT)) => {
                Some((id, what, t.at.tile(), t.owner, left == 0 && built >= BUILT))
            }
            _ => None,
        })
        .collect();
    for (id, what, at, owner, ready) in drafts {
        // A blueprint has no walls of its own: dug free, claimed by another or under a room, it can't stand.
        if ground(w, owner, what, at).is_err() {
            take_away(w, id, out);
            if usize::from(owner.0) < w.keepers.len() {
                pay_back(w, owner, rules.device(what).cost, at);
            }
            continue;
        }
        if !ready {
            continue;
        }
        let row = rules.device(what);
        let kind = match what {
            // A foe in a shut door would find no way out; wait until it has gone on. A friend walks through.
            Device::Door(_) if somebody(w, at, |c| !w.company.friends(owner, c.keeper)) => continue,
            Device::Door(kind) => {
                w.asks.land.push(LandAsk::Latch { at, latch: Latch::Shut });
                ThingKind::Door { kind, health: row.health }
            }
            Device::Trap(kind) => ThingKind::Trap { kind, health: row.health, shots: row.shots, ready_at: w.tick + HZ },
        };
        take_away(w, id, out);
        w.add_thing(kind, at.middle(), owner);
    }
}
