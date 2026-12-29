//! The flag: against strangers on its land, and against the neighbour's Ember.

use crate::{
    errands::{has_rival, joined},
    field::carve,
    lack, note, reaction,
    view::{View, strength},
};
use ug_contract::*;

/// Longest attack, from gathering on.
const ATTACK: u32 = secs(300);
/// Before this even the best one stays at home.
const FIRST: u32 = secs(420);
/// How far the flag goes at a time, in tiles of the way.
const HOP: usize = 9;

fn flag(w: &mut World, mind: &mut Rival, v: &View, at: Option<Tile>, wait: u32) {
    if w.state(v.me).magic.flag != at {
        w.send(v.me, Order::Flag { at });
    }
    mind.next_flag = w.tick + wait;
}

pub fn lead(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    if v.threat > 0 {
        if mind.alarm_since == 0 {
            mind.alarm_since = w.tick;
        }
    } else {
        mind.alarm_since = 0;
    }
    let noticed = mind.alarm_since != 0 && w.tick >= mind.alarm_since + reaction(mind);
    let away = matches!(mind.war, War::Gather | War::March);
    // An attack is only called off for something serious.
    if noticed && mind.war != War::Defend && (!away || v.threat * 2 > v.force) {
        if away {
            mind.last_attack = w.tick;
        }
        mind.war = War::Defend;
        mind.next_flag = 0;
        note(mind, w.tick, format!("strangers, {} against {}", v.threat, v.force));
    }
    match mind.war {
        War::Peace => {
            // A flag nobody has put away, for example after loading a game.
            if w.state(v.me).magic.flag.is_some() {
                flag(w, mind, v, None, 0);
            }
            consider(w, mind, v);
        }
        War::Defend => defend(w, mind, v),
        War::Gather => {
            if w.tick >= mind.next_flag {
                mind.war = War::March;
                mind.next_flag = 0;
            }
        }
        War::March => march(w, rules, mind, v),
    }
}

fn defend(w: &mut World, mind: &mut Rival, v: &View) {
    let Some(at) = v.threat_at else {
        if w.tick >= mind.next_flag {
            flag(w, mind, v, None, 0);
            mind.war = War::Peace;
        }
        return;
    };
    if w.tick < mind.next_flag {
        return;
    }
    // Too strong: all together beside the Ember.
    let home = w.map.sides(v.core).next().unwrap_or(v.core);
    let at = if v.force * 2 < v.threat { home } else { at };
    let old = w.state(v.me).magic.flag;
    if old.is_none_or(|f| f.far(at) > 30) {
        flag(w, mind, v, Some(at), secs(4));
    }
}

/// Is it time to attack? Digs the way there meanwhile.
fn consider(w: &mut World, mind: &mut Rival, v: &View) {
    let (Some(goal), true) = (v.foe_core, has_rival(w, v.me)) else { return };
    let (ratio, least) = match mind.manner {
        Manner::Smith => (130, 5),
        Manner::Committee => (145, 6),
        Manner::Miser => (160, 7),
    };
    // Nobody is attacked before he could have a yard, cells and a door: the best keeper comes after seven minutes, a middling one after eleven.
    let first = FIRST + lack(mind) * HZ / 2;
    // Who has seen nobody there does not think that nobody is there: some fighters for each three minutes.
    let one = v.force / (v.fighters.len() as u32).max(1);
    let guess = mind.foe.max(one * (2 + (w.tick / secs(180)).min(8)));
    // A weak keeper takes the others for weaker or stronger than they are, for some minutes at a time.
    let wrong = Dice::at(w.seed, w.tick / secs(120), Stream::Rival, v.me.0.into()).between(0, lack(mind) as i32 / 2) as u32;
    let guess = guess * (1200 - wrong) / 1200;
    // After four minutes of peace it becomes bolder from minute to minute.
    let waited = w.tick.saturating_sub(mind.last_attack.max(first)) / secs(60);
    let ratio = 100 * ratio / (100 + 8 * waited.saturating_sub(4).min(8));
    let ready = v.force * 100 >= guess * ratio;
    if v.fighters.len() < least || v.force * 100 < guess * ratio * 7 / 10 {
        return;
    }
    if !joined(w, v, goal, true) {
        if v.workers > 0 && carve(w, v.me, &v.field, goal, 10) {
            note(mind, w.tick, "digs a way to the neighbour");
        }
        return;
    }
    if !ready || w.tick < first || mind.last_attack > 0 && waited < 3 {
        return;
    }
    mind.war = War::Gather;
    mind.force = v.force;
    mind.attacks_until = w.tick + ATTACK;
    note(mind, w.tick, format!("attacks with {} against {guess}", v.force));
    // Together at the gate when that is theirs, else on the way.
    let start = v.my_gate.filter(|t| joined(w, v, *t, false));
    let start = start.or_else(|| way(w, v, goal).get(5).copied()).unwrap_or(v.core);
    flag(w, mind, v, Some(start), secs(18));
}

fn way(w: &World, v: &View, goal: Tile) -> Vec<Tile> {
    let who = Traveller { keeper: v.me, fireproof: false, breaks: true };
    way_to(&w.map, &w.links, who, v.core, goal).map(|w| w.tiles).unwrap_or_default()
}

fn march(w: &mut World, rules: &Rules, mind: &mut Rival, v: &View) {
    let now = w.state(v.me).magic.flag.unwrap_or(v.core);
    let (mut mine, mut theirs, mut heads) = (0, 0, 0);
    for (id, _) in w.crowd.near(now.middle(), 7 * ONE) {
        let Some(c) = w.creatures.get(id) else { continue };
        if c.keeper == v.me {
            mine += strength(rules, c);
            heads += usize::from(!rules.kind(c.kind).worker);
        } else if w.foes(c.keeper, v.me) && w.map[c.tile()].seen.has(v.me) {
            theirs += strength(rules, c);
        }
    }
    let way = v.foe_core.map(|goal| way(w, v, goal)).unwrap_or_default();
    let why = match () {
        _ if way.is_empty() => Some("the way is gone"),
        _ if w.tick > mind.attacks_until => Some("it takes too long"),
        _ if v.force * 100 < mind.force * 45 => Some("too many are down"),
        _ if heads > 1 && theirs * 10 > mine * 17 => Some("they are too many"),
        _ => None,
    };
    if let Some(why) = why {
        note(mind, w.tick, format!("goes home: {why}"));
        mind.war = War::Peace;
        mind.last_attack = w.tick;
        flag(w, mind, v, None, 0);
        return;
    }
    // On when most are there and nobody is left to fight, or after some waiting.
    let gathered = heads * 10 >= v.fighters.len() * 6 && theirs == 0;
    if w.tick < mind.next_flag && !gathered {
        return;
    }
    let here = way.iter().enumerate().min_by_key(|(i, t)| (t.far(now), *i)).map_or(0, |n| n.0);
    let mut next = (here + HOP).min(way.len() - 1);
    // A strange door on the way gets the flag itself: whoever follows it breaks the door.
    let strange = |t: &Tile| w.map[*t].latch != Latch::None && !w.company.friends(v.me, w.map[*t].owner);
    if let Some(door) = way[here..=next].iter().position(strange) {
        next = here + door;
    }
    // The flag only stands where somebody has been or can look to.
    while next > here && !w.map[way[next]].seen.has(v.me) {
        next -= 1;
    }
    let at = way[next];
    if !w.map[at].seen.has(v.me) {
        mind.next_flag = w.tick + secs(5);
        return;
    }
    flag(w, mind, v, Some(at), secs(14));
}
