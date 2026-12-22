//! Those who live here but know how to dig: when they have nothing better to do they help with what is marked, and then go home.

use crate::choose::Board;
use ug_contract::*;

/// Between two looks round for something to dig.
const LOOKS: u32 = secs(2);
/// Too hungry, tired or hurt for work that is not theirs.
const HUNGRY: u16 = 600;
const TIRED: u16 = 750;
const HURT: i32 = 60;

fn helps(kind: &KindRow, c: &Creature) -> bool {
    !kind.worker && kind.dig > 0 && kind.has(Trick::Tunnels) && c.keeper < HEROES
}
fn fit(w: &World, c: &Creature) -> bool {
    c.life.hunger < HUNGRY && c.life.tired < TIRED && c.body.share() >= HURT && w.state(c.keeper).magic.flag.is_none()
}

pub fn begins(w: &mut World, rules: &Rules, board: &mut Board, id: CreatureId) {
    let Some(c) = w.creatures.get(id) else { return };
    let free = matches!(c.life.plan, Plan::Idle | Plan::Wander | Plan::Guard | Plan::Craft | Plan::Train | Plan::Pray | Plan::Bathe);
    if c.driver != Driver::Life || c.gone || !free || c.life.asked.is_some() || c.life.dropped || !helps(rules.kind(c.kind), c) {
        return;
    }
    if !w.turn_of(id.0, LOOKS) || c.body.has(Status::Stun) || !fit(w, c) {
        return;
    }
    let keeper = c.keeper;
    let marked = w.map.cells.iter().any(|c| c.marked.has(keeper) && matches!(c.ground, Ground::Earth | Ground::Wall));
    if !marked || !board.may_search(keeper) {
        return;
    }
    let tick = w.tick;
    if let Some(c) = w.creatures.get_mut(id) {
        c.work.avoid.retain(|a| a.1 > tick);
    }
    let Some(task) = board.choose(w, rules, id) else { return };
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.give(Driver::Work);
    c.halt();
    c.work = Work { task: Some(task), task_since: tick, avoid: std::mem::take(&mut c.work.avoid), ..Work::default() };
    board.take(keeper, task);
}

/// Its own needs come first again.
pub fn ends(w: &mut World, rules: &Rules, id: CreatureId) {
    let Some(c) = w.creatures.get(id) else { return };
    if c.driver == Driver::Work && !rules.kind(c.kind).worker && !fit(w, c) {
        over(w, rules, id);
    }
}
/// Back to its own life; false for a worker, who has no other.
pub fn over(w: &mut World, rules: &Rules, id: CreatureId) -> bool {
    let Some(c) = w.creatures.get_mut(id) else { return false };
    let home = c.home(rules);
    if home == Driver::Work {
        return false;
    }
    c.halt();
    c.work = Work { avoid: std::mem::take(&mut c.work.avoid), ..Work::default() };
    c.give(home);
    c.does(Act::Stand, w.tick);
    true
}
