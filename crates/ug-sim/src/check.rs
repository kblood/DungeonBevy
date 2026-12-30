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
    /// Gold that may come from nowhere in this tick: sales, gems, gifts.
    allowed: u64,
    /// Found between two looks.
    found: Vec<String>,
    minds: BTreeMap<CreatureId, Mind>,
    /// How many looks in a row something was so.
    lasting: BTreeMap<(&'static str, u32), u32>,
    /// What heroes on their way in may still bring in their pockets.
    purses: u64,
    no_way: BTreeMap<CreatureId, u32>,
    still: BTreeMap<CreatureId, (Pos, u32)>,
    /// How each one who is out went.
    ends: BTreeMap<CreatureId, &'static str>,
}

/// What one creature has been doing lately.
#[derive(Default)]
struct Mind {
    plan_since: u32,
    /// New plans since the last look.
    changes: u32,
    fed: u32,
    /// Where it last stood for good, and since when.
    at: Pos,
    since: u32,
    /// Where it was a tick ago, and since when its feet go without getting on.
    last: Pos,
    treads: u32,
    /// Its driver a tick ago, and when it last struck, was struck or got on in a fight.
    driver: Option<Driver>,
    fought: u32,
}

impl Watch {
    /// Before every tick, when the orders for it are in the queue.
    pub fn before(&mut self, w: &World) {
        self.allowed = 0;
        for c in w.queue.iter().filter(|c| c.tick == w.tick + 1) {
            if let Order::Remove { .. } = c.order {
                self.allowed += 500;
            }
        }
    }
    /// Every tick, with its events and before [`Watch::look`].
    pub fn hear(&mut self, w: &World, rules: &Rules, events: &[Event]) {
        for e in events {
            match e {
                Event::Sold(..) => self.allowed += 300,
                Event::WaveComes { size, .. } => self.purses += u64::from(*size) * 210,
                _ => {}
            }
        }
        for r in w.story.rows.iter().filter(|r| r.done_at == Some(w.tick)) {
            for then in &r.then {
                if let Then::Give { gold, .. } = then {
                    self.allowed += u64::from(*gold);
                }
            }
        }
        for e in events {
            if let Event::Stroke { at, act: Act::Mine, .. } = e
                && w.map[*at].ground == Ground::Gems
            {
                self.allowed += u64::from(rules.base.mine_gems / 2).max(1);
            }
        }
        let now = all_gold(w, rules);
        if let Some(was) = self.gold
            && now > was + self.allowed
        {
            let more = now - was - self.allowed;
            let purses = more.min(self.purses);
            self.purses -= purses;
            if more > purses {
                let lately: String = events.iter().filter(|e| !matches!(e, Event::Tile(_))).map(|e| format!(" {e:?}")).take(12).collect();
                self.found.push(format!("gold: tick {}: {} more, only {} explained;{lately}", w.tick, now - was, self.allowed));
            }
        }
        self.gold = Some(now);
        for e in events {
            let (what, id) = match *e {
                Event::Escaped(id, _) => ("Escaped", id),
                // A hero who escapes leaves as well.
                Event::Left(id, _) if !self.ends.contains_key(&id) => ("Left", id),
                Event::Died { who, .. } => ("Died", who),
                Event::Withered { who, .. } => ("Withered", who),
                _ => continue,
            };
            if let Some(first) = self.ends.insert(id, what) {
                self.found.push(format!("twice: tick {}: {} is out by {what}, but was already by {first}", w.tick, id.0));
            }
        }
        for (id, c) in w.creatures.iter() {
            let new = !self.minds.contains_key(&id);
            let mind = self.minds.entry(id).or_default();
            if mind.plan_since != c.life.plan_since && c.driver == Driver::Life {
                (mind.plan_since, mind.changes) = (c.life.plan_since, mind.changes + 1);
            }
            if c.captive.is_none() || c.act == Act::Eat || new {
                mind.fed = w.tick;
            }
            let kind = rules.kind(c.kind);
            let name = || format!("{} {} of {} at {},{} ({:?}, {:?}, {:?})", kind.id, id.0, c.keeper.0, c.tile().x, c.tile().y, c.driver, c.act, c.life.plan);
            let step = mind.last.dist(c.walk.at);
            let own = c.fight.thrown.is_some() || c.walk.was == c.walk.at || kind.has(Trick::Blinks);
            if !new && mind.driver == Some(c.driver) && c.about() && step > ONE && !own {
                self.found.push(format!("jumps: tick {}: {} goes {step} parts at once", w.tick, name()));
            }
            let held = [Status::Root, Status::Stun, Status::Away].iter().any(|s| c.body.has(*s));
            if c.act != Act::Go || step > 2 || held || c.driver == Driver::Player || c.walk.state == Going::There {
                mind.treads = w.tick;
            } else if w.tick == mind.treads + secs(4) {
                self.found.push(format!("treads: tick {}: {} walks on the spot, goal {:?} {:?} task {:?}", w.tick, name(), c.walk.goal, c.walk.state, c.work.task));
            }
            if c.driver != Driver::Fight || c.fight.blow.is_some() || step > 2 || held {
                mind.fought = w.tick;
            } else if w.tick == mind.fought + secs(12) {
                let foe = if let Some(Foe::Creature(f)) = c.fight.foe { w.creatures.get(f).map(|f| (rules.kind(f.kind).id.clone(), f.tile(), f.driver)) } else { None };
                self.found.push(format!("gapes: tick {}: {} stands in a fight for 12 s, {:?} {foe:?}, flees until {}", w.tick, name(), c.fight.foe, c.fight.flees_until));
            }
            (mind.last, mind.driver) = (c.walk.at, Some(c.driver));
            if mind.at.dist(c.walk.at) > ONE || c.driver != Driver::Raid {
                (mind.at, mind.since) = (c.walk.at, w.tick);
            }
        }
    }

    pub fn look(&mut self, w: &World, rules: &Rules) -> Vec<String> {
        let mut bad = std::mem::take(&mut self.found);
        self.creatures(w, rules, &mut bad);
        self.habits(w, rules, &mut bad);
        self.hands(w, &mut bad);
        self.things(w, &mut bad);
        land(w, &mut bad);
        bad
    }

    /// True exactly once: when it has been so for `looks` looks in a row.
    fn lasts(&mut self, what: &'static str, nr: u32, so: bool, looks: u32) -> bool {
        if !so {
            self.lasting.remove(&(what, nr));
            return false;
        }
        let n = self.lasting.entry((what, nr)).or_default();
        *n += 1;
        *n == looks
    }

    /// Whoever dithers, idles, starves or stands about.
    fn habits(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        let mut beds: BTreeMap<Tile, CreatureId> = BTreeMap::new();
        let mut cells: BTreeMap<Tile, CreatureId> = BTreeMap::new();
        for (nr, k) in w.keepers.iter().enumerate().filter(|(_, k)| k.plays) {
            // Handed to them by a level, it may be more than fits; so much is a leak.
            if k.stock.gold > k.stock.room_for_gold + 8000 {
                bad.push(format!("purse: keeper {nr} has {} but room for {}", k.stock.gold, k.stock.room_for_gold));
            }
        }
        for (id, c) in w.creatures.iter() {
            let kind = rules.kind(c.kind);
            let at = c.tile();
            let name = || format!("{} {} of {} at {},{} ({:?}, {:?}, {:?})", kind.id, id.0, c.keeper.0, at.x, at.y, c.driver, c.act, c.life.plan);
            let Some(mind) = self.minds.get_mut(&id) else { continue };
            let changes = std::mem::take(&mut mind.changes);
            let (fed, since) = (mind.fed, mind.since);
            if self.lasts("dither", id.0, c.driver == Driver::Life && changes >= 4, 4) {
                bad.push(format!("dither: {} has {changes} new plans in {} s, again and again; barred {:?}", name(), EVERY / HZ, c.life.barred));
            }
            if let Some(cap) = c.captive {
                let hungry = cap.fate == Fate::Hold
                    && !kind.has(Trick::NeedsNothing)
                    && w.state(cap.of).stock.meals > 6
                    && w.tick > fed.max(cap.since) + secs(150);
                if self.lasts("fed", id.0, hungry, 12) {
                    bad.push(format!("fed: {} is held since {} and has not eaten since {fed}", name(), cap.since));
                }
                let astray = c.driver == Driver::Captive && w.room_at(at).is_none_or(|(_, r)| r.owner != cap.of);
                if self.lasts("astray", id.0, astray, 24) {
                    bad.push(format!("astray: {} is a captive in no ward for two minutes, goal {:?} {:?}", name(), c.walk.goal, c.walk.state));
                }
                if c.driver == Driver::Captive
                    && c.spot == Some(at)
                    && let Some(other) = cells.insert(at, id)
                {
                    bad.push(format!("cells: {} and {} in one place", name(), other.0));
                }
            }
            if let Some(bed) = c.life.bed
                && c.captive.is_none()
                && let Some(other) = beds.insert(bed, id)
            {
                bad.push(format!("beds: {} and {} share {},{}", name(), other.0, bed.x, bed.y));
            }
            let stands = c.driver == Driver::Raid && w.tick > since + secs(240);
            if self.lasts("stands", id.0, stands, 1) {
                let party = w.town.parties.iter().find(|p| p.members.contains(&id));
                // Whom the others fight, when that is what keeps it.
                let fights = |m: &CreatureId| w.creatures.get(*m).filter(|c| c.driver == Driver::Fight).map(|c| (*m, c.tile(), c.fight.foe));
                let fights: Vec<_> = party.iter().flat_map(|p| p.members.iter().filter_map(fights)).collect();
                let foe = fights.iter().find_map(|f| match f.2 {
                    Some(Foe::Creature(id)) => w.creatures.get(id).map(|c| (rules.kind(c.kind).id.clone(), c.keeper, c.driver, c.tile(), c.body.share())),
                    _ => None,
                });
                let party = party.map(|p| (p.wave, p.mood, p.against, p.aim, p.dig, p.failed, p.leader));
                bad.push(format!(
                    "stands: {} has not gone anywhere for 4 min, goal {:?} {:?}, home {}, party {party:?}, fights {fights:?} {foe:?}",
                    name(),
                    c.walk.goal,
                    c.walk.state,
                    c.raid.going_home
                ));
            }
            if c.life.hunger > 1000 || c.life.tired > 1000 || c.life.mood > 1000 {
                bad.push(format!("needs: {} hunger {} tired {} mood {}", name(), c.life.hunger, c.life.tired, c.life.mood));
            }
            let work = if c.driver == Driver::Work && c.work.task.is_none() { undone(w, rules, c) } else { None };
            if self.lasts("lazy", id.0, work.is_some(), LOOKS) {
                bad.push(format!("lazy: {} has nothing to do, but {work:?} waits; avoids {:?}", name(), c.work.avoid));
            }
        }
        self.minds.retain(|id, _| w.creatures.get(*id).is_some());
        self.lasting.retain(|k, _| matches!(k.0, "thing" | "door" | "eyes") || w.creatures.get(CreatureId(k.1)).is_some());
    }

    /// Hands, eyes and arms hold exactly those who say they are held.
    fn hands(&mut self, w: &World, bad: &mut Vec<String>) {
        let mut held: BTreeMap<CreatureId, u32> = BTreeMap::new();
        for (nr, k) in w.keepers.iter().enumerate() {
            let grips = (0..k.magic.persons()).flat_map(|p| k.magic.hand_of(p).iter().copied().chain(k.magic.falling_of(p).iter().map(|f| f.who)));
            for id in grips {
                *held.entry(id).or_default() += 1;
                let driver = w.creatures.get(id).map(|c| c.driver);
                if driver.is_some_and(|d| d != Driver::Hand) {
                    bad.push(format!("hand: keeper {nr} holds {} who is {driver:?}", id.0));
                }
            }
            // Beaten in this very tick is no fault: the hand notices at the next one.
            let mut eyes = (0..k.magic.persons()).filter_map(|p| k.magic.eyes_of(p));
            let blind = eyes.find(|id| w.creatures.get(*id).is_some_and(|c| c.driver != Driver::Player));
            if self.lasts("eyes", nr as u32, blind.is_some(), 2)
                && let Some(id) = blind
            {
                bad.push(format!("eyes: keeper {nr} looks through {} who does not know", id.0));
            }
        }
        for (id, n) in held.iter().filter(|h| *h.1 > 1) {
            bad.push(format!("hand: {} is held {n} times", id.0));
        }
        // Whoever is picked up is let go of by every pair of eyes at once, so no look and no hold ever meet.
        for (nr, k) in w.keepers.iter().enumerate() {
            if let Some(id) = (0..k.magic.persons()).filter_map(|p| k.magic.eyes_of(p)).find(|id| held.contains_key(id)) {
                bad.push(format!("eyes: keeper {nr} looks through {} who is in a hand", id.0));
            }
        }
        let mut dragged: BTreeMap<CreatureId, CreatureId> = BTreeMap::new();
        for (id, c) in w.creatures.iter() {
            if c.driver == Driver::Hand && !held.contains_key(&id) {
                bad.push(format!("hand: {} of {} hangs in nobody's hand", id.0, c.keeper.0));
            }
            if c.driver == Driver::Player && !w.keepers.iter().any(|k| k.magic.looks(id).is_some()) {
                bad.push(format!("eyes: nobody looks through {} of {}", id.0, c.keeper.0));
            }
            if let Some(body) = c.work.drags
                && let Some(other) = dragged.insert(body, id)
            {
                bad.push(format!("drag: {} is pulled by {} and {}", body.0, other.0, id.0));
            }
        }
    }

    /// Nothing lies in earth, every latch has its door and every door its latch.
    fn things(&mut self, w: &World, bad: &mut Vec<String>) {
        let mut doors = BTreeSet::new();
        let mut devices: BTreeMap<Tile, ThingId> = BTreeMap::new();
        for (id, t) in w.things.iter() {
            let Some(at) = w.map.at(t.at.x.div_euclid(ONE), t.at.y.div_euclid(ONE)) else {
                bad.push(format!("thing: {:?} lies beside the map", t.kind));
                continue;
            };
            let flies = matches!(t.kind, ThingKind::Shot { .. } | ThingKind::Cloud { .. });
            if self.lasts("thing", id.0, !flies && !w.map[at].ground.open(), 2) {
                bad.push(format!("thing: {:?} lies in {:?} at {},{}", t.kind, w.map[at].ground, at.x, at.y));
            }
            if let ThingKind::Door { .. } = t.kind {
                doors.insert(at);
                if self.lasts("door", id.0, w.map[at].latch == Latch::None || w.map[at].owner != t.owner, 2) {
                    let cell = &w.map[at];
                    bad.push(format!("door: of {} at {},{} on {:?} of {} with latch {:?}", t.owner.0, at.x, at.y, cell.ground, cell.owner.0, cell.latch));
                }
            }
            if matches!(t.kind, ThingKind::Door { .. } | ThingKind::Trap { .. } | ThingKind::Blueprint { .. })
                && let Some(other) = devices.insert(at, id)
            {
                bad.push(format!("device: {} and {} stand on {},{}", id.0, other.0, at.x, at.y));
            }
        }
        let bare: Vec<Tile> = w.map.tiles().filter(|t| w.map[*t].latch != Latch::None && !doors.contains(t)).collect();
        let nr = |t: Tile| 1_000_000 + w.map.nr(t) as u32;
        self.lasting.retain(|k, _| k.0 != "door" || k.1 < 1_000_000 || bare.iter().any(|t| nr(*t) == k.1));
        for t in &bare {
            if self.lasts("door", nr(*t), true, 2) {
                bad.push(format!("door: {},{} is {:?} but there is no door", t.x, t.y, w.map[*t].latch));
            }
        }
    }

    fn creatures(&mut self, w: &World, rules: &Rules, bad: &mut Vec<String>) {
        let mut spots: BTreeMap<Tile, CreatureId> = BTreeMap::new();
        for (id, c) in w.creatures.iter() {
            let name = || format!("{} {} of {} ({:?}, {:?})", rules.kind(c.kind).id, id.0, c.keeper.0, c.driver, c.act);
            let at = c.tile();
            let inside = w.map.at(c.walk.at.x.div_euclid(ONE), c.walk.at.y.div_euclid(ONE)).is_some();
            // Who burrows passes under walls; it has to come up on a floor.
            let under = c.body.has(Status::Away) && c.fight.thrown.is_some();
            if c.driver != Driver::Hand && !under && (!inside || !w.map[at].ground.open()) {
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
            let foe = if let Some(Foe::Creature(f)) = c.fight.foe { w.creatures.get(f).map(|x| (f, x)) } else { None };
            let foe = foe.filter(|(_, f)| c.about() && c.fight.blow.is_none() && (f.captive.is_some() || f.driver == Driver::Hand));
            // A blow that has begun falls, also on the place where somebody was a moment ago; so once is nothing.
            if self.lasts("foe", id.0, foe.is_some(), 2)
                && let Some((foe, f)) = foe
            {
                bad.push(format!("foe: {} fights {}, who is {:?}", name(), foe.0, f.driver));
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

/// Marked, within reach of this worker, and nobody is on it.
fn undone(w: &World, rules: &Rules, c: &Creature) -> Option<Task> {
    let (k, who) = (c.keeper, c.traveller(rules));
    let stock = &w.state(k).stock;
    w.map.tiles().find_map(|t| {
        let cell = &w.map[t];
        if !cell.marked.has(k) || !w.links.beside(&w.map, who, c.tile(), t) {
            return None;
        }
        let task = match cell.ground {
            Ground::Earth | Ground::Wall => Task::Dig(t),
            Ground::Gold => Task::Mine(t),
            Ground::Gems if stock.gold < stock.room_for_gold => Task::Mine(t),
            _ => return None,
        };
        let taken = w.creatures.iter().any(|(_, o)| o.keeper == k && o.work.task == Some(task));
        let avoided = c.work.avoid.iter().any(|a| a.0 == task);
        (!taken && !avoided).then_some(task)
    })
}

/// All gold there is, wherever it lies.
pub fn all_gold(w: &World, rules: &Rules) -> u64 {
    let stocks: u64 = w.keepers.iter().map(|k| u64::from(k.stock.gold) + u64::from(k.magic.in_hands())).sum();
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
