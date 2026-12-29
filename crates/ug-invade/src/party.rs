//! What a party as a whole wants: gather, march, regroup, go home.

use crate::{dig, eyes, hero, hero::near};
use ug_contract::*;

/// Hundredths of the strength they set out with, below which they turn back.
const ENOUGH: u32 = 50;
/// So long a scout looks round before he goes to tell.
const CURIOUS: u32 = secs(90);
/// Tiles a scout has seen when a fight is a good reason to go and tell.
const SEEN_ENOUGH: usize = 90;
/// After so long everybody has had enough.
const TOO_LONG: u32 = secs(420);
/// After so long without a blow it is no fight any more.
const STARES: u32 = secs(15);
/// Plans in a row that came to nothing.
const HOPELESS: u8 = 12;

fn turn(p: &mut Party, mood: PartyMood, tick: u32) {
    if p.mood != mood {
        (p.mood, p.since, p.think_at, p.waits) = (mood, tick, tick, 0);
    }
}

pub fn step(w: &mut World, rules: &Rules, p: &mut Party, out: &mut Vec<Event>) {
    let mut slain = 0;
    p.members.retain(|id| match w.creatures.get(*id) {
        Some(c) => !c.gone && c.keeper == HEROES && c.captive.is_none(),
        None => {
            slain += 1;
            false
        }
    });
    w.town.slain = w.town.slain.saturating_add(slain);
    choose_leader(w, rules, p);
    if (w.tick + u32::from(p.wave)).is_multiple_of(crate::THINK) {
        mood(w, rules, p, out);
        if p.mood == PartyMood::March && w.tick >= p.think_at {
            plan(w, rules, p, out);
        }
    }
    for nr in 0..p.members.len() {
        let id = p.members[nr];
        if w.turn_of(id.0, crate::THINK) {
            hero::member(w, rules, p, nr, out);
        }
    }
    let out_now = |id: &CreatureId| w.creatures.get(*id).is_some_and(|c| c.gone);
    let before = p.members.len();
    p.members.retain(|id| !out_now(id));
    p.got_out += (before - p.members.len()) as u16;
}

/// Nobody is left. A party that vanished whole makes the town angry, but tells it nothing.
pub fn over(w: &mut World, p: &Party) -> bool {
    let coming = p.mood == PartyMood::Gather && (!w.town.waiting.is_empty() || w.tick <= p.since + 40);
    if !p.members.is_empty() || coming {
        return false;
    }
    if p.wave > 0 && p.came > 0 {
        let bounty = w.town.bounty;
        w.town.bounty = if p.got_out == 0 { (bounty + 100 + 15 * p.came).min(1000) } else { bounty.saturating_sub(30) };
    }
    true
}

/// On his feet and not on his way home.
pub fn able(w: &World, id: CreatureId) -> Option<&Creature> {
    w.creatures.get(id).filter(|c| c.about() && !c.raid.going_home)
}

fn choose_leader(w: &World, rules: &Rules, p: &mut Party) {
    if p.leader.is_some_and(|id| p.members.contains(&id) && able(w, id).is_some()) && p.mood != PartyMood::Gather {
        return;
    }
    let worth = |id: &CreatureId| {
        let c = able(w, *id)?;
        let kind = rules.kind(c.kind);
        // Whoever strikes from near goes first; the others would come to the front without wanting to.
        Some((kind.has(Trick::Leads), !kind.has(Trick::Steals), rank(kind) == 0, rules.strength(c.kind, c.level)))
    };
    p.leader = p.members.iter().copied().filter(|id| worth(id).is_some()).max_by_key(|id| (worth(id), std::cmp::Reverse(*id)));
}

/// The order in which they march: 0 in front, 1 in the middle, 2 behind.
pub fn rank(kind: &KindRow) -> i32 {
    match () {
        _ if kind.has(Trick::Heals) => 2,
        _ if kind.has(Trick::Steals) || matches!(kind.attack(Slot::A).kind, AttackKind::Projectile | AttackKind::Beam) => 1,
        _ => 0,
    }
}

fn strength(w: &World, rules: &Rules, p: &Party) -> u32 {
    let one = |c: &Creature| rules.strength(c.kind, c.level) * c.body.share() as u32 / 100;
    p.members.iter().filter_map(|id| able(w, *id)).map(one).sum()
}

fn mood(w: &mut World, rules: &Rules, p: &mut Party, out: &mut Vec<Event>) {
    let tick = w.tick;
    if p.mood == PartyMood::Retreat {
        return;
    }
    if p.mood == PartyMood::Gather {
        let all_here = p.wave == 0 || w.town.waiting.is_empty() || p.wave + 1 != w.town.wave;
        let wait = if p.wave == 0 { secs(1) } else { secs(5) };
        if all_here && tick > p.since + wait && !p.members.is_empty() {
            p.strength = strength(w, rules, p);
            p.set_out = tick;
            p.scout = scout(w, rules, p);
            turn(p, PartyMood::March, tick);
        }
        return;
    }
    let turns_back = p.wave > 0 && w.town.entrance.is_some();
    let now = strength(w, rules, p);
    if turns_back && (now * 100 < p.strength * ENOUGH || tick > p.set_out + TOO_LONG || p.failed >= HOPELESS) {
        turn(p, PartyMood::Retreat, tick);
        if let Some(first) = p.leader.filter(|id| able(w, *id).is_some()) {
            w.whim(first, Whim::Retreat, None, out);
        }
        return;
    }
    let mut fights = p.members.iter().filter_map(|id| able(w, *id)).any(|c| c.driver == Driver::Fight);
    if fights && (tick < p.bored_until || p.mood == PartyMood::Fight && tick > p.since + STARES) {
        let blows = |c: &Creature| c.fight.blow.is_some() || c.fight.ready[..2].iter().any(|at| *at > tick) || c.body.hurt_at + STARES > tick;
        if !p.members.iter().filter_map(|id| able(w, *id)).any(blows) {
            fights = false;
            if p.mood == PartyMood::Fight {
                p.bored_until = tick + 2 * STARES;
            }
        }
    }
    let seen = p.scout.and_then(|id| able(w, id)).map_or(0, |c| c.raid.seen.len());
    if turns_back
        && (tick > p.set_out + CURIOUS || fights && seen >= SEEN_ENOUGH)
        && let Some(scout) = p.scout.take()
        && let Some(c) = w.creatures.get_mut(scout)
    {
        c.raid.going_home = true;
        if c.about() {
            w.whim(scout, Whim::Scout, None, out);
        }
    }
    if fights {
        turn(p, PartyMood::Fight, tick);
        return;
    }
    let (count, health) = p.members.iter().filter_map(|id| able(w, *id)).fold((0, 0), |(n, sum), c| (n + 1, sum + c.body.share()));
    let share = health / count.max(1);
    let since = tick - p.since;
    match p.mood {
        PartyMood::Fight if since > secs(1) => {
            let tired = share < 70 || scattered(w, rules, p);
            turn(p, if tired { PartyMood::Regroup } else { PartyMood::March }, tick);
        }
        PartyMood::Regroup if since > secs(12) || (since > secs(2) && share >= 90 && !scattered(w, rules, p)) => {
            turn(p, PartyMood::March, tick);
        }
        _ => {}
    }
}

/// Early raids always send somebody back who has seen enough, later ones mostly.
fn scout(w: &World, rules: &Rules, p: &Party) -> Option<CreatureId> {
    let sends = p.members.len() > 1 && (p.wave <= 2 || w.dice(Stream::Invade, u32::from(p.wave)).chance(600));
    let light = |id: &CreatureId| w.creatures.get(*id).map(|c| rules.strength(c.kind, c.level));
    p.members.iter().copied().filter(|id| sends && Some(*id) != p.leader).min_by_key(light)
}

/// Somebody who could come is far from the leader.
pub fn scattered(w: &World, rules: &Rules, p: &Party) -> bool {
    let Some(lead) = p.leader.and_then(|id| w.creatures.get(id)) else { return false };
    let at = lead.tile();
    let astray = |c: &Creature| {
        c.driver == Driver::Raid
            && !rules.kind(c.kind).has(Trick::Steals)
            && !near(c.tile(), at, 7)
            && w.links.joined(&w.map, c.traveller(rules), c.tile(), at)
    };
    p.members.iter().filter_map(|id| able(w, *id)).any(astray)
}

/// The middle of a keeper's core while it stands: a fallen one's core is gone, though [`World::core`] still names it.
pub fn core_of(w: &World, k: Keeper) -> Option<Tile> {
    let thing = w.things.get(w.state(k).core?)?;
    (!thing.gone).then(|| thing.at.tile())
}

/// Whom they go for when the one they came for has fallen, or nobody sent them. Alone it is the first that stands; where several
/// play it is the one whose core is nearest to the leader, and of two as near the next one round: no chair is worse than another.
fn another(w: &World, p: &Party) -> Option<Keeper> {
    let mut stand = (0..4).map(Keeper).filter(|k| w.state(*k).plays).filter_map(|k| Some((k, core_of(w, k)?)));
    let lead = p.leader.and_then(|id| w.creatures.get(id)).map(Creature::tile).filter(|_| !w.company.alone());
    let Some(at) = lead else { return stand.next().map(|(k, _)| k) };
    stand.min_by_key(|(k, core)| (at.far(*core), (k.0 + 8 - p.against.0) % 4)).map(|(k, _)| k)
}

/// Where to now: to the core on the way they believe in, else to what they have not seen and what lies towards it, else they dig.
fn plan(w: &mut World, rules: &Rules, p: &mut Party, out: &mut Vec<Event>) {
    p.think_at = w.tick + secs(2);
    if p.wave == 0 && p.against == NOBODY && p.aim.is_some() {
        // A level has told them where to go.
        return;
    }
    if core_of(w, p.against).is_none() {
        p.against = another(w, p).unwrap_or(NOBODY);
    }
    let target = core_of(w, p.against);
    let (Some(core), Some(lead)) = (target, p.leader.and_then(|id| w.creatures.get(id))) else {
        p.failed = p.failed.saturating_add(1);
        p.aim = None;
        return;
    };
    let (from, who) = (lead.tile(), Traveller { breaks: true, ..lead.traveller(rules) });
    if p.aim == Some(core) && p.dig.is_none() && !p.way.is_empty() && p.route.last().is_some() {
        // On their way, and nothing has shown yet that it is wrong.
        return;
    }
    let known = eyes::shared(w, &p.members);
    let edge = |t: Tile| known[w.map.nr(t)] != Rumour::Unknown && w.map.sides(t).any(|s| known[w.map.nr(s)] == Rumour::Unknown);
    if p.dig.is_none() && !p.way.is_empty() && p.aim.is_some_and(|t| t != core && edge(t)) {
        // The map ends there, and they still want to know what comes after.
        return;
    }
    p.route.clear();
    p.way.clear();
    let new = |t: Tile| known.get(w.map.nr(t)) == Some(&Rumour::Unknown);
    let reach = |t: Tile| w.links.joined(&w.map, who, from, t);
    let traps: Vec<Tile> = known.iter().enumerate().filter(|(_, r)| matches!(r, Rumour::Trap(_))).map(|(nr, _)| w.map.tile(nr)).collect();
    let knows_core = known[w.map.nr(core)] == Rumour::Room(RoomKind::Core);
    let (mut wary, mut believed) = (false, None);
    if p.wave > 0 {
        let dream = dig::dream(&w.map, &known);
        // They follow the map to the core, or to where it ends, also when it is not true any more.
        let follow = |map: &Map| match knows_core {
            true => search(map, who, from, 100_000, |t| t.far(core), |t, _| t == core).map(|way| way.tiles),
            false => search(map, who, from, 100_000, |_| 0, |t, _| edge(t)).map(|way| way.tiles),
        };
        believed = follow(&dream);
        if !p.wary && !traps.is_empty() && believed.is_some() {
            // Where they would go if they had not heard of the traps.
            let mut bold = dream;
            traps.iter().for_each(|t| bold[*t].latch = Latch::None);
            let on_trap = |way: &Vec<Tile>| way.iter().any(|t| traps.contains(t));
            wary = follow(&bold).is_some_and(|way| on_trap(&way)) && believed.as_ref().is_some_and(|way| !on_trap(way));
        }
    }
    if let Some(way) = believed {
        (p.aim, p.dig) = (way.last().copied(), None);
        p.doors = way.iter().filter(|t| known[w.map.nr(**t)] == Rumour::Door).count().min(255) as u8;
        p.route = way.iter().skip(3).step_by(3).copied().collect();
        p.route.reverse();
        p.way = way;
    } else if p.wave == 0 && reach(core) {
        (p.aim, p.dig) = (Some(core), None);
    } else if p.aim.is_some_and(|t| t != core && new(t) && reach(t)) {
        p.dig = None;
    } else if let Some(t) = unseen(w, who, from, knows_core.then_some(core), new) {
        (p.aim, p.dig) = (Some(t), None);
    } else if knows_core && reach(core) {
        (p.aim, p.dig) = (Some(core), None);
    } else {
        plan_dig(w, rules, p, core);
        return;
    }
    let Some(aim) = p.aim else { return };
    if p.way.is_empty() && !traps.is_empty() {
        p.route = dig::round_traps(&w.map, who, from, aim, &traps);
    }
    if wary && let Some(lead) = p.leader {
        p.wary = true;
        w.whim(lead, Whim::AvoidTrap, None, out);
    }
    past_doors(w, rules, p, who, from, aim, out);
}

/// The nearest thing they have not seen; when they know where the core is, rather what lies towards it.
fn unseen(w: &World, who: Traveller, from: Tile, core: Option<Tile>, new: impl Fn(Tile) -> bool) -> Option<Tile> {
    let Some(core) = core else {
        return search(&w.map, who, from, 100_000, |_| 0, |t, _| new(t)).and_then(|way| way.tiles.last().copied());
    };
    let mut best: Option<(u32, Tile)> = None;
    search(
        &w.map,
        who,
        from,
        100_000,
        |_| 0,
        |t, cost| {
            if new(t) && best.is_none_or(|b| cost + 2 * t.far(core) < b.0) {
                best = Some((cost + 2 * t.far(core), t));
            }
            false
        },
    );
    best.map(|b| b.1)
}

/// A powderbeard would rather go through the wall than through a door.
fn past_doors(w: &mut World, rules: &Rules, p: &mut Party, who: Traveller, from: Tile, aim: Tile, out: &mut Vec<Event>) {
    let tunnels = |id: &CreatureId| able(w, *id).is_some_and(|c| rules.kind(c.kind).has(Trick::Tunnels));
    let Some(digger) = p.members.iter().copied().find(tunnels) else { return };
    let Some(way) = search(&w.map, who, from, 100_000, |t| t.far(aim), |t, _| t == aim) else { return };
    // Only one they stand before, more or less.
    if !way.tiles.iter().take(9).any(|t| w.map[*t].latch != Latch::None && w.map[*t].owner != HEROES) {
        return;
    }
    let Some(at) = dig::past_doors(&w.map, who, from, aim) else { return };
    let new = p.digger != Some(digger);
    (p.dig, p.digger) = (Some(at), Some(digger));
    if new {
        w.whim(digger, Whim::DigPast, None, out);
    }
}

/// Whether what the leader sees now shows that the way is not as they believed.
pub fn wrong(w: &World, p: &Party) -> bool {
    let Some(lead) = p.leader.and_then(|id| w.creatures.get(id)) else { return false };
    let sees = |t: &Tile, what: Rumour| lead.raid.seen.binary_search_by_key(t, |s| s.0).is_ok_and(|i| lead.raid.seen[i].1 == what);
    let solid = p.way.iter().any(|t| !w.map[*t].ground.open() && sees(t, Rumour::Solid));
    solid || p.way.iter().filter(|t| w.map[**t].latch != Latch::None && sees(t, Rumour::Door)).count() > usize::from(p.doors)
}

fn plan_dig(w: &mut World, rules: &Rules, p: &mut Party, core: Tile) {
    p.aim = Some(core);
    if let Some(t) = p.dig
        && w.map[t].ground.diggable()
        && p.digger.is_some_and(|id| able(w, id).is_some())
    {
        return;
    }
    let tunnels = |id: &CreatureId| able(w, *id).is_some_and(|c| rules.kind(c.kind).has(Trick::Tunnels));
    p.digger = p.members.iter().copied().find(tunnels).or(p.leader);
    p.dig = p
        .digger
        .and_then(|id| w.creatures.get(id))
        .and_then(|c| dig::tunnel(&w.map, c.traveller(rules), c.tile(), core, rules.kind(c.kind).has(Trick::Tunnels)));
    if p.dig.is_none() {
        // Walls all round: next time they bring powder.
        w.town.needs_digger = true;
        p.aim = None;
        p.failed = p.failed.saturating_add(3);
    }
}
