//! Who has seen which tile. Sight stays for good.

use ug_contract::*;

/// Tiles a creature sees at most, whatever its kind: larger halls light up while it walks.
const FAR: u8 = 6;
/// Ticks between two looks of a creature that has moved to another tile, and of one that stays.
const MOVED: u32 = 10;
const STAYED: u32 = 100;
/// Ticks between two looks of doors, traps and cores.
const THINGS: u32 = 40;
/// All tiles are gone through once in so many ticks, for the land that was there from the start.
const SWEEP: usize = 64;

fn mark(w: &mut World, t: Tile, by: Keeper) {
    // What one sees, its friends see too.
    let mates = w.map.mates_of(by);
    let cell = &mut w.map[t];
    if cell.seen.0 & mates.0 == mates.0 {
        return;
    }
    cell.seen.0 |= mates.0;
    for k in (0..OWNERS as u8).map(Keeper).filter(|k| mates.has(*k)) {
        if cell.marked.has(k) && (!cell.ground.diggable() || cell.ground == Ground::Wall && cell.owner != k) {
            // Marked in the dark, and now one sees that there is nothing to dig.
            cell.marked.set(k, false);
        }
    }
    if by != HEROES {
        // What the heroes see changes nothing in the pictures.
        w.changed.push(t);
    }
}

/// A disc, through walls.
pub fn disc(w: &mut World, at: Tile, radius: u8, by: Keeper) {
    if by == NOBODY || usize::from(by.0) >= OWNERS {
        return;
    }
    let r = i32::from(radius);
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r + r
                && let Some(t) = w.map.at(i32::from(at.x) + dx, i32::from(at.y) + dy)
            {
                mark(w, t, by);
            }
        }
    }
}

/// Over open floor, so many steps, with the walls beside it. Shut doors stop it.
fn eyes(w: &mut World, from: Tile, radius: u8, by: Keeper, seen: &mut Vec<Tile>, been: &mut [u32], round: u32) {
    let far = i64::from(radius) * i64::from(radius) + i64::from(radius);
    seen.clear();
    seen.push(from);
    been[w.map.nr(from)] = round;
    let mut next = 0;
    while next < seen.len() {
        let here = seen[next];
        next += 1;
        mark(w, here, by);
        let inside = |t: Tile| {
            let (dx, dy) = (i64::from(t.x) - i64::from(from.x), i64::from(t.y) - i64::from(from.y));
            dx * dx + dy * dy <= far
        };
        if here != from && (!w.map[here].ground.open() || w.map[here].latch != Latch::None) {
            continue;
        }
        for t in w.map.around(here) {
            let nr = w.map.nr(t);
            if been[nr] != round && inside(t) {
                been[nr] = round;
                seen.push(t);
            }
        }
    }
}

pub fn look(w: &mut World, rules: &Rules) {
    let mut lookers: Vec<(Tile, u8, Keeper)> = Vec::new();
    let tick = w.tick;
    let turn = |id: u32, every: u32| tick.wrapping_add(id).is_multiple_of(every);
    for (id, c) in w.creatures.iter_mut() {
        if !turn(id.0, MOVED) || !c.about() || c.keeper == NOBODY {
            continue;
        }
        let here = c.walk.at.tile();
        if c.walk.saw != here || turn(id.0, STAYED) {
            c.walk.saw = here;
            let sight = if c.body.has(Status::Blind) { 1 } else { rules.kind(c.kind).sight.min(FAR) };
            lookers.push((here, sight, c.keeper));
        }
    }
    for (_, t) in w.things.iter().filter(|(id, _)| turn(id.0, THINGS)) {
        let sight = match t.kind {
            ThingKind::Trap { .. } => 3,
            ThingKind::Door { .. } => 1,
            ThingKind::Core { .. } => 5,
            _ => continue,
        };
        lookers.push((t.at.tile(), sight, t.owner));
    }
    let (mut seen, mut been) = (Vec::new(), vec![0; if lookers.is_empty() { 0 } else { w.map.cells.len() }]);
    for (i, (at, radius, by)) in lookers.into_iter().enumerate() {
        if by != NOBODY && w.map.at(i32::from(at.x), i32::from(at.y)).is_some() {
            eyes(w, at, radius, by, &mut seen, &mut been, i as u32 + 1);
        }
    }
    for nr in (tick as usize % SWEEP..w.map.cells.len()).step_by(SWEEP) {
        let cell = &w.map.cells[nr];
        if cell.owner < HEROES && matches!(cell.ground, Ground::Land | Ground::Bridge) {
            let (t, owner) = (w.map.tile(nr), cell.owner);
            disc(w, t, 2, owner);
        }
        // Marked in the dark, for example by a script, and nothing to dig there: the mark goes when it is seen.
        let cell = &mut w.map.cells[nr];
        if cell.marked.0 & cell.seen.0 != 0 && !cell.ground.diggable() {
            cell.marked = Keepers::default();
            w.changed.push(w.map.tile(nr));
        }
    }
}
