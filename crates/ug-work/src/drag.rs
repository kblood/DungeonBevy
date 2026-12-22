//! The fallen: friends to their bed, beaten enemies to the cells. `ug-land` keeps whoever is named in `work.drags` beside its worker,
//! `ug-fight` lets nobody end while it is dragged.

use crate::toil::{self, End, Reach};
use ug_contract::*;

/// A friend who lies where it gets well: on its bed, in any den, or round the core. The same rule as in `ug-fight`.
pub fn at_rest(w: &World, c: &Creature) -> bool {
    let t = c.tile();
    let den = w.room_at(t).is_some_and(|(_, r)| r.owner == c.keeper && r.kind == RoomKind::Den);
    den || c.life.bed == Some(t) || w.core(c.keeper).is_some_and(|core| core.x.abs_diff(t.x) <= 1 && core.y.abs_diff(t.y) <= 1)
}

/// Places in the cells where nobody sits, lies or is being brought. `body` itself doesn't count.
fn free_places(w: &World, k: Keeper, body: CreatureId) -> Vec<Tile> {
    let mut used = w.taken();
    for (_, c) in w.creatures.iter().filter(|(id, c)| *id != body && !c.gone) {
        if matches!(c.driver, Driver::Down | Driver::Captive) {
            used.insert(c.tile());
        }
        if let (Some(other), Some(Goal::To(t))) = (c.work.drags, c.walk.goal)
            && other != body
        {
            used.insert(t);
        }
    }
    w.rooms_of(k, RoomKind::Cells)
        .flat_map(|(_, r)| if r.spots.is_empty() { &r.tiles } else { &r.spots })
        .filter(|t| !used.contains(t))
        .copied()
        .collect()
}
/// Free places less those who have set out for a captive but not yet for its place.
pub fn places_left(w: &World, k: Keeper) -> usize {
    let free = free_places(w, k, CreatureId(0)).len();
    let coming = w.creatures.iter().filter(|(_, c)| {
        let Some(Task::Drag(body)) = c.work.task else { return false };
        c.keeper == k && !(c.work.drags.is_some() && c.walk.goal.is_some()) && w.creatures.get(body).is_some_and(|b| b.keeper != k)
    });
    free.saturating_sub(coming.count())
}

fn target(w: &World, rules: &Rules, id: CreatureId, body: CreatureId) -> Option<Goal> {
    let (c, b) = (w.creatures.get(id)?, w.creatures.get(body)?);
    let (at, who) = (c.tile(), c.traveller(rules));
    let open = |t: &Tile| w.links.joined(&w.map, who, at, *t);
    if b.keeper == c.keeper {
        let bed = b.life.bed.filter(open).map(Goal::To);
        return bed.or_else(|| w.core(c.keeper).filter(|t| w.links.beside(&w.map, who, at, *t)).map(Goal::Beside));
    }
    free_places(w, c.keeper, body).into_iter().filter(open).min_by_key(|t| (t.far(at), *t)).map(Goal::To)
}

pub fn drag(w: &mut World, rules: &Rules, id: CreatureId, body: CreatureId) -> End {
    let Some(lies) = w.creatures.get(body).map(Creature::tile) else { return End::Done };
    let Some(c) = w.creatures.get(id) else { return End::Done };
    if c.work.drags.is_none() {
        return match toil::reach(w, id, Goal::To(lies)) {
            Reach::Walks => End::Goes,
            Reach::Never => End::Fails,
            Reach::There => take_hold(w, rules, id, body),
        };
    }
    let Some(goal) = c.walk.goal.or_else(|| target(w, rules, id, body)) else { return End::Fails };
    match toil::reach(w, id, goal) {
        Reach::Walks => End::Goes,
        Reach::Never => End::Fails,
        Reach::There => lay_down(w, id, body, goal),
    }
}

fn take_hold(w: &mut World, rules: &Rules, id: CreatureId, body: CreatureId) -> End {
    // Whoever has come first has it: workers of two keepers may want the same one.
    let held = w.creatures.iter().any(|(_, c)| c.work.drags == Some(body));
    let goal = if held { None } else { target(w, rules, id, body) };
    let (Some(goal), Some(c)) = (goal, w.creatures.get_mut(id)) else { return End::Fails };
    c.work.drags = Some(body);
    c.go(goal);
    End::Goes
}

fn lay_down(w: &mut World, id: CreatureId, body: CreatureId, goal: Goal) -> End {
    let Some(c) = w.creatures.get(id) else { return End::Done };
    let (k, here) = (c.keeper, c.tile());
    let spot = if let Goal::To(t) = goal { t } else { here };
    let enemy = w.creatures.get(body).is_some_and(|b| b.keeper != k);
    if enemy && !free_places(w, k, body).contains(&spot) {
        // Somebody sits there now: another place, or none.
        if let Some(c) = w.creatures.get_mut(id) {
            c.halt();
        }
        return End::Goes;
    }
    if let Some(b) = w.creatures.get_mut(body) {
        b.walk.at = spot.middle();
    }
    if let Some(c) = w.creatures.get_mut(id) {
        c.work.drags = None;
    }
    End::Done
}
