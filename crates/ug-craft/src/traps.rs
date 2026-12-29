//! Traps: who springs them and what they do.

use ug_contract::*;

/// The gong and the clouds spring when somebody is so near, in parts; the snap when a foot is on it.
const GONG_HEARS: i32 = ONE * 3 / 2;
const CLOUD_FEELS: i32 = ONE;
const FOOT: i32 = ONE * 3 / 5;
/// Tiles along the corridor at which the boulder is let go: it needs a run.
const BOULDER_SEES: usize = 5;
/// Parts a tick.
const DART_SPEED: i32 = speed(1000);
const BOULDER_SPEED: i32 = speed(400);
const SNAP_HOLDS: u32 = secs(3);
const CLOUD_LASTS: u32 = secs(5);
/// Hundredths of the usual speed in the frost.
const FROST_SPEED: i32 = 50;
/// The gong: friends who hear it strike harder, for so long, by so many hundredths.
const RALLY: u32 = secs(8);
const RALLY_POWER: i32 = 125;
/// The same news again after so long.
const NEWS: u32 = secs(30);

struct Ready {
    id: ThingId,
    kind: TrapKind,
    at: Pos,
    owner: Keeper,
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let mut ready = Vec::new();
    for (id, t) in w.things.iter().filter(|(_, t)| !t.gone) {
        // Every other tick is often enough: nobody crosses a tile in two.
        if let ThingKind::Trap { kind, health: 1.., shots: 1.., ready_at } = t.kind
            && ready_at <= w.tick
            && w.turn_of(id.0, 2)
        {
            ready.push(Ready { id, kind, at: t.at, owner: t.owner });
        }
    }
    for trap in ready {
        spring(w, rules, &trap, out);
    }
}

/// Whether this creature can set the trap off.
fn wakes(w: &World, c: &Creature, rules: &Rules, trap: &Ready) -> bool {
    let kind = rules.kind(c.kind);
    let on_foot = !kind.flies || !matches!(trap.kind, TrapKind::Snap | TrapKind::Boulder);
    c.about() && w.foes(c.keeper, trap.owner) && on_foot && !kind.has(Trick::Disarms) && !c.body.has(Status::Away)
}

/// The nearest enemy within reach that nothing hides.
fn nearest(w: &World, rules: &Rules, trap: &Ready, reach: i32) -> Option<(CreatureId, Pos)> {
    w.crowd
        .near(trap.at, reach)
        .filter(|(id, p)| w.creatures.get(*id).is_some_and(|c| wakes(w, c, rules, trap)) && clear(&w.map, trap.at, *p))
        .min_by_key(|(id, p)| (p.dist2(trap.at), *id))
}

fn free(cell: &Cell) -> bool {
    cell.ground.open() && cell.latch == Latch::None
}

/// Nothing solid and no door on the straight line, looked at every half tile.
fn clear(map: &Map, a: Pos, b: Pos) -> bool {
    let parts = a.dist(b) / (ONE / 2) + 1;
    (1..=parts).all(|i| {
        let p = Pos { x: a.x + (b.x - a.x) * i / parts, y: a.y + (b.y - a.y) * i / parts };
        map.at(p.x / ONE, p.y / ONE).is_some_and(|t| free(&map[t]))
    })
}

fn spring(w: &mut World, rules: &Rules, trap: &Ready, out: &mut Vec<Event>) {
    let row = rules.device(Device::Trap(trap.kind));
    let from = Source::Trap(trap.kind);
    let wide = i32::from(row.radius) * ONE + ONE / 2;
    let reach = match trap.kind {
        TrapKind::Gong => GONG_HEARS,
        TrapKind::Dart => wide,
        TrapKind::Gas | TrapKind::Frost => CLOUD_FEELS,
        TrapKind::Snap => FOOT,
        TrapKind::Boulder => 0,
    };
    let mut aim = trap.at;
    if trap.kind == TrapKind::Boulder {
        let Some(end) = lane(w, rules, trap) else { return };
        aim = end.middle();
        // `ug-fight` rolls it on to the wall and hurts everybody it passes.
        let kind = ThingKind::Shot { from, by: None, to: aim, target: None, speed: BOULDER_SPEED };
        out.push(Event::Shot(w.add_thing(kind, trap.at, trap.owner)));
    } else {
        let Some((foe, there)) = nearest(w, rules, trap, reach) else { return };
        let mut cloud = |status, power| {
            let until = w.tick + CLOUD_LASTS;
            w.add_thing(ThingKind::Cloud { from, status, power, radius: wide, until, by: None }, trap.at, trap.owner);
        };
        match trap.kind {
            TrapKind::Gong => ring(w, rules, trap, wide, out),
            TrapKind::Dart => {
                aim = there;
                let kind = ThingKind::Shot { from, by: None, to: there, target: Some(Foe::Creature(foe)), speed: DART_SPEED };
                out.push(Event::Shot(w.add_thing(kind, trap.at, trap.owner)));
            }
            TrapKind::Snap => {
                hurt(w, trap.owner, foe, row.power, Element::Physical, from);
                w.asks.afflict.push(Afflict { whom: foe, status: Status::Root, ticks: SNAP_HOLDS, power: 0, by: None });
            }
            TrapKind::Gas => cloud(Status::Poison, row.power),
            TrapKind::Frost => {
                cloud(Status::Slow, FROST_SPEED);
                let near: Vec<_> = w.crowd.near(trap.at, wide).map(|(id, _)| id).collect();
                for id in near {
                    if w.creatures.get(id).is_some_and(|c| w.foes(c.keeper, trap.owner)) {
                        hurt(w, trap.owner, id, row.power, Element::Cold, from);
                    }
                }
            }
            TrapKind::Boulder => {}
        }
    }
    let tick = w.tick;
    if let Some(ThingKind::Trap { shots, ready_at, .. }) = w.things.get_mut(trap.id).map(|t| &mut t.kind) {
        *ready_at = tick + row.wait;
        // A gong is not used up by ringing.
        if trap.kind != TrapKind::Gong {
            *shots -= 1;
        }
    }
    out.push(Event::TrapSprung(trap.id, trap.kind, trap.at));
    if !matches!(trap.kind, TrapKind::Dart | TrapKind::Boulder) {
        out.push(Event::Strike { from, who: None, at: trap.at, aim });
    }
}

fn hurt(w: &mut World, keeper: Keeper, whom: CreatureId, harm: i32, element: Element, from: Source) {
    w.asks.hurt.push(Hurt { whom: Foe::Creature(whom), harm, element, by: None, from: Some(from), keeper });
}

/// Friends who hear it take heart, and the keeper hears it, too.
fn ring(w: &mut World, rules: &Rules, trap: &Ready, wide: i32, out: &mut Vec<Event>) {
    let friends: Vec<_> = w.crowd.near(trap.at, wide).map(|(id, _)| id).collect();
    for whom in friends {
        if w.creatures.get(whom).is_some_and(|c| c.keeper == trap.owner && !rules.kind(c.kind).worker) {
            w.asks.afflict.push(Afflict { whom, status: Status::Rally, ticks: RALLY, power: RALLY_POWER, by: None });
        }
    }
    let tick = w.tick;
    let Some(state) = w.keepers.get_mut(usize::from(trap.owner.0)) else { return };
    if state.craft.alarm_at <= tick {
        state.craft.alarm_at = tick + NEWS;
        out.push(Event::Alarm(trap.owner, trap.at.tile(), News::UnderAttack));
    }
}

/// The end of the straight lane in which an enemy stands: where the boulder stops.
fn lane(w: &World, rules: &Rules, trap: &Ready) -> Option<Tile> {
    let from = trap.at.tile();
    let foes: Vec<Tile> = w
        .crowd
        .near(trap.at, BOULDER_SEES as i32 * ONE + ONE / 2)
        .filter(|(id, _)| w.creatures.get(*id).is_some_and(|c| wakes(w, c, rules, trap)))
        .map(|(_, p)| p.tile())
        .collect();
    if foes.is_empty() {
        return None;
    }
    let run = |dx: i32, dy: i32| -> Vec<Tile> {
        (1..)
            .map_while(|i| w.map.at(i32::from(from.x) + dx * i, i32::from(from.y) + dy * i))
            .take_while(|t| free(&w.map[*t]) && !matches!(w.map[*t].ground, Ground::Water | Ground::Lava))
            .collect()
    };
    // Where most of them are; the longer lane when one of them stands on the trap itself.
    let mut best: Option<(usize, usize, Tile)> = None;
    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        let tiles = run(dx, dy);
        let Some(end) = tiles.last().copied() else { continue };
        let ahead = foes.iter().filter(|t| **t == from || tiles.iter().take(BOULDER_SEES).any(|l| l == *t)).count();
        if ahead > 0 && best.is_none_or(|(n, long, _)| (ahead, tiles.len()) > (n, long)) {
            best = Some((ahead, tiles.len(), end));
        }
    }
    best.map(|b| b.2)
}
