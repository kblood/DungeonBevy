//! What a party as a whole wants: gather, march, regroup, go home.

use crate::{dig, eyes, hero, hero::near};
use ug_contract::*;

/// Hundredths of the strength they set out with, below which they turn back.
const ENOUGH: u32 = 40;
/// So long a scout looks round before he goes to tell.
const CURIOUS: u32 = secs(90);
/// After so long everybody has had enough.
const TOO_LONG: u32 = secs(420);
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
        mood(w, rules, p);
        if p.mood == PartyMood::March && w.tick >= p.think_at {
            plan(w, rules, p);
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
        Some((rules.kind(c.kind).has(Trick::Leads), !rules.kind(c.kind).has(Trick::Steals), rules.strength(c.kind, c.level)))
    };
    p.leader = p.members.iter().copied().filter(|id| worth(id).is_some()).max_by_key(|id| (worth(id), std::cmp::Reverse(*id)));
}

fn strength(w: &World, rules: &Rules, p: &Party) -> u32 {
    let one = |c: &Creature| rules.strength(c.kind, c.level) * c.body.share() as u32 / 100;
    p.members.iter().filter_map(|id| able(w, *id)).map(one).sum()
}

fn mood(w: &mut World, rules: &Rules, p: &mut Party) {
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
        return;
    }
    if turns_back
        && tick > p.set_out + CURIOUS
        && let Some(c) = p.scout.take().and_then(|id| w.creatures.get_mut(id))
    {
        c.raid.going_home = true;
    }
    if p.members.iter().filter_map(|id| able(w, *id)).any(|c| c.driver == Driver::Fight) {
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

/// Where to now: to the core if they know it, else to the nearest thing they have not seen, else they dig.
fn plan(w: &mut World, rules: &Rules, p: &mut Party) {
    p.think_at = w.tick + secs(2);
    p.route.clear();
    if p.wave == 0 && p.against == NOBODY && p.aim.is_some() {
        // A level has told them where to go.
        return;
    }
    if w.core(p.against).is_none() {
        let other = (0..4).map(Keeper).find(|k| w.state(*k).plays && w.core(*k).is_some());
        p.against = other.unwrap_or_default();
    }
    let target = if p.against == NOBODY { None } else { w.core(p.against) };
    let (Some(core), Some(lead)) = (target, p.leader.and_then(|id| w.creatures.get(id))) else {
        p.failed = p.failed.saturating_add(1);
        p.aim = None;
        return;
    };
    let (from, who) = (lead.tile(), Traveller { breaks: true, ..lead.traveller(rules) });
    let known = eyes::shared(w, &p.members);
    let new = |t: Tile| known.get(w.map.nr(t)) == Some(&Rumour::Unknown);
    let reach = |t: Tile| w.links.joined(&w.map, who, from, t);
    if (p.wave == 0 || known[w.map.nr(core)] == Rumour::Room(RoomKind::Core)) && reach(core) {
        (p.aim, p.dig) = (Some(core), None);
    } else if p.aim.is_some_and(|t| t != core && new(t) && reach(t)) {
        p.dig = None;
    } else if let Some(way) = search(&w.map, who, from, 100_000, |_| 0, |t, _| new(t)) {
        (p.aim, p.dig) = (way.tiles.last().copied(), None);
    } else {
        plan_dig(w, rules, p, core);
        return;
    }
    let Some(aim) = p.aim else { return };
    let traps: Vec<Tile> = known.iter().enumerate().filter(|(_, r)| matches!(r, Rumour::Trap(_))).map(|(nr, _)| w.map.tile(nr)).collect();
    if !traps.is_empty() {
        p.route = dig::round_traps(&w.map, who, from, aim, &traps);
    }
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
