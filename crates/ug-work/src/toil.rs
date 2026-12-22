//! Carrying out one task: walk there, then stroke after stroke. Every way and every work has an end.

use crate::{choose, drag, gold};
use ug_contract::*;

/// Ticks between two strokes, and between those of a scolded worker.
const STROKE: u32 = HZ / 2;
const STROKE_SCOLDED: u32 = HZ / 3 + 1;
/// Nobody walks longer than this to one task, and nobody stands in the way longer than that.
const WALK: u32 = secs(120);
const STALLED: u16 = 5 * HZ as u16;
/// After that a digger looks round for something more urgent, and others give up what should long be finished.
const LONG_WORK: u32 = secs(45);
const SHORT_WORK: u32 = secs(30);
const POWDER: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    Goes,
    Done,
    /// Something else for a while.
    Fails,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Walks,
    There,
    Never,
}

/// Whether the task is still one.
pub fn stands(w: &World, id: CreatureId, task: Task) -> bool {
    let Some(c) = w.creatures.get(id) else { return false };
    let k = c.keeper;
    let marked = |t: Tile, like: [Ground; 2]| w.map[t].marked.has(k) && like.contains(&w.map[t].ground);
    match task {
        Task::Dig(t) => marked(t, [Ground::Earth, Ground::Wall]),
        Task::Mine(t) => marked(t, [Ground::Gold, Ground::Gems]),
        Task::Claim(t) => choose::claimable(w, k, t),
        Task::Fortify(t) => choose::fortifiable(w, k, t),
        Task::Haul(id) => w.things.get(id).is_some_and(|t| !t.gone && matches!(t.kind, ThingKind::Gold(1..))),
        Task::Install(id) => {
            let ready = |t: &Thing| matches!(t.kind, ThingKind::Blueprint { left: 0, built: ..1000, .. });
            w.things.get(id).is_some_and(|t| !t.gone && t.owner == k && ready(t))
        }
        Task::Drag(body) => w.creatures.get(body).is_some_and(|b| b.driver == Driver::Down && !b.gone),
        Task::Bank => c.work.gold > 0,
    }
}

/// Sends the worker there and says how it goes.
pub fn reach(w: &mut World, id: CreatureId, goal: Goal) -> Reach {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return Reach::Never };
    c.go(goal);
    let still = c.walk.at == c.walk.was;
    match c.walk.state {
        Going::There => {
            let near = match goal {
                Goal::To(t) => c.walk.at.dist(t.middle()) <= ONE,
                Goal::Beside(t) => c.walk.at.dist(t.middle()) <= ONE * 7 / 4,
                Goal::Near(..) => true,
            };
            if near {
                c.work.stalled = 0;
                return Reach::There;
            }
            // Thrown back by a blow: go again.
            c.halt();
            c.go(goal);
        }
        Going::NoWay | Going::Door(_) => return Reach::Never,
        Going::Walking => {}
    }
    c.work.stalled = if still { c.work.stalled.saturating_add(1) } else { 0 };
    c.does(Act::Go, tick);
    if c.work.stalled > STALLED || tick.wrapping_sub(c.work.task_since) > WALK { Reach::Never } else { Reach::Walks }
}

pub fn toil(w: &mut World, rules: &Rules, id: CreatureId, task: Task, out: &mut Vec<Event>) -> End {
    let place = |w: &World, thing| w.things.get(thing).map(|t| t.at.tile());
    let goal = match task {
        Task::Dig(t) | Task::Mine(t) | Task::Fortify(t) => Some(Goal::Beside(t)),
        Task::Claim(t) => Some(Goal::To(t)),
        Task::Haul(thing) => place(w, thing).map(Goal::To),
        Task::Install(thing) => place(w, thing).map(Goal::Beside),
        Task::Drag(body) => return drag::drag(w, rules, id, body),
        Task::Bank => {
            let going = w.creatures.get(id).and_then(|c| c.walk.goal);
            going.or_else(|| gold::nearest(w, rules, id).map(Goal::To))
        }
    };
    let Some(goal) = goal else { return End::Fails };
    match reach(w, id, goal) {
        Reach::Walks => return End::Goes,
        Reach::Never => return End::Fails,
        Reach::There => {}
    }
    match task {
        Task::Bank => gold::hand_in(w, id, out),
        Task::Haul(thing) => pick_up(w, rules, id, thing),
        _ => return work(w, rules, id, task, goal, out),
    }
    End::Done
}

fn pick_up(w: &mut World, rules: &Rules, id: CreatureId, thing: ThingId) {
    let (Some(c), Some(heap)) = (w.creatures.get_mut(id), w.things.get_mut(thing)) else { return };
    let ThingKind::Gold(n) = &mut heap.kind else { return };
    let takes = rules.kind(c.kind).carries.saturating_sub(c.work.gold).min(*n);
    *n -= takes;
    c.work.gold += takes;
    heap.gone = *n == 0;
}

/// Stands where the work is: one tick of it.
fn work(w: &mut World, rules: &Rules, id: CreatureId, task: Task, goal: Goal, out: &mut Vec<Event>) -> End {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return End::Done };
    let act = match task {
        Task::Dig(_) => Act::Dig,
        Task::Mine(_) => Act::Mine,
        Task::Claim(_) => Act::Claim,
        Task::Fortify(_) => Act::Fortify,
        _ => Act::Install,
    };
    let (Goal::To(at) | Goal::Beside(at)) = goal else { return End::Done };
    if c.work.began == 0 {
        c.work.began = tick;
    }
    let long = tick - c.work.began;
    if matches!(task, Task::Dig(_) | Task::Mine(_)) {
        if long > LONG_WORK {
            return End::Done;
        }
    } else if long > SHORT_WORK {
        return End::Fails;
    }
    c.does(act, tick);
    let (middle, here) = (at.middle(), c.walk.at);
    if middle.dist(here) > ONE / 4 {
        c.walk.look = Pos { x: middle.x - here.x, y: middle.y - here.y };
    }

    let (by, row) = (c.keeper, rules.kind(c.kind));
    let scolded = c.body.has(Status::Scolded);
    let mut points = rules.grown(c.kind, i32::from(row.dig), c.level).max(0) as u32;
    if scolded {
        points = (points * 3 + tick % 2) / 2;
    }
    if row.has(Trick::Tunnels) && w.map[at].ground == Ground::Wall && w.map[at].owner != by {
        // He uses powder, where others only scratch.
        points *= POWDER;
    }
    let points = points.min(1000) as u16;
    let stroke = (tick + id.0).is_multiple_of(if scolded { STROKE_SCOLDED } else { STROKE });
    if stroke {
        out.push(Event::Stroke { at, act, who: id });
    }
    match task {
        Task::Dig(_) => w.asks.land.push(LandAsk::Dig { at, by, points }),
        Task::Claim(_) => w.asks.land.push(LandAsk::Claim { at, by, points }),
        Task::Fortify(_) => w.asks.land.push(LandAsk::Fortify { at, by, points }),
        Task::Install(thing) => {
            if let Some(ThingKind::Blueprint { built, .. }) = w.things.get_mut(thing).map(|t| &mut t.kind) {
                let more = (1000 * u32::from(points) / u32::from(rules.base.install.max(1))).clamp(1, 1000) as u16;
                *built = built.saturating_add(more).min(1000);
            }
        }
        Task::Mine(_) if stroke => return mine(w, rules, id, at),
        _ => {}
    }
    End::Goes
}

/// Half a second's gold with each stroke.
fn mine(w: &mut World, rules: &Rules, id: CreatureId, at: Tile) -> End {
    let gems = w.map[at].ground == Ground::Gems;
    // What colleagues took out in this very tick is not yet off the cell.
    let gone = |a: &LandAsk| match a {
        LandAsk::Mined { at: t, gold, .. } if *t == at => *gold,
        _ => 0,
    };
    let left = if gems { u16::MAX } else { w.map[at].left.saturating_sub(w.asks.land.iter().map(gone).sum()) };
    let a_second = if gems { rules.base.mine_gems } else { rules.base.mine_gold };
    let Some(c) = w.creatures.get_mut(id) else { return End::Done };
    let hands = rules.kind(c.kind).carries.saturating_sub(c.work.gold);
    let gold = (a_second / 2).max(1).min(left).min(hands);
    c.work.gold += gold;
    // Also with nothing: an empty seam falls open then.
    w.asks.land.push(LandAsk::Mined { at, by: c.keeper, gold });
    if gold >= hands { End::Done } else { End::Goes }
}
