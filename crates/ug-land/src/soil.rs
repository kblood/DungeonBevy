//! What becomes of a tile: dug, mined, claimed, made strong, shut, turned.

use crate::sight;
use ug_contract::*;

/// Another keeper's floor takes so many times the work of nobody's.
const FOREIGN: u16 = 2;
/// Workers get only one in so many points into another's strong wall.
const STRONG: u32 = 10;

pub fn answer(w: &mut World, rules: &Rules, ask: LandAsk, out: &mut Vec<Event>) {
    let (at, by) = match ask {
        LandAsk::Dig { at, by, .. } | LandAsk::Mined { at, by, .. } | LandAsk::Claim { at, by, .. } => (at, by),
        LandAsk::Fortify { at, by, .. } | LandAsk::See { at, by, .. } | LandAsk::Turn { at, owner: by, .. } => (at, by),
        LandAsk::Latch { at, .. } => (at, NOBODY),
    };
    if w.map.at(i32::from(at.x), i32::from(at.y)).is_none() || usize::from(by.0) >= OWNERS {
        return;
    }
    match ask {
        LandAsk::Dig { points, .. } => dig(w, rules, at, by, points, out),
        LandAsk::Mined { gold, .. } => {
            let cell = &mut w.map[at];
            if cell.ground == Ground::Gold {
                cell.left = cell.left.saturating_sub(gold);
                if cell.left == 0 {
                    open(w, at, by, out);
                }
            }
        }
        LandAsk::Claim { points, .. } => claim(w, rules, at, by, points, out),
        LandAsk::Fortify { points, .. } => fortify(w, rules, at, by, points),
        LandAsk::Latch { latch, .. } => shut(w, at, latch),
        LandAsk::See { radius, .. } => sight::disc(w, at, radius, by),
        LandAsk::Turn { ground, owner, .. } => turn(w, rules, at, ground, owner),
    }
}

fn dig(w: &mut World, rules: &Rules, at: Tile, by: Keeper, points: u16, out: &mut Vec<Event>) {
    let (tick, nr) = (w.tick, w.map.nr(at) as u32);
    let cell = &mut w.map[at];
    let full = match cell.ground {
        Ground::Earth | Ground::Gold => rules.base.earth,
        Ground::Wall => rules.base.wall,
        _ => return,
    };
    if cell.hard == 0 {
        // Whoever made the tile forgot to say how hard it is.
        cell.hard = full.max(1);
    }
    let mut points = u32::from(points);
    if cell.ground == Ground::Wall && cell.owner != by && by != HEROES {
        // Rounded up or down by the tick, so that few points still come through in the end.
        points = points / STRONG + u32::from((tick + nr) % STRONG < points % STRONG);
    }
    cell.hard = cell.hard.saturating_sub(points.min(u32::from(u16::MAX)) as u16);
    if cell.hard == 0 {
        open(w, at, by, out);
    }
}

fn open(w: &mut World, at: Tile, by: Keeper, out: &mut Vec<Event>) {
    let old = w.map[at];
    w.map[at] = Cell { ground: Ground::Path, seen: old.seen, room: old.room, ..Cell::default() };
    w.links.opened(&w.map, at);
    w.changed.push(at);
    out.push(Event::Dug(at, by));
    sight::disc(w, at, 1, by);
    // A hole in somebody's wall: he knows at once.
    for t in w.map.sides(at) {
        let cell = w.map[t];
        if cell.owner < HEROES && cell.ground.open() {
            sight::disc(w, at, 1, cell.owner);
        }
    }
}

fn floor_of(cell: &Cell, by: Keeper) -> bool {
    cell.owner == by && matches!(cell.ground, Ground::Land | Ground::Bridge)
}

/// Whether work on claiming this tile leads to something. For whoever hands out work.
pub fn claimable(w: &World, by: Keeper, at: Tile) -> bool {
    if w.map.at(i32::from(at.x), i32::from(at.y)).is_none() {
        return false;
    }
    let cell = &w.map[at];
    let core = || w.room_at(at).is_some_and(|(_, r)| r.kind == RoomKind::Core && w.state(r.owner).core.is_some());
    by < HEROES
        && matches!(cell.ground, Ground::Path | Ground::Land | Ground::Bridge)
        && !w.company.friends(by, cell.owner)
        && cell.latch == Latch::None
        && w.map.sides(at).any(|t| floor_of(&w.map[t], by))
        && !core()
}

/// Points of `by` on a tile; what another has begun there is lost.
fn work(cell: &mut Cell, by: Keeper, points: u16, needs: u16) -> bool {
    if cell.done_for != by {
        (cell.done, cell.done_for) = (0, by);
    }
    cell.done = cell.done.saturating_add(points);
    let ready = cell.done >= needs;
    if ready {
        (cell.done, cell.done_for) = (0, NOBODY);
    }
    ready
}

fn claim(w: &mut World, rules: &Rules, at: Tile, by: Keeper, points: u16, out: &mut Vec<Event>) {
    if !claimable(w, by, at) {
        return;
    }
    let cell = &mut w.map[at];
    let needs = rules.base.claim.saturating_mul(if cell.owner == NOBODY { 1 } else { FOREIGN });
    if work(cell, by, points, needs) {
        cell.owner = by;
        if cell.ground == Ground::Path {
            cell.ground = Ground::Land;
        }
        w.changed.push(at);
        out.push(Event::Claimed(at, by));
        sight::disc(w, at, 2, by);
    }
}

/// Whether this earth can be made strong by `by`. Not where he or a friend wants to dig: a friend's mark is theirs to carry out.
pub fn fortifiable(w: &World, by: Keeper, at: Tile) -> bool {
    if w.map.at(i32::from(at.x), i32::from(at.y)).is_none() {
        return false;
    }
    let cell = &w.map[at];
    let mates = w.map.mates_of(by);
    by < HEROES
        && cell.ground == Ground::Earth
        && cell.marked.0 & mates.0 == 0
        && w.map.sides(at).any(|t| floor_of(&w.map[t], by))
}

fn fortify(w: &mut World, rules: &Rules, at: Tile, by: Keeper, points: u16) {
    if !fortifiable(w, by, at) {
        return;
    }
    let cell = &mut w.map[at];
    if work(cell, by, points, rules.base.fortify) {
        (cell.ground, cell.owner, cell.hard) = (Ground::Wall, by, rules.base.wall.max(1));
        w.changed.push(at);
    }
}

fn shut(w: &mut World, at: Tile, latch: Latch) {
    let cell = &mut w.map[at];
    if cell.latch == latch || latch != Latch::None && !cell.ground.open() {
        return;
    }
    cell.latch = latch;
    w.changed.push(at);
    if latch == Latch::None { w.links.opened(&w.map, at) } else { w.links.closed() }
}

fn turn(w: &mut World, rules: &Rules, at: Tile, ground: Ground, owner: Keeper) {
    let edge = at.x == 0 || at.y == 0 || at.x + 1 >= w.map.w || at.y + 1 >= w.map.h;
    let fixed = w.room_at(at).is_some_and(|(_, r)| matches!(r.kind, RoomKind::Core | RoomKind::Gate));
    let old = w.map[at];
    if edge && ground.open() || fixed && !matches!(ground, Ground::Land | Ground::Bridge) || (old.ground, old.owner) == (ground, owner) {
        return;
    }
    // Nobody is walled in alive, whoever came first in this tick. What the hand holds hangs above it.
    let buries = |c: &Creature| !c.gone && c.driver != Driver::Hand && c.tile() == at;
    if old.ground.open() && !ground.open() && w.creatures.iter().any(|(_, c)| buries(c)) {
        return;
    }
    let base = &rules.base;
    let hard = match ground {
        Ground::Earth | Ground::Gold => base.earth.max(1),
        Ground::Wall => base.wall.max(1),
        _ => 0,
    };
    let left = match ground {
        Ground::Gold | Ground::Gems if old.left > 0 => old.left,
        Ground::Gold | Ground::Gems => base.gold_in_seam.max(1),
        _ => 0,
    };
    let owner = if matches!(ground, Ground::Land | Ground::Bridge | Ground::Wall) { owner } else { NOBODY };
    let latch = if ground.open() { old.latch } else { Latch::None };
    w.map[at] = Cell { ground, owner, latch, room: old.room, left, hard, seen: old.seen, ..Cell::default() };
    if !old.ground.open() && ground.open() && ground != Ground::Lava {
        w.links.opened(&w.map, at);
    } else if old.ground.open() || ground.open() {
        w.links.closed();
    }
    w.changed.push(at);
    if owner < HEROES {
        sight::disc(w, at, 1, owner);
    }
}
