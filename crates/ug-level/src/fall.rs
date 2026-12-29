//! When several play: who is out, which side has won, and who looks after a dungeon whose person is away.

use crate::{neighbours, story};
use ug_contract::*;

/// How well the computer minds a dungeon for somebody: well enough to keep it alive.
const SKILL: u16 = 300;

/// `Order::Computer`, before anybody thinks or acts in this tick.
pub fn hand_over(w: &mut World) {
    for (by, order) in w.orders() {
        let Order::Computer { on } = order else { continue };
        if by >= HEROES {
            continue;
        }
        if on {
            if !w.state(by).plays || w.company.is_out(by) || w.state(by).computer.is_some() {
                continue;
            }
            w.keeper(by).computer = Some(Rival { skill: SKILL, ..Rival::default() });
            // It knows nothing of what the person held on to: eyes and hand are let go.
            unlock(w, by);
            if w.state(by).magic.eyes.is_some() {
                at_once(w, by, Order::Release);
            }
            let holds = !w.state(by).magic.hand.is_empty() || w.state(by).magic.hand_gold > 0;
            if let Some(at) = w.core(by).filter(|_| holds) {
                at_once(w, by, Order::Drop { at, all: true });
            }
        } else if w.keeper(by).computer.take().is_some() {
            // Its march is not the person's. Unasked: one it ordered in the last tick is still in the queue, ahead of this.
            at_once(w, by, Order::Flag { at: None });
        }
    }
}
/// The computer never turns a key, and a locked door lets not even its owner through: it would be shut in for good.
fn unlock(w: &mut World, by: Keeper) {
    let doors: Vec<Tile> = w
        .things
        .iter()
        .filter(|(_, t)| !t.gone && t.owner == by && matches!(t.kind, ThingKind::Door { .. }))
        .map(|(_, t)| t.at.tile())
        .collect();
    for door in doors {
        at_once(w, by, Order::Lock { door, on: false });
    }
}
/// For the systems after this one, in this very tick.
fn at_once(w: &mut World, by: Keeper, order: Order) {
    w.queue.push(Command { tick: w.tick, by, order });
}

/// Writes down who fell in this tick; `Some` when that ends the game.
///
/// The side that alone still has somebody wins, named by its lowest number. If the last ones of all sides fall in the same tick,
/// nobody has won and the heroes get the land: no number or order of the chairs decides a dead heat. Where everybody was on one
/// side from the start there is no rival side to outlast, and the game goes on until all are out.
pub fn fallen(w: &mut World, out: &mut Vec<Event>) -> Option<Keeper> {
    let mut gave_up = Keepers::default();
    for (by, order) in w.orders() {
        if order == Order::GiveUp && by < HEROES {
            gave_up.set(by, true);
        }
    }
    let keepers = || (0..HEROES.0).map(Keeper);
    let now: Vec<Keeper> = keepers()
        .filter(|k| w.state(*k).plays && !w.company.is_out(*k) && (gave_up.has(*k) || story::lost(w, *k)))
        .collect();
    if now.is_empty() {
        return None;
    }
    for &k in &now {
        w.company.out.push((k, w.tick));
        // Whoever gave up still has a fire: it goes out as one that was beaten out.
        if let Some(core) = w.state(k).core
            && let Some(thing) = w.things.get_mut(core).filter(|t| !t.gone)
        {
            thing.gone = true;
            out.push(Event::CoreLost(k));
        }
    }
    let standing = |k: &Keeper| w.state(*k).plays && !w.company.is_out(*k);
    let Some(first) = keepers().find(standing) else { return Some(HEROES) };
    let was_in = |k: &Keeper| w.state(*k).plays || w.company.is_out(*k);
    let others_left = keepers().filter(standing).any(|k| !w.company.friends(first, k));
    let had_others = keepers().filter(was_in).any(|k| !w.company.friends(first, k));
    if !others_left && had_others {
        return keepers().filter(was_in).find(|k| w.company.friends(first, *k));
    }
    // The game goes on without them: raids and the computer let them be.
    for k in now {
        let state = w.keeper(k);
        (state.plays, state.computer) = (false, None);
    }
    None
}

/// Whom a wave is for. Waves grow, so plain turns would give the second keeper the larger one of every pair: after each round
/// the order turns about (0 1, 1 0, 0 1).
fn whom(w: &World, wave: u16) -> Option<Keeper> {
    let targets: Vec<Keeper> = (0..HEROES.0).map(Keeper).filter(|k| w.state(*k).plays && w.core(*k).is_some()).collect();
    let n = targets.len();
    if n == 0 {
        return None;
    }
    let nr = usize::from(wave.max(1) - 1);
    let place = if (nr / n).is_multiple_of(2) { nr % n } else { n - 1 - nr % n };
    targets.get(place).copied()
}

/// `ug-invade` gives the waves out by plain turns; while one gathers, before it has chosen a way, it gets its keeper here.
pub fn aim_waves(w: &mut World) {
    for nr in 0..w.town.parties.len() {
        let party = &w.town.parties[nr];
        if party.wave > 0
            && party.mood == PartyMood::Gather
            && let Some(keeper) = whom(w, party.wave)
        {
            w.town.parties[nr].against = keeper;
        }
    }
}

/// The stairs of the duel are half a tile nearer to one corner than to the other. So the heroes come up on the side of the hall
/// that is as far from whom the next wave is for as the other side is from the other. Other lands keep their entrance.
pub fn turn_entrance(w: &mut World) {
    let gathering = w.town.parties.iter().any(|p| p.mood == PartyMood::Gather);
    if w.story.level != "duel" || w.town.entrance.is_none() || !w.town.waiting.is_empty() || gathering {
        return;
    }
    let near = neighbours::ENTRANCE;
    let far = Tile::new(w.map.w - 1 - near.x, w.map.h - 1 - near.y);
    w.town.entrance = Some(if whom(w, w.town.wave) == Some(Keeper(1)) { far } else { near });
}
