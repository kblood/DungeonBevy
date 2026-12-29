//! Plans from their beginning to their end. A plan has a place; on the way it has [`TRAVEL`] ticks, there it has until `Life::until`.

use crate::{
    doing,
    places::{self, Book},
    think, whims,
};
use ug_contract::*;

/// Longest way to a place. Whoever is not there by then does something else.
const TRAVEL: u32 = secs(75);
/// A plan that failed is not tried again so soon.
const BARRED: u32 = secs(15);
/// Hurry over 1400 is a run.
const RUNS: u16 = 1600;

/// Another driver has it: whatever it was about is over.
pub fn forget(c: &mut Creature, tick: u32) {
    let life = &mut c.life;
    if life.plan != Plan::Idle || life.place.is_some() {
        (life.plan, life.place, life.there, life.meal) = (Plan::Idle, None, false, None);
    }
    life.whim = None;
    life.until = 0;
    life.think_at = tick;
    if c.driver == Driver::Fight {
        // Whatever the hand meant, there were foes.
        life.dropped = false;
    }
    if c.driver == Driver::Captive {
        (life.bed, life.asked, life.hunger, life.owed) = (None, None, 0, 0);
    }
}

pub fn stop(c: &mut Creature) {
    c.halt();
    c.walk.hurry = 0;
    c.spot = None;
    (c.life.place, c.life.there, c.life.meal) = (None, false, None);
    (c.life.whim, c.life.whom) = (None, None);
}

/// Stands about for so long.
pub fn idle(w: &mut World, id: CreatureId, ticks: u32) {
    rest(w, id, ticks, Act::Stand);
}
fn rest(w: &mut World, id: CreatureId, ticks: u32, act: Act) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    stop(c);
    if c.life.plan != Plan::Idle {
        c.life.last = c.life.plan;
    }
    (c.life.plan, c.life.plan_since, c.life.there, c.life.until) = (Plan::Idle, tick, true, tick + ticks);
    c.does(act, tick);
}

/// Done, or as much as it wanted.
pub fn finish(w: &mut World, id: CreatureId, act: Act) {
    if let Some(c) = w.creatures.get_mut(id)
        && c.life.asked.is_some_and(|a| a.0 == c.life.plan)
    {
        (c.life.asked, c.life.asked_room) = (None, None);
    }
    rest(w, id, HZ / 2 + (id.0 % 8), act);
}
/// Came to nothing.
pub fn fail(w: &mut World, id: CreatureId) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let plan = c.life.plan;
    if matches!(plan, Plan::Sleep | Plan::FindBed) {
        // The bed is out of reach: another one, or the floor.
        c.life.bed = None;
    }
    bar(&mut c.life, plan, tick);
    finish(w, id, Act::Stand);
}
fn bar(life: &mut Life, plan: Plan, tick: u32) {
    // Those furious try the gate again only after a while, or they would do nothing else.
    let long = if plan == Plan::Leave { 4 * BARRED } else { BARRED };
    life.barred.retain(|b| b.0 != plan);
    life.barred.push((plan, tick + long));
}

pub fn room_for(plan: Plan) -> Option<RoomKind> {
    Some(match plan {
        Plan::FindBed => RoomKind::Den,
        Plan::Train => RoomKind::DrillYard,
        Plan::Study => RoomKind::Study,
        Plan::Craft => RoomKind::Forge,
        Plan::Pray => RoomKind::Shrine,
        Plan::Bathe => RoomKind::Pool,
        _ => return None,
    })
}

/// Finds a place and sets off. False, and barred for a while, when there is none.
pub fn begin(w: &mut World, rules: &Rules, book: &mut Book, id: CreatureId, plan: Plan, dice: &mut Dice) -> bool {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return false };
    let (wish, mut meal) = (c.life.asked_room, None);
    let place = match plan {
        Plan::Idle | Plan::Whim => None,
        // Without a bed where it stands.
        Plan::Sleep => c.life.bed.filter(|b| w.links.joined(&w.map, places::legs(rules, c), c.tile(), *b)).or(Some(c.tile())),
        Plan::Eat => places::meal(w, rules, book, c).map(|(food, t)| {
            meal = Some(food);
            t
        }),
        Plan::FetchPay => places::till(w, rules, c, dice),
        Plan::Guard => guard(w, rules, book, c, wish, dice),
        Plan::Rally => w.state(c.keeper).magic.flag.and_then(|flag| places::round_flag(w, rules, id, c, flag)),
        Plan::Leave => places::way_out(w, rules, c),
        Plan::Wander => places::stroll(w, rules, book, id, c, dice),
        _ => room_for(plan).and_then(|kind| places::in_room(w, rules, book, c, kind, wish, dice)),
    };
    let spot = place.filter(|t| w.room_at(*t).is_some_and(|(_, r)| r.kind != RoomKind::Cells && r.spots.binary_search(t).is_ok()));
    let Some(c) = w.creatures.get_mut(id) else { return false };
    let Some(place) = place else {
        bar(&mut c.life, plan, tick);
        return false;
    };
    stop(c);
    if c.life.plan != Plan::Idle {
        c.life.last = c.life.plan;
    }
    let life = &mut c.life;
    (life.plan, life.plan_since, life.until, life.place, life.meal) = (plan, tick, 0, Some(place), meal);
    let hungry = life.hunger > 900;
    // Only who has looked for a free place takes it: at a meal, a till or the flag others may stand as well, and whoever
    // drops asleep on the floor does not own that tile.
    if !matches!(plan, Plan::Eat | Plan::FetchPay | Plan::Wander | Plan::Leave | Plan::Rally)
        && (plan != Plan::Sleep || c.life.bed == Some(place))
    {
        c.spot = spot;
    }
    book.take(place);
    c.walk.hurry = match plan {
        Plan::Rally | Plan::FetchPay => RUNS,
        Plan::Eat if hungry => RUNS,
        Plan::Leave => 1200,
        Plan::Wander => 800,
        _ => 0,
    };
    true
}

/// Watches posts, vaults if that is its nature, recruits if it leads, and captives.
fn guard(w: &World, rules: &Rules, book: &Book, c: &Creature, wish: Option<RoomId>, dice: &mut Dice) -> Option<Tile> {
    let first = match wish.and_then(|r| w.rooms.get(r)) {
        Some(room) => room.kind,
        None if rules.kind(c.kind).has(Trick::GuardsVault) => RoomKind::Vault,
        None if rules.kind(c.kind).has(Trick::Leads) && recruits(w, c.keeper) && dice.chance(600) => RoomKind::DrillYard,
        None if w.state(c.keeper).jail.captives > 0 && dice.chance(500) => RoomKind::Cells,
        None => RoomKind::GuardPost,
    };
    places::in_room(w, rules, book, c, first, wish, dice)
        .or_else(|| if first == RoomKind::GuardPost { None } else { places::in_room(w, rules, book, c, RoomKind::GuardPost, None, dice) })
}

fn recruits(w: &World, k: Keeper) -> bool {
    w.creatures.iter().any(|(_, c)| c.keeper == k && c.driver == Driver::Life && c.life.plan == Plan::Train)
}

/// So long it stays once it is there.
fn stint(plan: Plan, dice: &mut Dice) -> u32 {
    let mut about = |low, high| dice.between(low * HZ as i32, high * HZ as i32) as u32;
    match plan {
        Plan::Idle => about(1, 3),
        Plan::FindBed => about(2, 3),
        Plan::Sleep => about(85, 95),
        Plan::Eat => about(4, 5),
        Plan::FetchPay => about(8, 10),
        Plan::Train | Plan::Study | Plan::Craft => about(25, 45),
        Plan::Guard => about(40, 70),
        Plan::Pray | Plan::Bathe => about(15, 30),
        Plan::Wander => about(3, 9),
        Plan::Rally => u32::MAX / 2,
        Plan::Leave | Plan::Whim => 0,
    }
}

/// One tick of one creature.
pub fn drive(w: &mut World, rules: &Rules, book: &mut Book, id: CreatureId, second: bool, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.driver != Driver::Life {
        return;
    }
    if c.act == Act::Rise && c.act_since + secs(1) + HZ / 2 > tick {
        return;
    }
    let calm = !matches!(c.life.plan, Plan::Eat | Plan::Sleep | Plan::Leave | Plan::Whim);
    if c.life.joy > 0 && calm {
        let cheers = std::mem::take(&mut c.life.joy) > tick;
        if cheers {
            rest(w, id, secs(2), Act::Cheer);
            return;
        }
    }
    if c.life.plan == Plan::Whim {
        return whims::drive(w, rules, id, out);
    }
    let (keeper, life) = (c.keeper, &c.life);
    let busy = life.there
        && life.until > tick
        && !life.dropped
        && matches!(life.plan, Plan::Idle | Plan::Eat | Plan::FetchPay | Plan::FindBed | Plan::Sleep);
    let sleeps = life.plan == Plan::Sleep;
    let due = tick >= life.think_at;
    // Only the flag wakes a sleeper.
    if due && (!busy || sleeps && w.state(keeper).magic.flag.is_some()) {
        think::think(w, rules, book, id, out);
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.life.there {
        doing::stay(w, rules, id, second, out);
    } else {
        travel(w, rules, id);
    }
}

fn travel(w: &mut World, rules: &Rules, id: CreatureId) {
    let (tick, again) = (w.tick, w.turn_of(id.0, HZ));
    // Under the flag a full corridor is not the end of the way, and before a strange door ug-fight takes over.
    let waits = w.creatures.get(id).filter(|c| c.life.plan == Plan::Rally).is_some_and(|c| match c.walk.state {
        Going::Door(t) => w.foes(c.keeper, w.map[t].owner),
        Going::NoWay => c.life.place.is_some_and(|t| w.links.joined(&w.map, places::to_flag(w, rules, c), c.tile(), t)),
        _ => false,
    });
    let mut dice = w.dice(Stream::Life, id.0 ^ 0x4000_0000);
    let Some(c) = w.creatures.get_mut(id) else { return };
    let Some(place) = c.life.place.filter(|_| c.life.plan != Plan::Idle) else {
        // From an old save, or another has broken the plan off.
        stop(c);
        (c.life.plan, c.life.think_at) = (Plan::Idle, tick);
        c.does(Act::Stand, tick);
        return;
    };
    let here = c.tile() == place;
    // Nobody pushes to the very middle of a full tile.
    let there = c.walk.goal == Some(Goal::To(place)) && c.walk.state == Going::There
        || here && (c.life.plan == Plan::Sleep && c.life.bed != Some(place) || c.walk.at.dist(place.middle()) < ONE / 8);
    if there {
        c.halt();
        c.walk.hurry = 0;
        c.life.there = true;
        c.life.until = tick + stint(c.life.plan, &mut dice);
        if let Some((plan, until)) = c.life.asked
            && plan == c.life.plan
            && !matches!(plan, Plan::Eat | Plan::FetchPay | Plan::FindBed | Plan::Sleep)
        {
            c.life.until = c.life.until.max(until);
        }
        face(w, id, place);
        return;
    }
    if !waits && matches!(c.walk.state, Going::NoWay | Going::Door(_)) || c.life.plan_since + TRAVEL < tick {
        return fail(w, id);
    }
    if waits {
        if again && c.walk.state == Going::NoWay {
            c.halt();
        }
        c.does(Act::Stand, tick);
        return;
    }
    c.go(Goal::To(place));
    c.does(Act::Go, tick);
}

/// Towards the furniture beside it, else the middle of the room.
fn face(w: &mut World, id: CreatureId, place: Tile) {
    let Some((_, room)) = w.room_at(place) else { return };
    let to = w.map.around(place).find(|t| room.fittings.binary_search(t).is_ok()).or(room.tiles.get(room.tiles.len() / 2).copied());
    if let Some(to) = to.filter(|t| *t != place)
        && let Some(c) = w.creatures.get_mut(id)
    {
        look(c, to.middle());
    }
}
pub fn look(c: &mut Creature, at: Pos) {
    let to = Pos { x: at.x - c.walk.at.x, y: at.y - c.walk.at.y };
    if to != (Pos { x: 0, y: 0 }) {
        c.walk.look = to;
    }
}
