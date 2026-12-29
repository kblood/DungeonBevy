//! Ideas of their own: quarrels, showing off, tales by the Ember, a hound after its favourite, a pinched coin, a warning before
//! leaving, and the run to where enemies are. Each creature has a rest between two of them, and each keeper sees the same sort only
//! now and then: often enough to notice, seldom enough not to annoy.

use crate::{
    feels, mood,
    needs::is_bed,
    places::{self, Book},
    plans::{finish, look, stop},
};
use ug_contract::*;

/// Rest of one creature between two ideas.
const REST: u32 = secs(70);
/// Hurry over 1400 is a run; under 1000 it creeps.
const RUNS: u16 = 1450;
const CREEPS: u16 = 750;
/// Gold one pinches, and more for each level.
const PINCH: u32 = 8;
const PINCH_MORE: u32 = 4;
/// Defenders come from so far, in units of [`Tile::far`]; sleepers and those badly hurt only from very near.
const HEARS: u32 = 240;
const WAKES: u32 = 60;

pub fn feel(w: &mut World, rules: &Rules, id: CreatureId, why: Reason, amount: i32, ticks: u32) {
    let until = w.tick + ticks;
    if let Some(c) = w.creatures.get_mut(id)
        && feels(rules.kind(c.kind), c.keeper)
    {
        mood::because(&mut c.life, why, amount, until);
    }
}

/// Sets the plan; `ticks` is the longest it can last. Nothing is said yet.
fn set(w: &mut World, id: CreatureId, what: Whim, whom: Option<CreatureId>, place: Option<Tile>, ticks: u32) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    // Whoever does it where it stands keeps its place.
    let spot = c.spot.filter(|s| place == Some(*s) && c.tile() == *s);
    stop(c);
    c.spot = spot;
    let life = &mut c.life;
    if life.plan != Plan::Whim {
        life.last = life.plan;
    }
    (life.plan, life.plan_since, life.until, life.place) = (Plan::Whim, tick, tick + ticks, place);
    (life.whim, life.whom, life.think_at) = (Some(what), whom, tick);
}
fn start(w: &mut World, id: CreatureId, what: Whim, whom: Option<CreatureId>, place: Option<Tile>, ticks: u32, out: &mut Vec<Event>) {
    set(w, id, what, whom, place, ticks);
    w.whim(id, what, whom, out);
}

/// Has nothing better to do, and has had no idea for a while.
fn free(w: &World, c: &Creature) -> bool {
    let life = &c.life;
    c.driver == Driver::Life
        && !c.gone
        && c.act != Act::Rise
        && !life.dropped
        && life.asked.is_none()
        && life.hunger < 850
        && life.tired < 900
        && matches!(life.plan, Plan::Idle | Plan::Wander | Plan::Guard | Plan::Pray | Plan::Train | Plan::Study | Plan::Bathe)
        && life.last_whim.is_none_or(|l| l.1 + REST < w.tick)
        && w.state(c.keeper).magic.flag.is_none()
}
/// So long, or up to twice as long, nobody of this keeper has had this idea: nothing in a home comes by the clock.
fn rare(w: &World, k: Keeper, what: Whim, ticks: u32) -> bool {
    let long = |since: u32| since + ticks + ticks / 4 * (since / HZ % 5);
    !w.creatures.iter().any(|(_, c)| c.keeper == k && c.life.last_whim.is_some_and(|l| l.0 == what && long(l.1) > w.tick))
}
/// Nothing but floor between them.
pub fn open(map: &Map, from: Pos, to: Pos) -> bool {
    let steps = (from.dist(to) / (ONE / 2)).max(1);
    (1..steps).all(|n| {
        let at = Pos { x: from.x + (to.x - from.x) * n / steps, y: from.y + (to.y - from.y) * n / steps };
        let cell = &map[at.tile()];
        cell.ground.open() && cell.latch == Latch::None
    })
}

/// Once a second for each creature: whether something comes into its head.
pub fn tend(w: &mut World, rules: &Rules, book: &mut Book, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    if c.raid.gold > 0 && c.life.whim != Some(Whim::Pinch) && c.driver == Driver::Life {
        // Disturbed on the way: it lets go of it.
        let (gold, at) = (std::mem::take(&mut c.raid.gold), c.walk.at);
        w.add_thing(ThingKind::Gold(gold), at, NOBODY);
    }
    let Some(c) = w.creatures.get(id) else { return };
    let kind = rules.kind(c.kind);
    if kind.worker || c.keeper >= HEROES || !free(w, c) {
        return;
    }
    let (k, at, plan, there) = (c.keeper, c.walk.at, c.life.plan, c.life.there);
    let mut dice = w.dice(Stream::Life, id.0 ^ 0x2000_0000);
    let idle = matches!(plan, Plan::Idle | Plan::Wander);

    // Somebody near it can't stand; in a very bad mood that is anybody.
    if feels(kind, k) {
        let sour = c.life.mood < 320;
        let rival = w.crowd.near(at, 7 * ONE / 2).find(|(other, there)| {
            *other != id
                && w.creatures.get(*other).is_some_and(|o| {
                    let o_kind = rules.kind(o.kind);
                    o.keeper == k
                        && free(w, o)
                        && feels(o_kind, k)
                        && (kind.dislikes.contains(&o.kind) || sour && !kind.friends.contains(&o.kind))
                })
                && open(&w.map, at, *there)
        });
        if let Some((other, _)) = rival
            && dice.chance(300)
            && rare(w, k, Whim::Quarrel, secs(75))
        {
            set(w, other, Whim::Quarrel, Some(id), None, secs(9));
            start(w, id, Whim::Quarrel, Some(other), None, secs(9), out);
            if let Some(o) = w.creatures.get_mut(other) {
                o.life.last_whim = Some((Whim::Quarrel, tick));
            }
            return;
        }
    }

    if plan == Plan::Train && there && c.life.mood >= 500 && dice.chance(60) && rare(w, k, Whim::ShowOff, secs(60)) {
        show_off(w, rules, id, out);
        return;
    }
    if !idle {
        return;
    }
    book.open(w);

    if kind.has(Trick::Steals)
        && w.state(k).stock.gold > 200
        && c.raid.gold == 0
        && dice.chance(80)
        && rare(w, k, Whim::Pinch, secs(120))
        && let Some(vault) = places::in_room(w, rules, book, c, RoomKind::Vault, None, &mut dice)
    {
        book.take(vault);
        start(w, id, Whim::Pinch, None, Some(vault), secs(80), out);
        return;
    }

    // Every hound has a favourite, others only friends.
    let hound = kind.id == "cinderhound";
    if (hound && dice.chance(250) || dice.chance(8)) && rare(w, k, Whim::Follow, secs(45)) {
        let pal = w
            .creatures
            .iter()
            .filter(|(other, o)| {
                *other != id
                    && o.keeper == k
                    && matches!(o.driver, Driver::Life | Driver::Work)
                    && !matches!(o.life.plan, Plan::Sleep | Plan::Leave)
                    && (kind.friends.contains(&o.kind) || hound && rules.kind(o.kind).worker)
                    && at.dist(o.walk.at) < 16 * ONE
                    && w.links.joined(&w.map, c.traveller(rules), at.tile(), o.tile())
            })
            .min_by_key(|(other, o)| (rules.kind(o.kind).worker, o.seed, *other))
            .map(|(other, _)| other);
        if let Some(pal) = pal {
            start(w, id, Whim::Follow, Some(pal), None, secs(28), out);
            return;
        }
    }

    if feels(kind, k) && dice.chance(60) && rare(w, k, Whim::Tale, secs(150)) {
        tale(w, rules, book, id, out);
    }
}

fn show_off(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    let (at, k, place) = (c.walk.at, c.keeper, c.tile());
    let row = rules.kind(c.kind).attack(best_blow(rules, c));
    let long = u32::from(row.length).max(HZ) + 2 * HZ;
    let sees = |o: &Creature| {
        o.driver == Driver::Life
            && o.keeper == k
            && o.life.there
            && !o.life.dropped
            && o.act != Act::Rise
            && matches!(o.life.plan, Plan::Train | Plan::Wander | Plan::Guard | Plan::Idle)
    };
    let looks = |(other, there): &(CreatureId, Pos)| {
        *other != id && w.creatures.get(*other).is_some_and(sees) && open(&w.map, at, *there)
    };
    let crowd: Vec<(CreatureId, Pos)> = w.crowd.near(at, 5 * ONE).filter(looks).take(5).collect();
    if crowd.is_empty() {
        return;
    }
    for (other, there) in crowd {
        set(w, other, Whim::Applaud, Some(id), Some(there.tile()), long + HZ);
    }
    start(w, id, Whim::ShowOff, None, Some(place), long, out);
}
fn best_blow(rules: &Rules, c: &Creature) -> Slot {
    let kind = rules.kind(c.kind);
    [Slot::Special, Slot::B].into_iter().find(|s| c.level >= kind.attack(*s).level).unwrap_or(Slot::A)
}

/// One tells, up to four listen, all round the Ember.
fn tale(w: &mut World, rules: &Rules, book: &mut Book, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    let (k, from) = (c.keeper, c.tile());
    let Some(core) = w.core(k) else { return };
    book.open(w);
    let place = |book: &Book, c: &Creature| {
        let seats = w.map.around(core).filter(|t| !book.is_taken(*t) && w.links.joined(&w.map, c.traveller(rules), c.tile(), *t));
        seats.min_by_key(|t| (c.tile().far(*t), *t))
    };
    let bored = |o: &Creature| o.keeper == k && free(w, o) && matches!(o.life.plan, Plan::Idle | Plan::Wander | Plan::Pray | Plan::Guard);
    let mut near: Vec<(u32, CreatureId)> = w
        .creatures
        .iter()
        .filter(|(other, o)| *other != id && !rules.kind(o.kind).worker && !rules.kind(c.kind).dislikes.contains(&o.kind) && bored(o))
        .map(|(other, o)| (o.tile().far(core), other))
        .filter(|n| n.0 < 260)
        .collect();
    near.sort_unstable();
    if near.is_empty() || from.far(core) > 260 {
        return;
    }
    let mut seats = Vec::new();
    for other in std::iter::once(id).chain(near.into_iter().take(4).map(|n| n.1)) {
        let Some(t) = w.creatures.get(other).and_then(|o| place(book, o)) else { continue };
        book.take(t);
        seats.push((other, t));
    }
    if seats.len() < 2 || seats[0].0 != id {
        return;
    }
    for (other, t) in seats {
        if other == id {
            start(w, id, Whim::Tale, None, Some(t), secs(38), out);
        } else {
            let tick = w.tick;
            set(w, other, Whim::Listen, Some(id), Some(t), secs(38));
            if let Some(o) = w.creatures.get_mut(other) {
                o.life.last_whim = Some((Whim::Listen, tick));
            }
        }
    }
}

/// Workers near a grave are proud of what comes out of it.
pub fn risen(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let Some(c) = w.creatures.get(id) else { return };
    if !rules.kind(c.kind).has(Trick::OnlyRises) || c.keeper >= HEROES {
        return;
    }
    let (k, at, tick) = (c.keeper, c.walk.at, w.tick);
    let near = |c: &Creature| c.keeper == k && matches!(c.driver, Driver::Work | Driver::Life) && c.about() && c.walk.at.dist(at) < 9 * ONE;
    let ids: Vec<CreatureId> = w.creatures.iter().filter(|(other, c)| *other != id && near(c)).map(|(other, _)| other).take(6).collect();
    for (n, other) in ids.iter().enumerate() {
        let Some(c) = w.creatures.get_mut(*other) else { continue };
        c.life.joy = tick + secs(2) + n as u32 * 3;
        if rules.kind(c.kind).worker {
            look(c, at);
        }
    }
    if let Some(first) = ids.first() {
        w.whim(*first, Whim::CheerBones, Some(id), out);
    }
}

/// It has had enough. It goes before the Ember and says so.
pub fn warn(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let mut dice = w.dice(Stream::Life, id.0);
    let Some(c) = w.creatures.get(id) else { return };
    let place = places::till(w, rules, c, &mut dice).unwrap_or(c.tile());
    start(w, id, Whim::Warn, None, Some(place), secs(50), out);
    let tick = w.tick;
    if let Some(c) = w.creatures.get_mut(id) {
        c.life.warned_at = tick;
        c.walk.hurry = 1200;
    }
}

// ---- what comes of them ---------------------------------------------------------------------------------------------------------

/// One tick of somebody with an idea.
pub fn drive(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let life = &c.life;
    // Whoever is about to leave says so even under the flag, or its keeper would never hear of it.
    let called = w.state(c.keeper).magic.flag.is_some() && !matches!(life.whim, Some(Whim::Answer | Whim::Warn));
    let Some(what) = life.whim.filter(|_| !life.dropped && !called) else { return finish(w, id, Act::Stand) };
    let over = life.until <= tick;
    match what {
        Whim::Quarrel => quarrel(w, rules, id, over),
        Whim::Follow => follow(w, id, over),
        Whim::Answer => {
            let Some(place) = life.place.filter(|_| !over && c.walk.state != Going::NoWay) else { return finish(w, id, Act::Guard) };
            if let Some(c) = w.creatures.get_mut(id) {
                c.walk.hurry = RUNS;
                c.go(Goal::To(place));
                c.does(if c.walk.state == Going::There { Act::Guard } else { Act::Go }, tick);
            }
        }
        _ => {
            if over || !life.there && matches!(c.walk.state, Going::NoWay | Going::Door(_)) {
                return end(w, rules, id, what, life.there);
            }
            if life.there { play(w, rules, id, what, out) } else { arrive(w, id, what) }
        }
    }
}

/// On the way to the place.
fn arrive(w: &mut World, id: CreatureId, what: Whim) {
    let tick = w.tick;
    let Some(c) = w.creatures.get_mut(id) else { return };
    let Some(place) = c.life.place else {
        c.life.until = tick;
        return;
    };
    if c.tile() == place && (c.walk.state == Going::There || c.walk.at.dist(place.middle()) < ONE / 4) || place.touches(c.tile()) && c.walk.stuck > 0
    {
        c.halt();
        c.life.there = true;
        // From here on it counts anew.
        c.life.plan_since = tick;
        match what {
            Whim::Warn => c.life.until = tick + secs(6),
            Whim::Pinch => c.life.until = c.life.until.min(tick + secs(if c.raid.gold > 0 { 2 } else { 3 })),
            _ => {}
        }
        return;
    }
    if what == Whim::Pinch {
        c.walk.hurry = CREEPS;
    }
    c.go(Goal::To(place));
    c.does(Act::Go, tick);
}

/// At the place.
fn play(w: &mut World, rules: &Rules, id: CreatureId, what: Whim, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let (since, left, k) = (tick - c.life.plan_since, c.life.until - tick, c.keeper);
    let other = c.life.whom.and_then(|o| w.creatures.get(o)).map(|o| (o.walk.at, o.life.whim, o.life.there));
    let core = w.core(k).map(Tile::middle);
    let blow = best_blow(rules, c);
    let long = u32::from(rules.kind(c.kind).attack(blow).length).max(HZ);
    let act = match what {
        Whim::ShowOff if since < long => Act::Attack(blow),
        Whim::ShowOff => Act::Cheer,
        Whim::Applaud if left > 3 * HZ => Act::Guard,
        Whim::Applaud => Act::Cheer,
        // It waves its arms; now and then they laugh.
        Whim::Tale if since / (2 * HZ) % 3 == 1 => Act::Cheer,
        Whim::Listen if since > 6 * HZ && (since + id.0 * 7) / (3 * HZ) % 4 == 3 => Act::Cheer,
        Whim::Warn if since / (HZ * 3 / 2) % 2 == 0 => Act::Train,
        Whim::Warn => Act::Cheer,
        Whim::Pinch => return pinch(w, rules, id, out),
        _ => Act::Stand,
    };
    if what == Whim::Listen && other.is_none_or(|o| o.1 != Some(Whim::Tale)) {
        return end(w, rules, id, what, true);
    }
    let Some(c) = w.creatures.get_mut(id) else { return };
    let to = match what {
        Whim::Applaud | Whim::Listen => other.map(|o| o.0),
        Whim::Tale | Whim::Warn => core,
        _ => None,
    };
    if let Some(to) = to {
        look(c, to);
    }
    c.does(act, tick);
}

fn end(w: &mut World, rules: &Rules, id: CreatureId, what: Whim, there: bool) {
    if there && matches!(what, Whim::Tale | Whim::Listen) {
        feel(w, rules, id, Reason::Company, 80, secs(120));
        if let Some(c) = w.creatures.get_mut(id) {
            c.life.bored = c.life.bored.saturating_sub(400);
        }
    }
    finish(w, id, if there && what != Whim::Pinch { Act::Cheer } else { Act::Stand });
}

/// Nose to nose; they take turns until one has had enough.
fn quarrel(w: &mut World, rules: &Rules, id: CreatureId, over: bool) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let whom = c.life.whom;
    let Some((other, o)) = whom.and_then(|o| Some((o, w.creatures.get(o)?))) else { return finish(w, id, Act::Stand) };
    let still = o.life.whim == Some(Whim::Quarrel) && o.life.whom == Some(id) && o.driver == Driver::Life;
    // The stronger one wins, mostly.
    let rank = |id: CreatureId, c: &Creature| (u32::from(c.level) * 3 + (c.seed ^ tick / secs(20)) % 5, id);
    let wins = rank(id, c) > rank(other, o);
    if over && c.life.there || !still {
        let fought = c.life.there;
        if fought {
            feel(w, rules, id, Reason::Quarrelled, if wins { 40 } else { -90 }, secs(90));
        }
        // The other one ends in the same way: it no longer finds this one quarrelling.
        return finish(w, id, if fought && wins { Act::Cheer } else { Act::Stand });
    }
    if over {
        return finish(w, id, Act::Stand);
    }
    let (at, to) = (c.walk.at, o.walk.at);
    let reach = rules.kind(c.kind).radius + rules.kind(o.kind).radius + ONE * 3 / 4;
    let (close, first, there) = (at.dist(to) < reach, id < other, c.life.there);
    let Some(c) = w.creatures.get_mut(id) else { return };
    if !there {
        if close {
            c.halt();
            (c.life.there, c.life.plan_since, c.life.until) = (true, tick, tick + secs(6));
        } else {
            c.walk.hurry = 1200;
            c.go(Goal::Near(other, reach - ONE / 8));
            c.does(Act::Go, tick);
        }
        return;
    }
    look(c, to);
    let mine = ((tick - c.life.plan_since) / (HZ * 6 / 5) % 2 == 0) == first;
    c.does(if mine { Act::Train } else { Act::Guard }, tick);
}

fn follow(w: &mut World, id: CreatureId, over: bool) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let pal = c.life.whom.and_then(|o| Some((o, w.creatures.get(o)?))).filter(|(_, o)| o.about());
    let Some((pal, o)) = pal.filter(|_| !over && !matches!(c.walk.state, Going::NoWay | Going::Door(_))) else {
        return finish(w, id, Act::Stand);
    };
    let (to, stands) = (o.walk.at, o.act != Act::Go);
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.walk.hurry = 1200;
    c.go(Goal::Near(pal, 3 * ONE / 2));
    if c.walk.state != Going::There {
        c.does(Act::Go, tick);
        return;
    }
    look(c, to);
    // It jumps for joy when the other one stands still.
    let jumps = stands && (tick / (2 * HZ) + id.0).is_multiple_of(3);
    c.does(if jumps { Act::Cheer } else { Act::Stand }, tick);
}

/// First at the vault, then where it hides it.
fn pinch(w: &mut World, rules: &Rules, id: CreatureId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(c) = w.creatures.get(id) else { return };
    let (k, at, level) = (c.keeper, c.walk.at, c.level);
    if c.raid.gold > 0 {
        let gold = c.raid.gold;
        w.add_thing(ThingKind::Gold(gold), at, NOBODY);
        if let Some(c) = w.creatures.get_mut(id) {
            c.raid.gold = 0;
        }
        return finish(w, id, Act::Cheer);
    }
    if tick < c.life.plan_since + HZ * 3 / 2 {
        if let Some(c) = w.creatures.get_mut(id) {
            c.does(Act::Mine, tick);
        }
        return;
    }
    let guard = w.crowd.near(at, 4 * ONE).find(|(other, _)| {
        *other != id
            && w.creatures.get(*other).is_some_and(|o| {
                o.keeper == k && o.driver == Driver::Life && o.life.plan != Plan::Sleep && rules.kind(o.kind).has(Trick::GuardsVault)
            })
    });
    if let Some((guard, _)) = guard {
        w.whim(guard, Whim::Catch, Some(id), out);
        feel(w, rules, id, Reason::Scolded, -60, secs(60));
        if let Some(g) = w.creatures.get_mut(guard) {
            look(g, at);
            g.life.joy = tick + secs(2);
        }
        return finish(w, id, Act::Stand);
    }
    let in_vault = w.room_at(at.tile()).is_some_and(|(_, r)| r.owner == k && r.kind == RoomKind::Vault);
    let gold = w.state(k).stock.gold.min(PINCH + PINCH_MORE * u32::from(level)) as u16;
    if !in_vault || gold == 0 {
        return finish(w, id, Act::Stand);
    }
    // Under its pillow, or some corner of the dungeon.
    let mut dice = w.dice(Stream::Life, id.0);
    let Some(c) = w.creatures.get(id) else { return };
    let bed = c.life.bed.filter(|b| is_bed(w, k, *b) && w.links.joined(&w.map, c.traveller(rules), at.tile(), *b));
    let place = bed.or_else(|| {
        let mut near = |_| w.map.at(i32::from(at.tile().x) + dice.between(-6, 6), i32::from(at.tile().y) + dice.between(-6, 6));
        (0..8).find_map(|n| near(n).filter(|t| w.map[*t].owner == k && w.links.joined(&w.map, c.traveller(rules), at.tile(), *t)))
    });
    w.keeper(k).stock.gold -= u32::from(gold);
    let Some(c) = w.creatures.get_mut(id) else { return };
    c.raid.gold = gold;
    (c.life.place, c.life.there, c.life.until) = (place.or(Some(at.tile())), false, tick + secs(60));
}

// ---- the alarm ------------------------------------------------------------------------------------------------------------------

/// What somebody is worth in a fight, roughly.
fn strength(rules: &Rules, c: &Creature) -> i64 {
    let kind = rules.kind(c.kind);
    let full = rules.grown(c.kind, kind.health, c.level) + 8 * rules.grown(c.kind, kind.harm, c.level);
    i64::from(full) * i64::from(c.body.share().max(0)) / 100
}

/// Once a second for each keeper: enemies on its ground bring the nearest friends running, as many as it takes.
pub fn alarm(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let tick = w.tick;
    for k in (0..HEROES.0).map(Keeper) {
        if !w.turn_of(u32::from(k.0) * 5, HZ) || !w.state(k).plays {
            continue;
        }
        let bad = |c: &Creature| {
            c.about() && w.foes(k, c.keeper) && !rules.kind(c.kind).worker && !c.body.has(Status::Unseen) && w.map[c.tile()].owner == k
        };
        let foes: Vec<(Tile, i64)> = w.creatures.iter().filter(|(_, c)| bad(c)).map(|(_, c)| (c.tile(), strength(rules, c))).collect();
        let Some(first) = foes.first().map(|f| f.0) else { continue };
        let core = w.core(k);
        // The one nearest to the Ember is the worst.
        let at = foes.iter().map(|f| f.0).min_by_key(|t| (core.map_or(0, |c| c.far(*t)), *t)).unwrap_or(first);
        let foes: i64 = foes.iter().filter(|f| f.0.far(at) < 90).map(|f| f.1).sum();
        let (mut ours, mut come) = (0, Vec::new());
        for (id, c) in w.creatures.iter().filter(|(_, c)| c.keeper == k && !c.gone && !rules.kind(c.kind).worker) {
            let far = c.tile().far(at);
            let answers = c.life.whim == Some(Whim::Answer);
            if c.driver == Driver::Fight && far < 100 || answers {
                ours += strength(rules, c);
            }
            let sleeps = c.life.plan == Plan::Sleep && c.life.there;
            let hears = if sleeps || c.body.share() < 45 { WAKES } else { HEARS };
            let barred = c.life.barred.iter().any(|b| b.0 == Plan::Whim && b.1 > tick);
            let can = c.driver == Driver::Life
                && !barred
                && far < hears
                && c.life.hunger < 980
                && c.life.asked.is_none()
                && !matches!(c.life.plan, Plan::Leave | Plan::Rally)
                && w.links.joined(&w.map, c.traveller(rules), c.tile(), at);
            if answers || can {
                come.push((!answers, far, id, strength(rules, c)));
            }
        }
        come.sort_unstable();
        for (new, _, id, worth) in come {
            if new && ours * 10 >= foes * 26 {
                break;
            }
            if new {
                ours += worth;
                start(w, id, Whim::Answer, None, Some(at), secs(5), out);
            } else if let Some(c) = w.creatures.get_mut(id) {
                (c.life.place, c.life.until) = (Some(at), tick + secs(3));
                // Not for ever: the way may be shut in the meantime.
                if tick > c.life.plan_since + secs(40) {
                    c.life.barred.push((Plan::Whim, tick + secs(20)));
                    c.life.until = tick;
                }
            }
        }
    }
}
