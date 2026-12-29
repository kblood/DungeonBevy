//! What a fighter wants: to notice, to take a foe, to let go, to run, to help a friend.

use crate::blow;
use crate::field::{Field, Fighter, clear, door_at};
use crate::heart;
use crate::moves::{self, RUN};
use crate::pick::{self, Sees};
use ug_contract::*;

/// Ticks between two looks: in peace and in a fight.
const LOOK: u32 = 9;
const LOOK_AGAIN: u32 = 22;
/// Stays on its guard so long after the last foe before it goes home.
const CALM: u32 = secs(2);
const FLIGHT: u32 = secs(6);
const FLEES_AGAIN: u32 = secs(14);
const WORKER_FEARS: i32 = 9 * ONE / 2;
/// How far a whistle carries.
pub const HEARS: i32 = 9 * ONE;

pub fn think(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    let fighting = c.driver == Driver::Fight;
    if c.fight.thrown.is_some() || c.body.has(Status::Stun) || c.body.has(Status::Away) {
        if matches!(c.fight.foe, Some(Foe::Creature(id)) if field.get(id).is_none()) {
            // Beaten or carried off while it saw stars.
            c.fight.foe = None;
        }
        if fighting {
            moves::stand(c, tick, None);
        } else if c.body.has(Status::Stun) {
            c.halt();
        }
        return;
    }
    let struck = c.body.hurt_at + 1 >= tick && c.body.hurt_at > 0;
    if fighting && c.fight.flees_until > tick {
        return run(w, rules, field, me);
    }
    if struck && !fighting {
        c.fight.look_at = tick;
    }
    let (waits, foe) = (tick < c.fight.look_at, c.fight.foe);
    if waits && !fighting {
        return;
    }
    if waits && foe.is_some_and(|f| field.place(w, f).is_some()) {
        return act(w, rules, field, me, out);
    }
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    let first = c.fight.look_at == 0;
    c.fight.look_at = tick + if fighting { LOOK_AGAIN } else { LOOK + if first { me.id.0 % LOOK } else { 0 } };
    if me.worker {
        return worker(w, rules, field, me, out);
    }
    if fighting { look_again(w, rules, field, me, out) } else { look(w, rules, field, me, out) }
}

/// In peace.
fn look(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(me.id) else { return };
    let kind = rules.kind(me.kind);
    let rallies = c.driver == Driver::Life && c.life.plan == Plan::Rally;
    if (c.driver == Driver::Raid || rallies)
        && let Going::Door(t) = c.walk.state
        && let Some((door, owner)) = door_at(w, t)
        && w.foes(me.keeper, owner)
    {
        return engage(w, me, Foe::Thing(door));
    }
    if rallies && let Some(door) = helps(w, field, me, c) {
        return engage(w, me, door);
    }
    if kind.has(Trick::Heals) && heal(w, rules, field, me, false, out) {
        return;
    }
    let Some(c) = w.creatures.get(me.id) else { return };
    if !field.enemies_of(w, me.keeper) {
        return;
    }
    let hit = c.fight.hit_by.is_some_and(|h| h.1 + 40 > w.tick);
    let mut far = pick::sight(c, rules);
    if c.raid.going_home || c.life.plan == Plan::Leave {
        // On its way out it only strikes at who stands in the way.
        far = far.min(3 * ONE / 2);
    } else if kind.flees > 0 && me.share < i32::from(kind.flees) && !hit {
        far = far.min(2 * ONE);
    }
    if let Some(foe) = pick::foe(w, rules, field, me, far) {
        engage(w, me, foe);
    }
}
/// The strange door a friend close by is breaking: those behind him lend a hand.
fn helps(w: &World, field: &Field, me: &Fighter, c: &Creature) -> Option<Foe> {
    let shuns = c.fight.shuns.filter(|s| s.1 > w.tick).map(|s| s.0);
    let door = |id: ThingId| {
        w.things.get(id).is_some_and(|t| !t.gone && matches!(t.kind, ThingKind::Door { .. }) && w.foes(me.keeper, t.owner))
    };
    let foes = field.friends(w, me, 3 * ONE).filter_map(|f| f.foe).filter(|f| Some(*f) != shuns);
    foes.into_iter().find(|f| matches!(f, Foe::Thing(id) if door(*id)))
}
pub fn engage(w: &mut World, me: &Fighter, foe: Foe) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    c.give(Driver::Fight);
    // Not all at the same moment: a short look before the first step.
    c.fight.pause_until = c.fight.pause_until.max(tick + 2 + me.id.0 % 5);
    (c.fight.foe, c.fight.foe_since, c.fight.near_at) = (Some(foe), tick, tick);
    c.fight.look_at = tick + LOOK_AGAIN + me.id.0 % 7;
    c.does(Act::Stand, tick);
}
/// Back to whoever drives it in peace.
pub fn go_home(w: &mut World, rules: &Rules, id: CreatureId, rest: u32) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.fight.foe = None;
    c.fight.detour.clear();
    c.fight.flees_until = 0;
    c.fight.look_at = tick + rest;
    if c.driver == Driver::Fight {
        let home = c.home(rules);
        c.give(home);
        c.does(Act::Stand, tick);
    }
}

fn look_again(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    let tick = w.tick;
    if afraid(w, rules, field, me) {
        return flee(w, me.id, FLIGHT);
    }
    let rested = |c: &Creature| (c.fight.fled_at == 0 || c.fight.fled_at + FLEES_AGAIN < tick) && !c.body.has(Status::Root);
    if w.creatures.get(me.id).is_some_and(rested) && heart::panics(w, rules, field, me) {
        w.whim(me.id, Whim::Panic, None, out);
        return flee(w, me.id, FLIGHT);
    }
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    // Can't get at it: another one.
    let stuck = matches!(c.walk.state, Going::NoWay) || c.fight.near_at.max(c.fight.foe_since) + moves::PATIENCE < tick;
    if stuck && let Some(foe) = c.fight.foe {
        c.fight.shuns = Some((foe, tick + secs(6)));
        c.fight.foe = None;
        c.halt();
    }
    let (old, leaves) = (c.fight.foe, c.raid.going_home);
    let far = if leaves { 2 * ONE } else { pick::sight(c, rules) + ONE };
    match pick::foe(w, rules, field, me, far) {
        Some(new) => {
            if Some(new) != old {
                heart::tell_protect(w, field, me, new, out);
            }
            set_foe(w, me.id, new);
        }
        // Round the corner: goes after it for a while.
        None if !leaves && old.is_some_and(|f| field.place(w, f).is_some()) => {}
        None => return calm(w, rules, me),
    }
    act(w, rules, field, me, out);
}
fn set_foe(w: &mut World, id: CreatureId, foe: Foe) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.fight.foe != Some(foe) {
        (c.fight.foe, c.fight.foe_since) = (Some(foe), tick);
        c.fight.step_until = 0;
        c.fight.detour.clear();
        c.halt();
    }
}
/// Nobody left: looks about for a moment.
fn calm(w: &mut World, rules: &Rules, me: &Fighter) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    if c.fight.foe.take().is_some() {
        c.fight.foe_since = tick;
    }
    if c.fight.foe_since + CALM < tick || c.raid.going_home || me.worker {
        go_home(w, rules, me.id, LOOK);
    } else {
        c.halt();
        c.does(Act::Guard, tick);
        c.fight.look_at = tick + LOOK;
    }
}

/// With a foe: strikes, or gets into place.
fn act(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(me.id) else { return };
    let kind = rules.kind(me.kind);
    // A strange door in the way becomes the foe, its own locked one is a reason to give up.
    let mut shut_out = false;
    if let Going::Door(t) = c.walk.state {
        match door_at(w, t) {
            // It is on that door already, but went for a hurt friend behind it: first the door.
            Some((door, _)) if c.fight.foe == Some(Foe::Thing(door)) => shut_out = true,
            Some((door, owner)) if w.foes(me.keeper, owner) => return set_foe(w, me.id, Foe::Thing(door)),
            _ => {
                if let Some(c) = w.creatures.get_mut(me.id) {
                    c.fight.shuns = c.fight.foe.map(|f| (f, tick + secs(6)));
                }
                return calm(w, rules, me);
            }
        }
    }
    let Some(c) = w.creatures.get(me.id) else { return };
    let Some(foe) = c.fight.foe else { return };
    let Some(place) = field.place(w, foe) else { return };
    if c.walk.state == Going::NoWay {
        // Looks for another one next tick, and doesn't choose this one again.
        if let Some(c) = w.creatures.get_mut(me.id) {
            c.fight.look_at = tick;
        }
        return;
    }
    let sees = Sees { foe: Some(foe), place, gap: me.at.dist(place.at) - me.radius - place.radius, clear: clear(&w.map, me.at, place.at) };
    let stepping = c.fight.step_until > tick && c.walk.state == Going::Walking && c.walk.goal.is_some();
    if tick >= c.fight.pause_until && !stepping {
        if kind.has(Trick::Heals) && heal(w, rules, field, me, !shut_out, out) {
            return;
        }
        if let Some(slot) = pick::slot(w, rules, field, me, &sees) {
            return blow::begin(w, rules, me, slot, Some(foe), place.at, out);
        }
    }
    moves::close_in(w, rules, field, me, foe, &sees, out);
}

/// Heals hurt friends before anything else. True when it does so, or is on its way to one.
fn heal(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, walks: bool, out: &mut Vec<Event>) -> bool {
    let tick = w.tick;
    let row = rules.kind(me.kind).attack(Slot::Special);
    let Some(c) = w.creatures.get(me.id) else { return false };
    if c.level < row.level || c.fight.ready[Slot::Special as usize] > tick || c.act == Act::Sleep {
        return false;
    }
    if pick::worst_friend(w, field, me, row.radius * 9 / 10).is_some() {
        if c.driver != Driver::Fight
            && let Some(c) = w.creatures.get_mut(me.id)
        {
            c.give(Driver::Fight);
            (c.fight.foe, c.fight.foe_since) = (None, tick);
            c.fight.look_at = tick + LOOK_AGAIN;
        }
        blow::begin(w, rules, me, Slot::Special, None, me.at, out);
        return true;
    }
    let Some(friend) = pick::worst_friend(w, field, me, 7 * ONE).filter(|f| walks && f.share < 50).map(|f| f.id) else { return false };
    let Some(c) = w.creatures.get_mut(me.id) else { return false };
    if c.walk.state == Going::NoWay {
        return false;
    }
    moves::go(c, tick, Goal::Near(friend, row.radius * 3 / 4), RUN);
    true
}

// ---- fear -----------------------------------------------------------------------------------------------------------------------

/// Hurt so badly that it runs, and nobody there who gives it heart.
fn afraid(w: &World, rules: &Rules, field: &Field, me: &Fighter) -> bool {
    let kind = rules.kind(me.kind);
    let Some(c) = w.creatures.get(me.id) else { return false };
    kind.flees > 0
        && me.share < i32::from(kind.flees)
        && c.body.hurt_at + secs(3) > w.tick
        && (c.fight.fled_at == 0 || c.fight.fled_at + FLEES_AGAIN < w.tick)
        && !c.body.has(Status::Root)
        && !heartened(w, rules, field, me)
}
pub fn heartened(w: &World, rules: &Rules, field: &Field, me: &Fighter) -> bool {
    w.creatures.get(me.id).is_some_and(|c| c.body.has(Status::Rally))
        || field.friends(w, me, 5 * ONE).any(|f| rules.kind(f.kind).has(Trick::Heartens))
}
pub fn flee(w: &mut World, id: CreatureId, ticks: u32) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.give(Driver::Fight);
    c.halt();
    c.fight.blow = None;
    (c.fight.flees_until, c.fight.fled_at) = (tick + ticks, tick);
    // The moment after it, `run` chooses the way.
    c.fight.foe = None;
    c.does(Act::Stand, tick);
}
fn run(w: &mut World, rules: &Rules, field: &Field, me: &Fighter) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(me.id) else { return };
    let scared = c.body.has(Status::Fear);
    let near = field.foes(w, me, 7 * ONE).filter(|f| !f.worker).map(|f| me.at.dist(f.at)).min();
    let long = tick - c.fight.fled_at;
    let cornered = !scared && long > 20 && c.walk.state != Going::Walking && near.is_some_and(|d| d < 2 * ONE);
    if near.is_none() && long > 30 || cornered {
        // Next it looks round: a cornered one fights, since it does not run twice in a short time.
        if cornered && let Some(c) = w.creatures.get_mut(me.id) {
            (c.fight.flees_until, c.fight.look_at) = (tick, tick);
            c.halt();
        } else {
            go_home(w, rules, me.id, LOOK);
        }
        return;
    }
    let fresh = c.walk.goal.is_none() || matches!(c.walk.state, Going::NoWay | Going::Door(_));
    let done = c.walk.state == Going::There && w.turn_of(me.id.0, 6);
    if !fresh && !done {
        return;
    }
    let who = Traveller { breaks: false, ..c.traveller(rules) };
    let home = if me.keeper == HEROES { w.town.entrance } else { w.core(me.keeper) };
    let to = home
        .filter(|t| !scared && fresh && !matches!(c.walk.state, Going::NoWay | Going::Door(_)) && t.far(me.at.tile()) > 30)
        .filter(|t| w.links.joined(&w.map, who, me.at.tile(), *t) && !toward_foes(w, field, me, t.middle()));
    let to = to.or_else(|| moves::away_tile(w, field, me, who, 4, None));
    let Some(c) = w.creatures.get_mut(me.id) else { return };
    match to {
        Some(t) => moves::go(c, tick, Goal::To(t), RUN),
        None => moves::stand(c, tick, None),
    }
}
/// The first steps that way lead into the arms of an enemy.
fn toward_foes(w: &World, field: &Field, me: &Fighter, to: Pos) -> bool {
    let ahead = me.at.toward(to, 2 * ONE);
    field.foes(w, me, 3 * ONE).any(|f| !f.worker && f.at.dist(ahead) < f.at.dist(me.at))
}

/// Workers don't fight, they run; only with their back to the wall they scratch.
fn worker(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, out: &mut Vec<Event>) {
    if !field.enemies_of(w, me.keeper) {
        return calm(w, rules, me);
    }
    let Some(c) = w.creatures.get(me.id) else { return };
    let seen = |f: &&Fighter| !f.worker && !f.unseen && clear(&w.map, me.at, f.at);
    let foe = field.foes(w, me, WORKER_FEARS).filter(seen).min_by_key(|f| (me.at.dist2(f.at), f.id)).map(|f| (f.id, me.at.dist(f.at)));
    let rested = c.fight.fled_at == 0 || c.fight.fled_at + secs(5) < w.tick;
    match foe {
        Some(_) if rested => flee(w, me.id, secs(4)),
        Some((id, d)) if d < 2 * ONE => {
            if c.driver == Driver::Fight {
                set_foe(w, me.id, Foe::Creature(id));
            } else {
                engage(w, me, Foe::Creature(id));
            }
            act(w, rules, field, me, out);
        }
        _ if c.driver == Driver::Fight => go_home(w, rules, me.id, LOOK),
        _ => {}
    }
}

/// Friends without a foe come and help: the whistle of a gang.
pub fn call(w: &mut World, rules: &Rules, field: &Field, me: &Fighter, foe: Foe) {
    let Some(place) = field.place(w, foe) else { return };
    let come: Vec<Fighter> = field
        .friends(w, me, HEARS)
        .filter(|f| f.id != me.id && !f.worker && f.foe.is_none() && !f.runs)
        .filter(|f| w.creatures.get(f.id).is_some_and(|c| c.driver == Driver::Life && pick::can_reach(w, rules, c, place.at.tile())))
        .copied()
        .take(4)
        .collect();
    for f in come {
        engage(w, &f, foe);
    }
}
