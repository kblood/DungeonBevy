//! What workers do: dig, mine, claim, fortify, haul, set up, drag. Writes `Creature::work`; drives [`Driver::Work`].
//!
//! `choose` finds the best task near a worker, `toil` carries one out, `drag` and `gold` are the errands with something in hand.
//! Nothing is booked anywhere: who does what is counted anew each tick from the workers' own tasks, so nothing can leak.
//!
//! Owner: lane `work`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod choose;
mod drag;
mod gold;
mod help;
#[cfg(test)]
mod tests;
mod toil;

use choose::Board;
use toil::End;
use ug_contract::*;

/// Between two looks for work when there was none.
const LOOK_AGAIN: u32 = HZ;
/// How long a worker keeps away from a task it could not reach, and from one it was chased from.
const AVOID: u32 = secs(10);
const AVOID_SCARED: u32 = secs(6);
/// The hand's wish counts so long.
const ASKED: u32 = secs(60);

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let ids = w.creatures.ids();
    for &id in &ids {
        off_duty(w, rules, id);
        help::ends(w, rules, id);
    }
    let mut board = Board::new(w);
    // Another one begins each tick, so that nobody waits long for a search.
    let start = w.tick as usize % ids.len().max(1);
    for id in ids[start..].iter().chain(&ids[..start]).copied() {
        if w.creatures.get(id).is_some_and(|c| c.driver == Driver::Work && !c.gone) {
            on_duty(w, rules, &mut board, id, out);
        }
        help::begins(w, rules, &mut board, id);
    }
}

/// Fled, beaten, or in a hand: gives back task and burden.
fn off_duty(w: &mut World, rules: &Rules, id: CreatureId) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.driver == Driver::Work {
        return;
    }
    if !rules.kind(c.kind).worker {
        if c.work.task.is_some() {
            c.work = Work { avoid: std::mem::take(&mut c.work.avoid), ..Work::default() };
        }
        return;
    }
    c.work.drags = None;
    if let Some(task) = c.work.task.take() {
        c.work.began = 0;
        if c.driver == Driver::Fight {
            avoid(&mut c.work, task, tick + AVOID_SCARED);
        }
    }
    match c.driver {
        Driver::Hand if !c.work.held => {
            c.work = Work { held: true, gold: c.work.gold, told_at: c.work.told_at, ..Work::default() };
        }
        Driver::Down | Driver::Captive if c.work.gold > 0 => {
            let (at, gold) = (c.walk.at, std::mem::take(&mut c.work.gold));
            gold::spill(w, at, gold);
        }
        _ => {}
    }
}

fn on_duty(w: &mut World, rules: &Rules, board: &mut Board, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.body.has(Status::Stun) || c.act == Act::Rise && tick.wrapping_sub(c.act_since) < HZ {
        return;
    }
    if c.life.joy > tick {
        c.halt();
        c.does(Act::Cheer, tick);
        return;
    }
    let keeper = c.keeper;
    c.work.avoid.retain(|a| a.1 > tick);
    c.walk.hurry = if c.body.has(Status::Scolded) { 1350 } else { 0 };
    if c.work.asked.is_some() && c.work.asked_until == 0 {
        c.work.asked_until = tick + ASKED;
    }
    if c.work.asked_until != 0 && c.work.asked_until <= tick {
        (c.work.asked, c.work.asked_until) = (None, 0);
    }
    if std::mem::take(&mut c.work.held) {
        c.work.think_at = 0;
        if c.work.asked.is_none()
            && let Some(task) = board.beside_drop(w, rules, id)
            && let Some(c) = w.creatures.get_mut(id)
        {
            (c.work.asked, c.work.asked_until) = (Some(task), tick + ASKED);
        }
    }

    let Some(c) = w.creatures.get(id) else { return };
    if let Some(task) = c.work.task {
        // On its way to the least urgent work it may still think better of it.
        let second_thought = matches!(task, Task::Fortify(_)) && c.work.began == 0 && w.turn_of(id.0, 2 * HZ);
        if !toil::stands(w, id, task) || second_thought {
            board.leave(keeper, task);
            drop_task(w, id);
        }
    }
    if w.creatures.get(id).is_some_and(|c| c.work.task.is_none()) && !think(w, rules, board, id, out) {
        if help::over(w, rules, id) {
            return;
        }
        idle(w, id);
        return;
    }
    let Some(task) = w.creatures.get(id).and_then(|c| c.work.task) else { return };
    let end = toil::toil(w, rules, id, task, out);
    if end == End::Goes {
        return;
    }
    board.leave(keeper, task);
    drop_task(w, id);
    if end == End::Fails
        && let Some(c) = w.creatures.get_mut(id)
    {
        avoid(&mut c.work, task, tick + AVOID);
    }
}

/// Looks for a task, if it is time; false when it has none afterwards.
fn think(w: &mut World, rules: &Rules, board: &mut Board, id: CreatureId, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let keeper = c.keeper;
    if c.work.think_at > tick || !board.may_search(keeper) {
        return false;
    }
    let mut task = None;
    if c.work.gold > 0 && c.work.gold >= rules.kind(c.kind).carries {
        if gold::room(w, keeper) > 0 && gold::nearest(w, rules, id).is_some() {
            task = Some(Task::Bank);
        } else {
            gold::throw_down(w, id, out);
        }
    }
    let task = task.or_else(|| board.choose(w, rules, id));
    let Some(c) = w.creatures.get_mut(id) else { return false };
    let Some(task) = task else {
        c.work.think_at = tick + LOOK_AGAIN;
        return false;
    };
    c.halt();
    (c.work.task, c.work.task_since, c.work.think_at) = (Some(task), tick, 0);
    (c.work.began, c.work.stalled) = (0, 0);
    board.take(keeper, task);
    true
}

fn drop_task(w: &mut World, id: CreatureId) {
    if let Some(c) = w.creatures.get_mut(id) {
        c.halt();
        (c.work.task, c.work.drags) = (None, None);
        (c.work.began, c.work.stalled, c.work.think_at) = (0, 0, 0);
    }
}

fn avoid(work: &mut Work, task: Task, until: u32) {
    work.avoid.retain(|a| a.0 != task);
    if work.avoid.len() >= 12 {
        work.avoid.remove(0);
    }
    work.avoid.push((task, until));
}

/// Nothing to do anywhere: potters about, not too far from the core.
fn idle(w: &mut World, id: CreatureId) {
    let tick = w.tick;
    let turn = w.turn_of(id.0, 3 * HZ);
    let mut dice = w.dice(Stream::Work, id.0);
    let Some(c) = w.creatures.get(id) else { return };
    let (at, keeper) = (c.tile(), c.keeper);
    let who = Traveller { keeper, fireproof: false, breaks: false };
    let mut goal = None;
    if turn && dice.chance(600) {
        let core = w.core(keeper).filter(|t| t.far(at) > 100 && w.links.beside(&w.map, who, at, *t));
        goal = core.map(Goal::Beside).or_else(|| {
            let to = w.map.at(i32::from(at.x) + dice.between(-3, 3), i32::from(at.y) + dice.between(-3, 3))?;
            let cell = &w.map[to];
            (to != at && cell.owner == keeper && cell.latch == Latch::None && w.links.joined(&w.map, who, at, to)).then_some(Goal::To(to))
        });
    }
    let cheers = turn && goal.is_none() && dice.chance(250);
    let Some(c) = w.creatures.get_mut(id) else { return };
    match goal {
        Some(goal) => c.go(goal),
        None if turn || c.walk.state != Going::Walking => c.halt(),
        None => {}
    }
    if c.walk.goal.is_some() {
        c.does(Act::Go, tick);
    } else if cheers {
        c.does(Act::Cheer, tick);
    } else if c.act != Act::Cheer || tick.wrapping_sub(c.act_since) > 2 * HZ {
        c.does(Act::Stand, tick);
    }
}
