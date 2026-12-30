//! A person who plays sensibly but not well: for whole games without anybody at the mouse, and for pictures of a grown dungeon.
//! It sends the same orders as a hand would and keeps its memory out of the world. Looks at the whole map, seen or not: it is a test tool.

use std::{cmp::Reverse, collections::BTreeMap, collections::BinaryHeap};
use ug_contract::*;

/// What it wants, in this order.
const WISHES: [(RoomKind, u8, u8); 17] = [
    (RoomKind::Den, 3, 3),
    (RoomKind::Larder, 3, 3),
    (RoomKind::Vault, 3, 3),
    (RoomKind::Study, 3, 3),
    (RoomKind::DrillYard, 3, 3),
    (RoomKind::Cells, 3, 3),
    (RoomKind::Forge, 3, 3),
    (RoomKind::Den, 3, 3),
    (RoomKind::Larder, 3, 3),
    (RoomKind::Parlour, 3, 3),
    (RoomKind::GuardPost, 2, 3),
    (RoomKind::Pool, 3, 3),
    (RoomKind::Den, 3, 3),
    (RoomKind::Vault, 3, 3),
    (RoomKind::DrillYard, 3, 3),
    (RoomKind::WebNest, 3, 3),
    (RoomKind::Crypt, 4, 3),
];
const TOPICS: [Goods; 12] = [
    Goods::Room(RoomKind::Cells),
    Goods::Room(RoomKind::Forge),
    Goods::Spell(SpellKind::Spark),
    Goods::Device(Device::Trap(TrapKind::Dart)),
    Goods::Room(RoomKind::Parlour),
    Goods::Room(RoomKind::GuardPost),
    Goods::Room(RoomKind::Pool),
    Goods::Spell(SpellKind::Hurry),
    Goods::Room(RoomKind::WebNest),
    Goods::Device(Device::Trap(TrapKind::Gas)),
    Goods::Room(RoomKind::Crypt),
    Goods::Device(Device::Door(DoorKind::Iron)),
];
/// How well it plays. The numbers are guesses at people: one who looks for the buttons, one who has read the hints, one who knows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grade {
    Slow,
    Fair,
    #[default]
    Good,
}
impl Grade {
    pub fn named(name: &str) -> Option<Grade> {
        [("slow", Grade::Slow), ("fair", Grade::Fair), ("good", Grade::Good)].into_iter().find(|g| g.0 == name).map(|g| g.1)
    }
    fn habits(self) -> Habits {
        match self {
            Grade::Slow => Habits { thinks: 5, starts: 40, rests: 30, sites: 1, workers: 5, seams: 2, alarm: 8, devices: 0, spells: 0, war: (1500, 25), topics: 0 },
            Grade::Fair => Habits { thinks: 3, starts: 15, rests: 15, sites: 1, workers: 7, seams: 3, alarm: 5, devices: 4, spells: 3, war: (900, 20), topics: 5 },
            Grade::Good => Habits { thinks: 1, starts: 0, rests: 0, sites: 2, workers: 10, seams: 5, alarm: 0, devices: 14, spells: 1, war: (600, 16), topics: 12 },
        }
    }
}
struct Habits {
    /// Seconds between two thoughts, before the first, after a finished room, and until it notices strangers.
    thinks: u32,
    starts: u32,
    rests: u32,
    alarm: u32,
    /// Seconds between two spells in a fight; 0 for none at all.
    spells: u32,
    sites: usize,
    workers: usize,
    seams: usize,
    devices: usize,
    /// Not before this second against the neighbour's Ember, and only with so many tenths of his strength.
    war: (u32, u32),
    /// So many of the topics it chooses, the rest is left to the study.
    topics: usize,
}
/// With more gold than this it pays a master in the drill yard, for so many at a time.
const RICH: u32 = 3500;
const PUPILS: usize = 2;
/// A place that is not free after so long is given up, another one is chosen.
const PATIENCE: u32 = secs(300);

struct Site {
    wish: usize,
    kind: RoomKind,
    from: Tile,
    to: Tile,
    since: u32,
}
pub struct Player {
    me: Keeper,
    habits: Habits,
    /// Not before: the next room, the next spell.
    rests: u32,
    spells: u32,
    /// Strangers since.
    alarm: u32,
    /// Calls no worker before.
    calls: u32,
    /// On its way to the neighbour's Ember since.
    war: Option<u32>,
    /// Force it set out with.
    force: u32,
    done: Vec<usize>,
    sites: Vec<Site>,
    placed: BTreeMap<Tile, u32>,
    flag: Option<Tile>,
    holds: bool,
    ruled: Option<Fate>,
    /// Last tick it was asked about.
    last: u32,
    /// A helper sits beside the first person of its dungeon: see [`Player::assist`].
    helper: bool,
    /// When it last gave an order that the world must take first.
    acted: u32,
    /// Since when its hand has held something.
    hold_since: Option<u32>,
    /// Looking through a creature until then, and the next time it may.
    eyes_until: Option<u32>,
    next_eyes: u32,
}
/// A helper's pauses and times.
const HELP_PAUSE: u32 = secs(3);
const HELP_CARRY: u32 = secs(20);
const HELP_LOOK: u32 = secs(12);
const HELP_REST: u32 = secs(60);
/// Cost of digging and walking from the core to each tile, and the tile before it.
struct Field {
    cost: Vec<u32>,
    from: Vec<usize>,
}

impl Player {
    pub fn new(me: Keeper) -> Player {
        Player::of(me, Grade::Good)
    }
    /// The second person of a dungeon: it never founds rooms or studies, it helps the first one with hands, spells and eyes.
    pub fn helper(me: Keeper) -> Player {
        Player { helper: true, ..Player::of(me, Grade::Good) }
    }
    /// Whether this is the helper's player: a seat that changes its person gets the other kind.
    pub fn helps(&self) -> bool {
        self.helper
    }
    pub fn of(me: Keeper, grade: Grade) -> Player {
        Player {
            me,
            habits: grade.habits(),
            rests: 0,
            spells: 0,
            alarm: 0,
            calls: secs(20),
            war: None,
            force: 0,
            done: Vec::new(),
            sites: Vec::new(),
            placed: BTreeMap::new(),
            flag: None,
            holds: false,
            ruled: None,
            last: 0,
            helper: false,
            acted: 0,
            hold_since: None,
            eyes_until: None,
            next_eyes: secs(90),
        }
    }

    /// Call it before each tick or each frame and queue what comes out. Thinks once a second or less often.
    pub fn think(&mut self, w: &World, rules: &Rules) -> Vec<Order> {
        let mut out = Vec::new();
        let Some(core) = w.core(self.me) else { return out };
        // Ticks may have been jumped over, so not `tick % HZ`.
        let last = std::mem::replace(&mut self.last, w.tick);
        if w.tick < secs(self.habits.starts) {
            return out;
        }
        let every = secs(self.habits.thinks);
        let due = |phase: u32| (w.tick + every - phase) / every > (last + every - phase) / every;
        if self.helper {
            if due(0) {
                self.assist(w, rules, core, &mut out);
            }
            return out;
        }
        if due(0) {
            self.household(w, rules, core, &mut out);
        }
        if due(7) {
            self.defence(w, rules, core, &mut out);
        }
        if due(13) {
            self.odds_and_ends(w, rules, core, &mut out);
        }
        out
    }

    fn household(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) {
        let field = field(w, self.me, core);
        let state = w.state(self.me);
        let mut gold = state.stock.gold;
        let (me, tick) = (self.me, w.tick);
        let mut built = Vec::new();
        self.sites.retain(|s| {
            let tiles: Vec<Tile> = square(s.from, s.to).collect();
            if tiles.iter().all(|t| w.room_at(*t).is_some_and(|(_, r)| r.kind == s.kind && r.owner == me)) {
                built.push(s.wish);
                return false;
            }
            if tick > s.since + PATIENCE {
                return false;
            }
            let ours = |t: &Tile| w.map[*t].ground == Ground::Land && w.map[*t].owner == me;
            let price = rules.room(s.kind).cost * tiles.len() as u32;
            if tiles.iter().all(ours) {
                if gold >= price {
                    gold -= price;
                    out.push(Order::Build { room: s.kind, from: s.from, to: s.to });
                } else {
                    // Saves for this one, or cheaper rooms would always come first.
                    gold = 0;
                }
            } else if tiles.iter().any(|t| wants_mark(w, me, *t)) {
                out.push(Order::Mark { from: s.from, to: s.to, on: true });
            }
            dig_to(w, me, &field, s.from, out);
            true
        });
        if !built.is_empty() {
            self.rests = tick + secs(self.habits.rests);
        }
        self.done.extend(built);

        let open = w.rooms.iter().filter(|(_, r)| r.owner == me && !matches!(r.kind, RoomKind::Core | RoomKind::Gate)).count();
        // The gate as soon as there is a bed to offer.
        if (open > 0 || tick > secs(60))
            && let Some(gate) = w
                .rooms
                .iter()
                .filter(|(_, r)| r.kind == RoomKind::Gate && !w.company.friends(me, r.owner))
                .filter_map(|(_, r)| middle(r))
                .min_by_key(|t| field.cost[w.map.nr(*t)])
        {
            dig_to(w, me, &field, gate, out);
        }
        self.errands(w, core, &field, out);
        if self.sites.len() < self.habits.sites && tick >= self.rests {
            let wish = WISHES.iter().enumerate().find(|(i, (kind, ..))| {
                !self.done.contains(i)
                    && self.sites.iter().all(|s| s.wish != *i)
                    && state.knows(Goods::Room(*kind))
                    && rules.room(*kind).cost > 0
            });
            // When the last bed is taken, more beds come first.
            let beds = |i: usize| WISHES[i].0 == RoomKind::Den && !self.done.contains(&i) && self.sites.iter().all(|s| s.wish != i);
            let full = state.stock.beds_free == 0 && self.done.len() > 3;
            let wish = (0..WISHES.len()).find(|i| full && beds(*i)).map(|i| (i, &WISHES[i])).or(wish);
            if let Some((wish, (kind, wide, high))) = wish {
                match self.free_place(w, &field, *wide, *high) {
                    Some((from, to)) => self.sites.push(Site { wish, kind: *kind, from, to, since: tick }),
                    None => self.done.push(wish),
                }
            }
        }
        // Always the nearest: a mark somewhere behind the dark must not keep it from them.
        if gold < state.stock.room_for_gold {
            let mut seams: Vec<Tile> =
                w.map.tiles().filter(|t| w.map[*t].ground == Ground::Gold && field.cost[w.map.nr(*t)] < u32::MAX).collect();
            seams.sort_by_key(|t| (field.cost[w.map.nr(*t)], *t));
            for t in seams.into_iter().take(self.habits.seams) {
                dig_to(w, me, &field, t, out);
            }
        }
        if state.craft.topic.is_none()
            && let Some(what) = TOPICS.into_iter().take(self.habits.topics).find(|g| !state.knows(*g))
        {
            out.push(Order::Study { what });
        }
        let workers = w.creatures.iter().filter(|(_, c)| c.keeper == me && rules.kind(c.kind).worker).count();
        if tick >= self.calls && workers < (5 + open).min(self.habits.workers) && gold > 600 {
            self.calls = tick + secs(20);
            out.push(Order::Cast { spell: SpellKind::CallWorker, at: core, whom: None });
        }
    }

    /// What the campaign asks for beyond a good dungeon: rooms of an old one, finds and sleepers.
    fn errands(&self, w: &World, core: Tile, field: &Field, out: &mut Vec<Order>) {
        // The town shall see the painted vault and no way on from it.
        let hush = w.story.level == "whisper" && w.story.raids.is_empty();
        if hush || w.tick < secs(100) || !matches!(w.story.level.as_str(), "cellar" | "whisper" | "bones" | "siege") {
            return;
        }
        let who = Traveller { keeper: self.me, fireproof: false, breaks: false };
        let cut_off = |t: Tile| !w.links.joined(&w.map, who, core, t);
        let rooms = w.rooms.iter().filter(|(_, r)| r.owner == self.me).filter_map(|(_, r)| middle(r));
        let gates = w.rooms.iter()
            .filter(|(_, r)| r.kind == RoomKind::Gate && !w.company.friends(self.me, r.owner))
            .filter_map(|(_, r)| middle(r));
        let finds = w.things.iter().filter(|(_, t)| matches!(t.kind, ThingKind::Find(_))).map(|(_, t)| t.at.tile());
        let sleepers = w.creatures.iter().filter(|(_, c)| c.keeper == NOBODY).map(|(_, c)| c.tile());
        let near = |t: &Tile| field.cost[w.map.nr(*t)] < 80;
        let late = w.tick > secs(200);
        for t in rooms.chain(gates).chain(finds.chain(sleepers).filter(near).filter(|_| late)).filter(|t| cut_off(*t)) {
            dig_to(w, self.me, field, t, out);
        }
    }

    /// A rectangle of earth near the core that touches no other room and no other plan.
    fn free_place(&self, w: &World, field: &Field, wide: u8, high: u8) -> Option<(Tile, Tile)> {
        let good = |t: Tile| {
            let c = &w.map[t];
            c.room.is_none() && c.latch == Latch::None && (c.ground == Ground::Earth || (c.ground == Ground::Land && c.owner == self.me))
        };
        let mut best: Option<(u32, Tile, Tile)> = None;
        for from in w.map.tiles() {
            let (x, y) = (i32::from(from.x), i32::from(from.y));
            let Some(to) = w.map.at(x + i32::from(wide) - 1, y + i32::from(high) - 1) else { continue };
            if !square(from, to).all(good) {
                continue;
            }
            let ring = || {
                (y - 1..=i32::from(to.y) + 1)
                    .flat_map(|y| (x - 1..=i32::from(to.x) + 1).map(move |x| (x, y)))
                    .filter_map(|(x, y)| w.map.at(x, y))
            };
            let planned = |t: Tile| self.sites.iter().any(|s| (s.from.x..=s.to.x).contains(&t.x) && (s.from.y..=s.to.y).contains(&t.y));
            if ring().any(|t| w.map[t].room.is_some() || planned(t)) {
                continue;
            }
            let near = square(from, to).map(|t| field.cost[w.map.nr(t)]).min().unwrap_or(u32::MAX);
            if near == u32::MAX {
                continue;
            }
            // Floor that is open already is a corridor somebody needs.
            let score = near + 6 * square(from, to).filter(|t| !solid(w, *t)).count() as u32;
            if best.is_none_or(|(b, ..)| score < b) {
                best = Some((score, from, to));
            }
        }
        best.map(|(_, from, to)| (from, to))
    }

    fn defence(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) {
        let foes = self.foes(w, rules, core);
        // Not to the other end of the land: they come by themselves.
        let first = foes.first().filter(|f| f.0 < 180).map(|f| f.2);
        self.alarm = if first.is_none() { 0 } else if self.alarm == 0 { w.tick } else { self.alarm };
        let first = first.filter(|_| w.tick >= self.alarm + secs(self.habits.alarm));
        let first = first.or_else(|| self.attack(w, rules, core, out));
        let moved = match (self.flag, first) {
            (Some(a), Some(b)) => a.far(b) > 40,
            (None, None) => false,
            _ => true,
        };
        if moved {
            self.flag = first;
            out.push(Order::Flag { at: first });
        }
        self.spells(w, rules, &foes, out);
    }

    /// The creatures of other dungeons that stand near ours, the nearest first: distance from the core, id and tile.
    fn foes(&self, w: &World, rules: &Rules, core: Tile) -> Vec<(u32, CreatureId, Tile)> {
        let near = |t: Tile| w.map.around(t).chain([t]).any(|t| w.map[t].owner == self.me);
        let mut foes: Vec<(u32, CreatureId, Tile)> = w
            .creatures
            .iter()
            .filter(|(_, c)| c.about() && w.foes(self.me, c.keeper) && !rules.kind(c.kind).worker && near(c.tile()))
            .map(|(id, c)| (c.tile().far(core), id, c.tile()))
            .collect();
        foes.sort();
        foes
    }

    fn can_cast(&self, w: &World, rules: &Rules, s: SpellKind) -> bool {
        let state = w.state(self.me);
        state.knows(Goods::Spell(s))
            && state.magic.mana >= rules.spell(s).mana * 10
            && state.magic.ready.get(&s).is_none_or(|t| *t <= w.tick)
    }

    /// Spark at the nearest foe, and Mend for the most hurt of ours, now and then.
    fn spells(&mut self, w: &World, rules: &Rules, foes: &[(u32, CreatureId, Tile)], out: &mut Vec<Order>) {
        if self.habits.spells == 0 || w.tick < self.spells || foes.is_empty() {
            return;
        }
        self.spells = w.tick + secs(self.habits.spells);
        if let Some((_, id, at)) = foes.first()
            && self.can_cast(w, rules, SpellKind::Spark)
        {
            out.push(Order::Cast { spell: SpellKind::Spark, at: *at, whom: Some(*id) });
        }
        let hurt = w
            .creatures
            .iter()
            .filter(|(_, c)| c.about() && c.keeper == self.me && c.body.share() < 40)
            .min_by_key(|(id, c)| (c.body.share(), *id));
        if let Some((id, c)) = hurt
            && self.can_cast(w, rules, SpellKind::Mend)
        {
            out.push(Order::Cast { spell: SpellKind::Mend, at: c.tile(), whom: Some(id) });
        }
    }

    /// What a helper does beside the first person of its dungeon: spells, the hurt and the idle carried to a bed or to work, and
    /// now and then the eyes of one creature for a while. It builds nothing and sets no flags.
    fn assist(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) {
        let tick = w.tick;
        let state = w.state(self.me);
        let foes = self.foes(w, rules, core);
        self.spells(w, rules, &foes, out);
        if let Some(until) = self.eyes_until {
            if tick >= until {
                out.push(Order::Release);
                (self.eyes_until, self.next_eyes) = (None, tick + secs(HELP_REST));
            } else if state.magic.eyes_of(1).is_some() {
                let go = [(1024, 0), (0, 1024), (-1024, 0), (0, -1024)][(tick / secs(3)) as usize % 4];
                let strike = (tick / secs(1)).is_multiple_of(3).then_some(Slot::A);
                out.push(Order::Steer(Steer { go, look: (0, 0), strike }));
            }
            return;
        }
        if tick < self.acted + HELP_PAUSE {
            return;
        }
        if !state.magic.hand_of(1).is_empty() || state.magic.gold_of(1) > 0 {
            let since = *self.hold_since.get_or_insert(tick);
            if tick >= since + HELP_CARRY {
                out.push(Order::Drop { at: self.place(w, core, &foes), all: true });
                (self.hold_since, self.acted) = (None, tick);
            }
            return;
        }
        self.hold_since = None;
        if tick >= self.next_eyes
            && self.can_cast(w, rules, SpellKind::Possess)
            && let Some((id, at)) = self.quiet(w)
        {
            out.push(Order::Cast { spell: SpellKind::Possess, at, whom: Some(id) });
            (self.eyes_until, self.acted) = (Some(tick + HELP_LOOK), tick);
            return;
        }
        if let Some(order) = self.carried(w) {
            out.push(order);
            self.acted = tick;
        }
    }

    /// Where a helper lets go: at a fight on our own floor, else in a room where people sleep or work, else at the core.
    fn place(&self, w: &World, core: Tile, foes: &[(u32, CreatureId, Tile)]) -> Tile {
        let own = |t: &Tile| w.map[*t].owner == self.me && matches!(w.map[*t].ground, Ground::Land | Ground::Bridge);
        let fight = foes.first().map(|f| f.2).filter(own);
        let rooms = [RoomKind::Den, RoomKind::DrillYard, RoomKind::Larder, RoomKind::Forge]
            .into_iter()
            .find_map(|kind| w.rooms_of(self.me, kind).next().and_then(|(_, r)| middle(r)));
        fight.or(rooms).unwrap_or(core)
    }

    /// One of ours that works or sleeps and that nobody holds: the eyes may go to it.
    fn quiet(&self, w: &World) -> Option<(CreatureId, Tile)> {
        let magic = &w.state(self.me).magic;
        w.creatures
            .iter()
            .filter(|(id, c)| {
                c.keeper == self.me
                    && c.about()
                    && c.captive.is_none()
                    && c.driver == Driver::Life
                    && c.body.share() >= 60
                    && !magic.holds(*id)
                    && magic.looks(*id).is_none()
            })
            .min_by_key(|(id, _)| *id)
            .map(|(id, c)| (id, c.tile()))
    }

    /// The next thing the hand takes: the most hurt of ours, else an idle one, else gold on our floor. Never a creature that
    /// somebody looks through: taking it would let go of that look without a word.
    fn carried(&self, w: &World) -> Option<Order> {
        let magic = &w.state(self.me).magic;
        let mine: Vec<(CreatureId, &Creature)> = w
            .creatures
            .iter()
            .filter(|(id, c)| c.keeper == self.me && c.about() && c.captive.is_none() && !magic.holds(*id) && magic.looks(*id).is_none())
            .collect();
        let hurt = mine.iter().filter(|(_, c)| c.body.share() < 60).min_by_key(|(id, c)| (c.body.share(), *id));
        let idle = mine
            .iter()
            .filter(|(_, c)| c.driver == Driver::Life && matches!(c.life.plan, Plan::Idle | Plan::Wander))
            .min_by_key(|(id, _)| *id);
        if let Some((creature, _)) = hurt.or(idle) {
            return Some(Order::PickUp { creature: *creature });
        }
        let gold = w.things.iter().find(|(_, t)| !t.gone && t.owner == self.me && matches!(t.kind, ThingKind::Gold(_)));
        gold.map(|(thing, _)| Order::PickGold { thing })
    }

    /// To the nearest neighbour's Ember when it is clearly stronger than that one: the flag goes ahead of its people,
    /// a few tiles at a time.
    fn attack(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) -> Option<Tile> {
        // Only a neighbour who still plays has a dungeon to march on. Of two as near, the next one round: no number is everybody's foe.
        let foes = (0..HEROES.0).map(Keeper).filter(|k| w.foes(self.me, *k) && w.state(*k).plays);
        let round = |k: Keeper| (k.0 + HEROES.0 - self.me.0) % HEROES.0;
        let (goal, foe) = foes.filter_map(|k| Some((w.core(k)?, k))).min_by_key(|(at, k)| (at.far(core), round(*k)))?;
        let (start, tenths) = self.habits.war;
        let force = |mine: bool| {
            let side = |c: &Creature| c.keeper == if mine { self.me } else { foe };
            let strong = |c: &Creature| rules.strength(c.kind, c.level) * c.body.share() as u32 / 100;
            w.creatures.iter().filter(|(_, c)| c.about() && side(c)).map(|(_, c)| strong(c)).sum::<u32>()
        };
        let (mine, theirs) = (force(true), force(false));
        let who = Traveller { keeper: self.me, fireproof: false, breaks: true };
        let Some(since) = self.war else {
            if mine * 10 > theirs * tenths && w.tick > secs(start) {
                if w.links.joined(&w.map, who, core, goal) {
                    (self.war, self.force) = (Some(w.tick), mine);
                } else {
                    dig_to(w, self.me, &field(w, self.me, core), goal, out);
                }
            }
            return None;
        };
        if w.tick > since + secs(300) || mine * 2 < self.force {
            self.war = None;
            return None;
        }
        let way = way_to(&w.map, &w.links, who, core, goal)?.tiles;
        // As far as the time allows on foot, with a rest at home first.
        let far = (w.tick - since).saturating_sub(secs(15)) as usize / HZ as usize * 7 / 10;
        way.get(far.min(way.len().saturating_sub(2))).copied()
    }

    fn odds_and_ends(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) {
        let state = w.state(self.me);
        let parlour = w.rooms_of(self.me, RoomKind::Parlour).next().is_some();
        let bones = w.story.level == "bones";
        let rule = if bones {
            Fate::Wither
        } else if parlour {
            Fate::Persuade
        } else {
            Fate::Hold
        };
        if self.ruled != Some(rule) {
            self.ruled = Some(rule);
            out.push(Order::CellRule { fate: rule });
        }
        // Some fall to bones, so that every fate happens.
        for (id, c) in w.creatures.iter() {
            if let Some(cap) = c.captive
                && cap.of == self.me
                && cap.fate == Fate::Hold
                && (id.0.is_multiple_of(3) || !parlour && w.tick > cap.since + secs(60))
            {
                out.push(Order::Judge { captive: id, fate: Fate::Wither });
            }
        }
        // The hand carries somebody idle to the drill yard now and then.
        if self.holds {
            let yard = w.rooms_of(self.me, RoomKind::DrillYard).chain(w.rooms_of(self.me, RoomKind::Den)).next();
            out.push(Order::Drop { at: yard.and_then(|(_, r)| middle(r)).unwrap_or(core), all: true });
            self.holds = false;
        } else if self.habits.thinks == 1 && w.tick / HZ % 45 == 44 {
            let mine = || w.creatures.iter().filter(|(_, c)| c.driver == Driver::Life && c.keeper == self.me);
            let base = &rules.base;
            // The best of those the dummies can't teach any more, when there is gold for it and peace.
            let learns = |c: &Creature| (base.train_cap..base.master_cap).contains(&c.level) && rules.kind(c.kind).train > 0;
            let pays = state.stock.gold > RICH
                && self.flag.is_none()
                && w.rooms_of(self.me, RoomKind::DrillYard).next().is_some()
                && mine().filter(|(_, c)| c.life.lessons > c.level).count() < PUPILS;
            let pupil = mine()
                .filter(|(_, c)| pays && learns(c) && c.life.lessons <= c.level && c.life.plan != Plan::Sleep)
                .max_by_key(|(id, c)| (rules.strength(c.kind, c.level), Reverse(*id)));
            // Whoever has learned all there is stays where it is: in the yard it would cost.
            // With gold to spare always the one that has come furthest, so that somebody is soon ready for the master.
            let idle = || {
                let free = mine().filter(|(_, c)| c.level < base.train_cap && matches!(c.life.plan, Plan::Idle | Plan::Wander));
                free.max_by_key(|(id, c)| (if state.stock.gold > RICH { c.level } else { 0 }, Reverse(*id)))
            };
            if let Some((id, _)) = pupil.or_else(idle) {
                out.push(Order::PickUp { creature: id });
                self.holds = true;
            }
        }
        if w.tick / HZ % 60 / self.habits.thinks == 30 / self.habits.thinks && w.rooms_of(self.me, RoomKind::Forge).next().is_some() && self.placed.len() < self.habits.devices {
            let blueprint = |t: &Thing| t.owner == self.me && matches!(t.kind, ThingKind::Blueprint { .. });
            if w.things.iter().any(|(_, t)| blueprint(t)) {
                return;
            }
            let wanted =
                [Device::Trap(TrapKind::Dart), Device::Door(DoorKind::Wood), Device::Trap(TrapKind::Gong), Device::Trap(TrapKind::Gas)];
            let known: Vec<Device> = wanted.into_iter().filter(|d| state.knows(Goods::Device(*d))).collect();
            let Some(what) = known.get(self.placed.len() % known.len().max(1)).copied() else { return };
            if state.stock.gold < rules.device(what).cost + 300 {
                return;
            }
            if let Some(at) = self.narrow(w, core, matches!(what, Device::Door(_))) {
                self.placed.insert(at, w.tick);
                out.push(Order::Place { what, at });
            }
        }
    }

    /// A tile of ours on the way of the heroes, not beside another device; for a door it must fill a corridor.
    fn narrow(&self, w: &World, core: Tile, door: bool) -> Option<Tile> {
        let gate = || w.rooms_of(self.me, RoomKind::Gate).next().and_then(|(_, r)| middle(r));
        let start = w.town.entrance.or_else(gate)?;
        let who = Traveller { keeper: self.me, fireproof: false, breaks: true };
        let way = way_to(&w.map, &w.links, who, start, core)?;
        let busy: Vec<Tile> = w.things.iter().map(|(_, t)| t.at.tile()).collect();
        way.tiles.into_iter().rev().find(|t| {
            let shut = |dx: i32, dy: i32| w.map.at(i32::from(t.x) + dx, i32::from(t.y) + dy).is_none_or(|t| !w.map[t].ground.open());
            let cell = &w.map[*t];
            let corridor = (shut(1, 0) && shut(-1, 0)) || (shut(0, 1) && shut(0, -1));
            let apart = self.placed.keys().all(|p| p.far(*t) > 20) && t.far(core) > 50;
            let ours = cell.ground == Ground::Land && cell.owner == self.me && cell.room.is_none();
            (corridor || !door) && apart && ours && !busy.contains(t)
        })
    }
}

fn middle(r: &Room) -> Option<Tile> {
    r.tiles.get(r.tiles.len() / 2).copied()
}
fn solid(w: &World, t: Tile) -> bool {
    w.map[t].ground.diggable()
}
/// Marks on what one has not seen are refused.
fn wants_mark(w: &World, me: Keeper, t: Tile) -> bool {
    solid(w, t) && w.map[t].seen.has(me) && !w.map[t].marked.has(me)
}
fn square(from: Tile, to: Tile) -> impl Iterator<Item = Tile> {
    (from.y..=to.y).flat_map(move |y| (from.x..=to.x).map(move |x| Tile { x, y }))
}

fn field(w: &World, me: Keeper, core: Tile) -> Field {
    let mut f = Field { cost: vec![u32::MAX; w.map.cells.len()], from: vec![usize::MAX; w.map.cells.len()] };
    let price = |c: &Cell| match c.ground {
        Ground::Land | Ground::Path | Ground::Bridge => Some(1),
        Ground::Water => Some(2),
        Ground::Earth => Some(4),
        Ground::Gold => Some(6),
        Ground::Wall if c.owner == me => Some(12),
        _ => None,
    };
    let mut heap = BinaryHeap::from([Reverse((0u32, w.map.nr(core)))]);
    f.cost[w.map.nr(core)] = 0;
    while let Some(Reverse((cost, nr))) = heap.pop() {
        if cost > f.cost[nr] {
            continue;
        }
        for t in w.map.sides(w.map.tile(nr)) {
            let i = w.map.nr(t);
            if let Some(more) = price(&w.map[t])
                && cost + more < f.cost[i]
            {
                (f.cost[i], f.from[i]) = (cost + more, nr);
                heap.push(Reverse((cost + more, i)));
            }
        }
    }
    f
}
/// Marks what is solid on the way from the core.
fn dig_to(w: &World, me: Keeper, field: &Field, to: Tile, out: &mut Vec<Order>) {
    let mut nr = w.map.nr(to);
    while let Some(next) = field.from.get(nr) {
        let t = w.map.tile(nr);
        if wants_mark(w, me, t) {
            out.push(Order::Mark { from: t, to: t, on: true });
        }
        nr = *next;
    }
}
