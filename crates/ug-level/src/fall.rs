//! When several play: who is out, which side has won, and who looks after a dungeon whose person is away.

use crate::{corners, neighbours, story};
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
            for person in 0..w.state(by).magic.persons() {
                let magic = &w.state(by).magic;
                let (looks, holds) = (magic.eyes_of(person).is_some(), !magic.hand_of(person).is_empty() || magic.gold_of(person) > 0);
                if looks {
                    w.queue.push(Command { tick: w.tick, by, person, order: Order::Release });
                }
                if let Some(at) = w.core(by).filter(|_| holds) {
                    w.queue.push(Command { tick: w.tick, by, person, order: Order::Drop { at, all: true } });
                }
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
    w.queue.push(Command { tick: w.tick, by, person: 0, order });
}

/// Writes down who fell in this tick; `Some` when that ends the game.
///
/// The side that alone still has somebody wins, named by its lowest number. If the last ones of all sides fall in the same tick,
/// nobody has won and the heroes get the land: no number or order of the chairs decides a dead heat. Where everybody was on one
/// side from the start there is no rival side to outlast, and the game goes on until all are out.
pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) -> Option<Keeper> {
    let playing_before = dungeons_standing(w);
    let mut gave_up = Keepers::default();
    // Only the first person of a dungeon can give it up: the other one is a guest there.
    for (by, person, order) in w.signed() {
        if order == Order::GiveUp && by < HEROES && person == 0 {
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
        abandon(w, rules, k);
        let state = w.keeper(k);
        (state.plays, state.computer) = (false, None);
    }
    // With fewer dungeons standing the waves come more seldom: the one under way is put off by the same measure.
    let playing_after = dungeons_standing(w);
    if playing_after > 0 && playing_after < playing_before && w.town.next_wave != u32::MAX && w.town.next_wave > w.tick {
        let left = w.town.next_wave - w.tick;
        w.town.next_wave = w.tick + left * playing_before / playing_after;
    }
    None
}

/// How many dungeons stand: those whose person, or computer, still plays.
fn dungeons_standing(w: &World) -> u32 {
    (0..HEROES.0).filter(|k| w.state(Keeper(*k)).plays).count() as u32
}

/// What becomes of a dungeon whose person is out while the others play on. Its creatures wake as sleepers that join whoever finds
/// them first, as the sleepers of the land do; its workers crumble; its prisoners walk home. Doors open, traps and the
/// gold on the floor belong to nobody, and the hand, the eyes and the flag are let go.
fn abandon(w: &mut World, rules: &Rules, k: Keeper) {
    let tick = w.tick;
    let magic = &mut w.keeper(k).magic;
    magic.hand.clear();
    magic.falling.clear();
    magic.held.clear();
    magic.hand_gold = 0;
    magic.eyes = None;
    magic.flag = None;
    magic.more.clear();
    let ids: Vec<CreatureId> =
        w.creatures.iter().filter(|(_, c)| !c.gone && (c.keeper == k || c.captive.is_some_and(|p| p.of == k))).map(|(id, _)| id).collect();
    // Whoever is in a fight with one of them lets go: a foe that is no foe any more would be stared at for ever.
    for (_, c) in w.creatures.iter_mut().filter(|(_, c)| matches!(c.fight.foe, Some(Foe::Creature(foe)) if ids.contains(&foe))) {
        (c.fight.foe, c.fight.look_at) = (None, tick);
    }
    for id in ids {
        // Prisoners of this dungeon, also those in the hand: out they go, each back to its own life.
        if let Some(c) = w.creatures.get_mut(id)
            && c.captive.is_some_and(|p| p.of == k)
        {
            c.captive = None;
            let home = c.home(rules);
            // Also whoever still lies on the floor: a hero who gets up has had enough.
            c.raid.going_home = home == Driver::Raid;
            if c.driver != Driver::Down {
                c.give(home);
                c.halt();
                c.does(Act::Stand, tick);
                (c.raid.think_at, c.life.think_at) = (0, 0);
            }
            continue;
        }
        let worker = w.creatures.get(id).is_some_and(|c| rules.kind(c.kind).worker);
        let Some(c) = w.creatures.get_mut(id) else { continue };
        if worker || c.driver == Driver::Down {
            c.gone = true;
        } else if c.captive.is_some() {
            // It sits in somebody else's cells and has no home left: whoever does not talk it round sees it go to the town.
            c.keeper = HEROES;
            c.fight = Fight::default();
        } else {
            c.keeper = NOBODY;
            // Whom it fought is no foe of a sleeper.
            c.fight = Fight::default();
            c.give(Driver::Life);
            c.halt();
            c.does(Act::Sleep, tick);
        }
    }
    let doors: Vec<Tile> = w
        .things
        .iter()
        .filter(|(_, t)| !t.gone && t.owner == k && matches!(t.kind, ThingKind::Door { .. }))
        .map(|(_, t)| t.at.tile())
        .collect();
    for at in doors {
        w.map[at].latch = Latch::None;
    }
    w.links.closed();
    w.links.refresh(&w.map);
    for (_, t) in w.things.iter_mut().filter(|(_, t)| !t.gone && t.owner == k) {
        match t.kind {
            ThingKind::Trap { .. } | ThingKind::Door { .. } | ThingKind::Core { .. } | ThingKind::Blueprint { .. } => t.gone = true,
            _ => t.owner = NOBODY,
        }
    }
}

/// The orders of those who are out do nothing; the others' orders are kept as they were.
pub fn silence(w: &mut World) {
    let plays: Vec<bool> = (0..HEROES.0).map(|k| w.state(Keeper(k)).plays).collect();
    w.queue.retain(|c| c.by >= HEROES || plays.get(usize::from(c.by.0)).copied().unwrap_or(false));
}

/// With four standing, each block of four waves gives every keeper one place, and the three blocks are different: over twelve
/// waves everybody has three and the sum of their wave numbers differs by one at most.
const FOUR: [[usize; 4]; 3] = [[0, 1, 2, 3], [1, 2, 3, 0], [3, 0, 2, 1]];

/// The orders with which somebody lets go of all they hold and look through, for whoever leaves this dungeon.
pub fn let_go(w: &World, k: Keeper) -> [Order; 2] {
    [Order::Release, Order::Drop { at: w.core(k).unwrap_or_default(), all: true }]
}

/// Whom a wave is for. Waves grow, so plain turns would give the second keeper the larger one of every pair: after each round
/// the order turns about (0 1, 1 0, 0 1). With four it is [`FOUR`]. Somebody has to be the first all the same: with more than two
/// the number of the land says who, not the number of the chair.
pub(crate) fn whom(w: &World, wave: u16) -> Option<Keeper> {
    let targets: Vec<Keeper> = (0..HEROES.0).map(Keeper).filter(|k| w.state(*k).plays && w.core(*k).is_some()).collect();
    let n = targets.len();
    if n == 0 {
        return None;
    }
    let nr = usize::from(wave.max(1) - 1);
    let place = match n {
        4 => FOUR[(nr / 4) % FOUR.len()][nr % 4],
        _ if (nr / n).is_multiple_of(2) => nr % n,
        _ => n - 1 - nr % n,
    };
    let turned = if n > 2 { (w.seed % n as u64) as usize } else { 0 };
    targets.get((place + turned) % n).copied()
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
/// that is as far from whom the next wave is for as the other side is from the other. On the land of four they come up in the
/// stairs of the quarter the wave is for. Other lands keep their entrance.
pub fn turn_entrance(w: &mut World) {
    let gathering = w.town.parties.iter().any(|p| p.mood == PartyMood::Gather);
    if w.town.entrance.is_none() || !w.town.waiting.is_empty() || gathering {
        return;
    }
    match w.story.level.as_str() {
        "duel" => {
            let near = neighbours::ENTRANCE;
            let far = Tile::new(w.map.w - 1 - near.x, w.map.h - 1 - near.y);
            w.town.entrance = Some(if whom(w, w.town.wave) == Some(Keeper(1)) { far } else { near });
        }
        corners::KEY => {
            let k = whom(w, w.town.wave).map_or(0, |k| corners::quarter(w.seed, k));
            w.town.entrance = Some(corners::stairs(k));
        }
        _ => {}
    }
}
