//! Everything there is. A save is this and nothing else.

use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub tick: u32,
    pub map: Map,
    /// By [`Keeper`] number; always [`OWNERS`] many.
    pub keepers: Vec<KeeperState>,
    /// `ug-rooms`.
    pub rooms: Table<RoomId, Room>,
    pub creatures: Table<CreatureId, Creature>,
    pub things: Table<ThingId, Thing>,
    pub asks: Asks,
    /// For this tick and later ones. Commands of this tick are taken out at its end.
    pub queue: Vec<Command>,
    /// Tiles that `ug-land` changed at the end of the last tick, for those who keep books about tiles.
    pub changed: Vec<Tile>,
    /// `ug-level`.
    pub story: Story,
    /// `ug-invade`.
    pub town: Town,
    /// Who won. `ug-level` writes it; after that nothing moves.
    pub over: Option<Keeper>,
    /// `ug-level`: sides and scores when several people play.
    #[serde(default, skip_serializing_if = "Company::alone")]
    pub company: Company,

    /// These follow from the rest and are made anew at the start of a tick.
    #[serde(skip)]
    pub links: Links,
    #[serde(skip)]
    pub crowd: Crowd,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct KeeperState {
    pub plays: bool,
    /// The computer plays: `ug-rival` sends its commands and writes this.
    pub computer: Option<Rival>,
    /// The thing. Its health is in [`ThingKind::Core`].
    pub core: Option<ThingId>,
    /// Written by `ug-rooms`.
    pub stock: Stock,
    /// Written by `ug-magic`.
    pub magic: Magic,
    /// Written by `ug-craft`.
    pub craft: Craft,
    /// Written by `ug-cells`.
    pub jail: Jail,
}
impl KeeperState {
    pub fn spend(&mut self, gold: u32) -> bool {
        let enough = self.stock.gold >= gold;
        if enough {
            self.stock.gold -= gold;
        }
        enough
    }
    /// What fits; the rest comes back.
    pub fn earn(&mut self, gold: u32) -> u32 {
        let fits = gold.min(self.stock.room_for_gold.saturating_sub(self.stock.gold));
        self.stock.gold += fits;
        gold - fits
    }
    pub fn knows(&self, what: Goods) -> bool {
        self.craft.knows.contains(&what)
    }
}

/// Creatures by place, in squares of 4 by 4 tiles. Those down, captive or in a hand are not in it.
#[derive(Clone, Debug, Default)]
pub struct Crowd {
    wide: usize,
    squares: Vec<Vec<(CreatureId, Pos)>>,
}
impl Crowd {
    fn fill(&mut self, map: &Map, creatures: &Table<CreatureId, Creature>) {
        self.wide = usize::from(map.w).div_ceil(4);
        self.squares.resize(self.wide * usize::from(map.h).div_ceil(4), Vec::new());
        self.squares.iter_mut().for_each(Vec::clear);
        for (id, c) in creatures.iter().filter(|(_, c)| c.about()) {
            let t = c.walk.at.tile();
            let nr = usize::from(t.y / 4) * self.wide + usize::from(t.x / 4);
            if let Some(square) = self.squares.get_mut(nr) {
                square.push((id, c.walk.at));
            }
        }
    }
    /// Who was nearer than `parts` when the tick began, in a fixed order, not by distance.
    pub fn near(&self, at: Pos, parts: i32) -> impl Iterator<Item = (CreatureId, Pos)> {
        let low = Pos { x: at.x - parts, y: at.y - parts }.tile();
        let high = Pos { x: at.x + parts, y: at.y + parts }.tile();
        let rows = usize::from(low.y / 4)..=usize::from(high.y / 4);
        let square = move |y: usize| {
            let from = (y * self.wide + usize::from(low.x / 4)).min(self.squares.len());
            let to = (y * self.wide + usize::from(high.x / 4).min(self.wide.saturating_sub(1)) + 1).min(self.squares.len());
            self.squares.get(from..to).unwrap_or_default().iter().flatten().copied()
        };
        let far = i64::from(parts) * i64::from(parts);
        rows.flat_map(square).filter(move |(_, p)| p.dist2(at) <= far)
    }
}

impl World {
    pub fn new(seed: u64, w: u8, h: u8) -> World {
        World { seed, map: Map::new(w, h), keepers: vec![KeeperState::default(); OWNERS], ..World::default() }
    }
    pub fn dice(&self, stream: Stream, who: u32) -> Dice {
        Dice::at(self.seed, self.tick, stream, who)
    }
    /// Commands of this tick, in order.
    pub fn orders(&self) -> Vec<(Keeper, Order)> {
        self.queue.iter().filter(|c| c.tick == self.tick).map(|c| (c.by, c.order)).collect()
    }
    /// The same, with the person of the dungeon who gave each: for hands, eyes and refusals.
    pub fn signed(&self) -> Vec<(Keeper, u8, Order)> {
        self.queue.iter().filter(|c| c.tick == self.tick).map(|c| (c.by, c.person, c.order)).collect()
    }
    /// For the computer keeper: the same way in as for a player.
    pub fn send(&mut self, by: Keeper, order: Order) {
        self.queue.push(Command { tick: self.tick + 1, by, person: 0, order });
    }
    pub fn keeper(&mut self, k: Keeper) -> &mut KeeperState {
        &mut self.keepers[usize::from(k.0)]
    }
    pub fn state(&self, k: Keeper) -> &KeeperState {
        &self.keepers[usize::from(k.0)]
    }
    /// The middle tile of a keeper's core, while it stands.
    pub fn core(&self, k: Keeper) -> Option<Tile> {
        Some(self.things.get(self.state(k).core?)?.at.tile())
    }
    pub fn room_at(&self, t: Tile) -> Option<(RoomId, &Room)> {
        let id = self.map[t].room?;
        Some((id, self.rooms.get(id)?))
    }
    pub fn rooms_of(&self, k: Keeper, kind: RoomKind) -> impl Iterator<Item = (RoomId, &Room)> {
        self.rooms.iter().filter(move |(_, r)| r.owner == k && r.kind == kind)
    }
    /// How many count against [`BaseRow::most_creatures`]: no workers, no captives, and none that only rise.
    pub fn lodgers(&self, rules: &Rules, k: Keeper) -> usize {
        let lodges = |c: &Creature| c.keeper == k && !c.gone && c.captive.is_none();
        let counts = |kind: &KindRow| !kind.worker && !kind.has(Trick::OnlyRises);
        self.creatures.iter().filter(|(_, c)| lodges(c) && counts(rules.kind(c.kind))).count()
    }
    /// Tiles of a kind of room, weighted with their worth.
    pub fn worth_of(&self, k: Keeper, kind: RoomKind) -> u32 {
        self.rooms_of(k, kind).map(|(_, r)| r.tiles.len() as u32 * u32::from(r.worth) / 1024).sum()
    }
    /// Spots in use, for whoever looks for a free one.
    pub fn taken(&self) -> std::collections::BTreeSet<Tile> {
        self.creatures.iter().filter(|(_, c)| c.about() || c.driver == Driver::Captive).filter_map(|(_, c)| c.spot).collect()
    }
    /// True for one tick in `every`, another one for each `id`: spreads slow work evenly.
    pub fn turn_of(&self, id: u32, every: u32) -> bool {
        (self.tick.wrapping_add(id)).is_multiple_of(every)
    }
    pub fn add_creature(&mut self, rules: &Rules, new: Arrive) -> CreatureId {
        let kind = rules.kind(new.kind);
        let full = rules.grown(new.kind, kind.health, new.level);
        let at = new.at.middle();
        let seed = Dice::at(self.seed, self.tick, Stream::Life, self.creatures.len() as u32).roll() as u32;
        let mut c = Creature {
            kind: new.kind,
            keeper: new.keeper,
            level: new.level.max(1),
            seed,
            act: Act::Rise,
            act_since: self.tick,
            walk: Walk { at, was: at, look: Pos { x: 0, y: ONE }, ..Walk::default() },
            body: Body { health: full, full, ..Body::default() },
            life: Life { mood: 600, ..Life::default() },
            ..Creature::default()
        };
        c.driver = c.home(rules);
        self.creatures.add(c)
    }
    /// Notes and tells what somebody is up to on its own account.
    pub fn whim(&mut self, who: CreatureId, what: Whim, whom: Option<CreatureId>, out: &mut Vec<Event>) {
        let tick = self.tick;
        if let Some(c) = self.creatures.get_mut(who) {
            (c.life.last_whim, c.life.whom) = (Some((what, tick)), whom);
            out.push(Event::Whim { who, what, whom });
        }
    }
    pub fn add_thing(&mut self, kind: ThingKind, at: Pos, owner: Keeper) -> ThingId {
        self.things.add(Thing { kind, at, was: at, owner, since: self.tick, gone: false })
    }
    /// `ug-sim` only: the start of a tick.
    pub fn begin(&mut self) {
        self.tick += 1;
        // A stable sort: whatever the order in which commands of different keepers came in, the result is the same.
        self.queue.sort_by_key(|c| (c.tick, c.by));
        self.links.refresh(&self.map);
        self.crowd.fill(&self.map, &self.creatures);
    }
    /// `ug-sim` only: the end of a tick.
    pub fn end(&mut self) {
        self.creatures.retain(|_, c| !c.gone);
        self.things.retain(|_, t| !t.gone);
        self.queue.retain(|c| c.tick > self.tick);
    }
}
