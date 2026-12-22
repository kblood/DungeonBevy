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
    done: Vec<usize>,
    sites: Vec<Site>,
    placed: BTreeMap<Tile, u32>,
    flag: Option<Tile>,
    holds: bool,
    ruled: Option<Fate>,
    /// Last tick it was asked about.
    last: u32,
}
/// Cost of digging and walking from the core to each tile, and the tile before it.
struct Field {
    cost: Vec<u32>,
    from: Vec<usize>,
}

impl Player {
    pub fn new(me: Keeper) -> Player {
        Player { me, done: Vec::new(), sites: Vec::new(), placed: BTreeMap::new(), flag: None, holds: false, ruled: None, last: 0 }
    }

    /// Call it before each tick or each frame and queue what comes out. Thinks once a second.
    pub fn think(&mut self, w: &World, rules: &Rules) -> Vec<Order> {
        let mut out = Vec::new();
        let Some(core) = w.core(self.me) else { return out };
        // Ticks may have been jumped over, so not `tick % HZ`.
        let last = std::mem::replace(&mut self.last, w.tick);
        let due = |phase: u32| (w.tick + HZ - phase) / HZ > (last + HZ - phase) / HZ;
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
        self.done.extend(built);

        let open = w.rooms.iter().filter(|(_, r)| r.owner == me && !matches!(r.kind, RoomKind::Core | RoomKind::Gate)).count();
        // The gate as soon as there is a bed to offer.
        if (open > 0 || tick > secs(60))
            && let Some(gate) = w
                .rooms
                .iter()
                .filter(|(_, r)| r.kind == RoomKind::Gate && r.owner != me)
                .filter_map(|(_, r)| middle(r))
                .min_by_key(|t| field.cost[w.map.nr(*t)])
        {
            dig_to(w, me, &field, gate, out);
        }
        if self.sites.len() < 2 {
            let wish = WISHES.iter().enumerate().find(|(i, (kind, ..))| {
                !self.done.contains(i)
                    && self.sites.iter().all(|s| s.wish != *i)
                    && state.knows(Goods::Room(*kind))
                    && rules.room(*kind).cost > 0
            });
            if let Some((wish, (kind, wide, high))) = wish {
                match self.free_place(w, &field, *wide, *high) {
                    Some((from, to)) => self.sites.push(Site { wish, kind: *kind, from, to, since: tick }),
                    None => self.done.push(wish),
                }
            }
        }
        let marked = w.map.tiles().filter(|t| matches!(w.map[*t].ground, Ground::Gold | Ground::Gems) && w.map[*t].marked.has(me)).count();
        if marked < 3 && gold < state.stock.room_for_gold {
            let mut seams: Vec<Tile> =
                w.map.tiles().filter(|t| w.map[*t].ground == Ground::Gold && field.cost[w.map.nr(*t)] < u32::MAX).collect();
            seams.sort_by_key(|t| (field.cost[w.map.nr(*t)], *t));
            for t in seams.into_iter().take(5) {
                dig_to(w, me, &field, t, out);
            }
        }
        if state.craft.topic.is_none()
            && let Some(what) = TOPICS.into_iter().find(|g| !state.knows(*g))
        {
            out.push(Order::Study { what });
        }
        let workers = w.creatures.iter().filter(|(_, c)| c.keeper == me && rules.kind(c.kind).worker).count();
        if (tick / HZ).is_multiple_of(20) && workers < 5 + open.min(5) && gold > 600 {
            out.push(Order::Cast { spell: SpellKind::CallWorker, at: core, whom: None });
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
        let state = w.state(self.me);
        let near = |t: Tile| w.map.around(t).chain([t]).any(|t| w.map[t].owner == self.me);
        let mut foes: Vec<(u32, CreatureId, Tile)> = w
            .creatures
            .iter()
            .filter(|(_, c)| c.about() && self.me.hates(c.keeper) && !rules.kind(c.kind).worker && near(c.tile()))
            .map(|(id, c)| (c.tile().far(core), id, c.tile()))
            .collect();
        foes.sort();
        // Not to the other end of the land: they come by themselves.
        let first = foes.first().filter(|f| f.0 < 180).map(|f| f.2);
        let moved = match (self.flag, first) {
            (Some(a), Some(b)) => a.far(b) > 40,
            (None, None) => false,
            _ => true,
        };
        if moved {
            self.flag = first;
            out.push(Order::Flag { at: first });
        }
        let can = |s: SpellKind| {
            state.knows(Goods::Spell(s))
                && state.magic.mana >= rules.spell(s).mana * 10
                && state.magic.ready.get(&s).is_none_or(|t| *t <= w.tick)
        };
        if let Some((_, id, at)) = foes.first()
            && can(SpellKind::Spark)
        {
            out.push(Order::Cast { spell: SpellKind::Spark, at: *at, whom: Some(*id) });
        }
        let hurt = w
            .creatures
            .iter()
            .filter(|(_, c)| c.about() && c.keeper == self.me && c.body.share() < 40)
            .min_by_key(|(id, c)| (c.body.share(), *id));
        if let Some((id, c)) = hurt
            && can(SpellKind::Mend)
        {
            out.push(Order::Cast { spell: SpellKind::Mend, at: c.tile(), whom: Some(id) });
        }
    }

    fn odds_and_ends(&mut self, w: &World, rules: &Rules, core: Tile, out: &mut Vec<Order>) {
        let state = w.state(self.me);
        let parlour = w.rooms_of(self.me, RoomKind::Parlour).next().is_some();
        let rule = if parlour { Fate::Persuade } else { Fate::Hold };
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
        } else if w.tick / HZ % 45 == 44 {
            let idle = w
                .creatures
                .iter()
                .find(|(_, c)| c.driver == Driver::Life && c.keeper == self.me && matches!(c.life.plan, Plan::Idle | Plan::Wander));
            if let Some((id, _)) = idle {
                out.push(Order::PickUp { creature: id });
                self.holds = true;
            }
        }
        if w.tick / HZ % 60 == 30 && w.rooms_of(self.me, RoomKind::Forge).next().is_some() && self.placed.len() < 10 {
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
