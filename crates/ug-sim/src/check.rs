//! What must hold in every world, whatever happens. The match program asks every 100 ticks; a broken rule names the system to blame.

use std::collections::{BTreeMap, BTreeSet};
use ug_contract::*;

/// Ticks between two looks.
pub const EVERY: u32 = 100;
/// So many looks in a row without a way, or without a step on the way, are a fault: over 20 seconds.
const LOOKS: u32 = 5;

#[derive(Default)]
pub struct Watch {
    gold: Option<u64>,
    /// Gold that may have come from nowhere since the last look: sales, gems, gifts.
    allowed: u64,
    no_way: BTreeMap<CreatureId, u32>,
    still: BTreeMap<CreatureId, (Pos, u32)>,
}

impl Watch {
    /// Every tick, with its events and before [`Watch::look`].
    pub fn hear(&mut self, w: &World, rules: &Rules, events: &[Event]) {
        for e in events {
            if let Event::Sold(..) = e {
                self.allowed += 300;
            }
        }
        for (_, order) in w.queue.iter().map(|c| (c.by, c.order)) {
            if let Order::Remove { .. } = order {
                self.allowed += 500;
            }
        }
        for r in w.story.rows.iter().filter(|r| r.done_at == Some(w.tick)) {
            for then in &r.then {
                if let Then::Give { gold, .. } = then {
                    self.allowed += u64::from(*gold);
                }
            }
        }
        if w.tick.is_multiple_of(HZ) {
            let gems =
                w.creatures.iter().filter(|(_, c)| matches!(c.work.task, Some(Task::Mine(t)) if w.map[t].ground == Ground::Gems)).count();
            self.allowed += gems as u64 * u64::from(rules.base.mine_gems) * 2;
        }
    }

    pub fn look(&mut self, w: &World, rules: &Rules) -> Vec<String> {
        let mut bad = Vec::new();
        self.gold(w, rules, &mut bad);
        self.creatures(w, rules, &mut bad);
        land(w, &mut bad);
        bad
    }

    fn gold(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        let now = all_gold(w, rules);
        if let Some(was) = self.gold
            && now > was + self.allowed
        {
            bad.push(format!("gold: {} more than {} s ago, only {} explained", now - was, EVERY / HZ, self.allowed));
        }
        self.gold = Some(now);
        self.allowed = 0;
        for (nr, k) in w.keepers.iter().enumerate().filter(|(_, k)| k.plays) {
            if k.stock.gold > k.stock.room_for_gold + 3000 {
                bad.push(format!("gold: keeper {nr} has {} but room for {}", k.stock.gold, k.stock.room_for_gold));
            }
        }
    }

    fn creatures(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        let mut spots: BTreeMap<Tile, CreatureId> = BTreeMap::new();
        for (id, c) in w.creatures.iter() {
            let name = || format!("{} {} of {} ({:?}, {:?})", rules.kind(c.kind).id, id.0, c.keeper.0, c.driver, c.act);
            let at = c.tile();
            let inside = w.map.at(c.walk.at.x.div_euclid(ONE), c.walk.at.y.div_euclid(ONE)).is_some();
            if c.driver != Driver::Hand && (!inside || !w.map[at].ground.open()) {
                bad.push(format!("solid: {} stands in {:?} at {},{}", name(), w.map.cells.get(w.map.nr(at)).map(|c| c.ground), at.x, at.y));
            }
            if c.body.full <= 0 || c.body.health > c.body.full || (c.body.health <= 0 && c.about()) {
                bad.push(format!("health: {} has {} of {}", name(), c.body.health, c.body.full));
            }
            if c.driver == Driver::Down && c.body.dies_at + 200 < w.tick {
                bad.push(format!("down: {} should be gone since tick {}", name(), c.body.dies_at));
            }
            if (c.driver == Driver::Captive) != c.captive.is_some() && !matches!(c.driver, Driver::Hand | Driver::Down) {
                bad.push(format!("captive: {} has captive {:?}", name(), c.captive));
            }
            if let Some(Foe::Creature(foe)) = c.fight.foe
                && c.about()
                && let Some(f) = w.creatures.get(foe)
                && (f.captive.is_some() || f.driver == Driver::Hand)
            {
                bad.push(format!("captive: {} fights {}, who is {:?}", name(), foe.0, f.driver));
            }
            if (c.about() || c.driver == Driver::Captive)
                && let Some(spot) = c.spot
                && let Some(other) = spots.insert(spot, id)
            {
                let first = w.creatures.get(other).map(|o| (o.driver, o.act, o.life.plan));
                let room = w.room_at(spot).map(|(_, r)| r.kind);
                bad.push(format!(
                    "spot: {},{} in {room:?} is taken by {} {first:?} and by {}, plan {:?}",
                    spot.x,
                    spot.y,
                    other.0,
                    name(),
                    c.life.plan
                ));
            }
            let walks = c.about() && c.walk.goal.is_some();
            if walks && c.walk.state == Going::NoWay {
                let n = self.no_way.entry(id).or_default();
                *n += 1;
                if *n == LOOKS {
                    bad.push(format!(
                        "noway: {} at {},{} has had no way to {:?} for {} s, plan {:?}, task {:?}",
                        name(),
                        at.x,
                        at.y,
                        c.walk.goal,
                        LOOKS * EVERY / HZ,
                        c.life.plan,
                        c.work.task
                    ));
                }
            } else {
                self.no_way.remove(&id);
            }
            let held = [Status::Root, Status::Stun, Status::Away].iter().any(|s| c.body.has(*s));
            if walks && c.walk.state == Going::Walking && !held && c.fight.blow.is_none() {
                let (pos, n) = self.still.entry(id).or_insert((c.walk.at, 0));
                if pos.dist(c.walk.at) < ONE / 4 {
                    *n += 1;
                    if *n == LOOKS {
                        bad.push(format!(
                            "still: {} at {},{} walks to {:?} but has not moved for {} s, plan {:?}, task {:?}",
                            name(),
                            at.x,
                            at.y,
                            c.walk.goal,
                            LOOKS * EVERY / HZ,
                            c.life.plan,
                            c.work.task
                        ));
                    }
                } else {
                    (*pos, *n) = (c.walk.at, 0);
                }
            } else {
                self.still.remove(&id);
            }
        }
        self.no_way.retain(|id, _| w.creatures.get(*id).is_some());
        self.still.retain(|id, _| w.creatures.get(*id).is_some());
    }
}

/// All gold there is, wherever it lies.
pub fn all_gold(w: &World, rules: &Rules) -> u64 {
    let stocks: u64 = w.keepers.iter().map(|k| u64::from(k.stock.gold) + u64::from(k.magic.hand_gold)).sum();
    let seams: u64 = w.map.cells.iter().filter(|c| c.ground == Ground::Gold).map(|c| u64::from(c.left)).sum();
    let loose: u64 = w
        .things
        .iter()
        .map(|(_, t)| match t.kind {
            ThingKind::Gold(n) | ThingKind::Find(FindKind::Gold(n)) => u64::from(n),
            // Paid back in full when it loses its ground.
            ThingKind::Blueprint { what, .. } => u64::from(rules.device(what).cost),
            _ => 0,
        })
        .sum();
    let carried: u64 = w.creatures.iter().map(|(_, c)| u64::from(c.work.gold) + u64::from(c.raid.gold)).sum();
    stocks + seams + loose + carried
}

fn land(w: &World, bad: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for (id, r) in w.rooms.iter() {
        for t in &r.tiles {
            if w.map[*t].room != Some(id) {
                bad.push(format!("rooms: {:?} {} counts {},{}, but the cell says {:?}", r.kind, id.0, t.x, t.y, w.map[*t].room));
                break;
            }
            seen.insert(*t);
        }
    }
    let lost = w.map.tiles().filter(|t| w.map[*t].room.is_some() && !seen.contains(t)).count();
    if lost > 0 {
        bad.push(format!("rooms: {lost} cells name a room that does not know them"));
    }
    // The books of who can go where, against new ones.
    let mut fresh = Links::default();
    fresh.refresh(&w.map);
    // What was closed in this tick is drawn anew at the next one; only a call that was forgotten is a fault.
    let mut books = w.links.clone();
    books.refresh(&w.map);
    for k in (0..2).map(Keeper) {
        let Some(core) = w.core(k) else { continue };
        for breaks in [false, true] {
            let who = Traveller { keeper: k, fireproof: false, breaks };
            let wrong = w.map.tiles().find(|t| books.joined(&w.map, who, core, *t) != fresh.joined(&w.map, who, core, *t));
            if let Some(t) = wrong {
                bad.push(format!("links: keeper {} to {},{} is wrong (breaks: {breaks}); somebody forgot opened or closed", k.0, t.x, t.y));
            }
        }
    }
    let waiting = w.asks.land.len() + w.asks.hurt.len() + w.asks.afflict.len() + w.asks.arrive.len() + w.asks.mood.len();
    if waiting > 2000 {
        bad.push(format!("asks: {waiting} wait for an answer; somebody does not empty his list"));
    }
}
