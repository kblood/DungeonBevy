//! Where a plan can be carried out. Never a search of ways: `Links::joined` says whether, the distance as the crow flies says which.

use crate::whims::open;
use ug_contract::*;

/// Who has taken what, looked up once a tick and only when somebody asks.
#[derive(Default)]
pub struct Book {
    known: bool,
    /// Spots and places in use or on the way to be.
    taken: std::collections::BTreeSet<Tile>,
    beds: std::collections::BTreeSet<Tile>,
    /// Meals nobody has chosen.
    food: Vec<(ThingId, Tile)>,
    /// Keepers somebody is leaving now.
    pub leaving: Keepers,
}
impl Book {
    pub fn open(&mut self, w: &World) {
        if self.known {
            return;
        }
        self.known = true;
        self.taken = w.taken();
        let mut chosen = Vec::new();
        for (_, c) in w.creatures.iter().filter(|(_, c)| !c.gone) {
            self.beds.extend(c.life.bed);
            if c.driver == Driver::Life {
                self.taken.extend(c.life.place);
                chosen.extend(c.life.meal);
                if c.life.plan == Plan::Leave {
                    self.leaving.set(c.keeper, true);
                }
            }
        }
        let meals = w.things.iter().filter(|(id, t)| t.kind == ThingKind::Food && !t.gone && !chosen.contains(id));
        self.food = meals.map(|(id, t)| (id, t.at.tile())).collect();
    }
    pub fn is_taken(&self, t: Tile) -> bool {
        self.taken.contains(&t)
    }
    pub fn take(&mut self, t: Tile) {
        self.taken.insert(t);
    }
}

/// A free place in such a room. Most rooms offer their spots; in some one may stand anywhere.
pub fn in_room(w: &World, rules: &Rules, book: &Book, c: &Creature, kind: RoomKind, wish: Option<RoomId>, dice: &mut Dice) -> Option<Tile> {
    let (who, from) = (c.traveller(rules), c.tile());
    let anywhere = !matches!(kind, RoomKind::Den | RoomKind::Study | RoomKind::Forge | RoomKind::DrillYard);
    let mut best: Option<(u32, Tile)> = None;
    for (id, room) in w.rooms_of(c.keeper, kind) {
        if !room.tiles.first().is_some_and(|t| w.links.joined(&w.map, who, from, *t)) {
            continue;
        }
        let spots = if room.spots.is_empty() && anywhere { &room.tiles } else { &room.spots };
        // The spots of the cells are for captives: a guard stands between them, if there is room.
        let tiles = if kind == RoomKind::Cells { &room.tiles } else { spots };
        for t in tiles {
            if book.taken.contains(t) || kind == RoomKind::Den && book.beds.contains(t) {
                continue;
            }
            let mut far = from.far(*t) + dice.below(25);
            if wish.is_some_and(|r| r != id) {
                far += 10_000;
            }
            if kind == RoomKind::Cells && room.spots.binary_search(t).is_ok() {
                far += 1000;
            }
            // Guards leave a tile between them while there is room, and stand in the furniture last of all.
            if kind == RoomKind::GuardPost {
                far += 1000 * u32::from((t.x ^ t.y) & 1) + 2000 * u32::from(room.fittings.binary_search(t).is_ok());
            }
            if best.is_none_or(|b| far < b.0) {
                best = Some((far, *t));
            }
        }
    }
    best.map(|b| b.1)
}

pub fn meal(w: &World, rules: &Rules, book: &Book, c: &Creature) -> Option<(ThingId, Tile)> {
    let (who, from) = (c.traveller(rules), c.tile());
    let mine = book.food.iter().filter(|(_, t)| w.map[*t].owner == c.keeper && w.links.joined(&w.map, who, from, *t));
    mine.min_by_key(|(id, t)| (from.far(*t), *id)).copied()
}

/// Vaults and the core pay. Several may stand on the same tile, so nobody has to queue.
pub fn till(w: &World, rules: &Rules, c: &Creature, dice: &mut Dice) -> Option<Tile> {
    let (who, from) = (c.traveller(rules), c.tile());
    let core = w.core(c.keeper);
    let rooms = w.rooms_of(c.keeper, RoomKind::Vault).chain(w.rooms_of(c.keeper, RoomKind::Core));
    let tiles = rooms.flat_map(|(_, r)| &r.tiles).filter(|t| Some(**t) != core);
    let mut near: Vec<(u32, Tile)> = tiles.map(|t| (from.far(*t) + dice.below(20), *t)).collect();
    near.sort_unstable();
    near.into_iter().map(|n| n.1).find(|t| w.links.joined(&w.map, who, from, *t))
}

/// On its own errands nobody goes through strange doors, also when it was under the flag a moment ago.
pub fn legs(rules: &Rules, c: &Creature) -> Traveller {
    Traveller { breaks: rules.kind(c.kind).has(Trick::PassesDoors), ..c.traveller(rules) }
}
/// To the flag it does, as long as there is a strange door: its own locked one it leaves alone.
pub fn to_flag(w: &World, rules: &Rules, c: &Creature) -> Traveller {
    let legs = legs(rules, c);
    let strange = |t: &Thing| !t.gone && matches!(t.kind, ThingKind::Door { .. }) && w.foes(c.keeper, t.owner);
    Traveller { breaks: legs.breaks || w.things.iter().any(|(_, t)| strange(t)), ..legs }
}

/// A place near the flag and not behind a wall, another one for each creature. A strange door with the flag on it is for everybody.
pub fn round_flag(w: &World, rules: &Rules, id: CreatureId, c: &Creature, flag: Tile) -> Option<Tile> {
    w.map.at(flag.x.into(), flag.y.into())?;
    let (who, from) = (to_flag(w, rules, c), c.tile());
    // In its own doorway one does not stand, but on both sides of it.
    let doorway = w.map[flag].latch != Latch::None && !w.foes(c.keeper, w.map[flag].owner);
    let good = |t: &Tile| w.map[*t].latch == Latch::None && (doorway || open(&w.map, t.middle(), flag.middle()));
    let ring = |n: u32| {
        let n = (id.0.wrapping_mul(7).wrapping_add(n) % 25) as i32;
        w.map.at(i32::from(flag.x) + n % 5 - 2, i32::from(flag.y) + n / 5 - 2)
    };
    (0..25).filter_map(ring).filter(good).chain([flag]).find(|t| w.links.joined(&w.map, who, from, *t))
}

/// The way out: its keeper's gate, else any, else where heroes come in.
pub fn way_out(w: &World, rules: &Rules, c: &Creature) -> Option<Tile> {
    let (who, from) = (c.traveller(rules), c.tile());
    let gates = w.rooms.iter().filter(|(_, r)| r.kind == RoomKind::Gate);
    let gates = gates.filter_map(|(_, r)| Some((r.owner != c.keeper, *r.tiles.get(r.tiles.len() / 2)?)));
    let mut out: Vec<(bool, u32, Tile)> = gates.map(|(strange, t)| (strange, from.far(t), t)).collect();
    out.sort_unstable();
    out.into_iter().map(|o| o.2).chain(w.town.entrance).find(|t| w.links.joined(&w.map, who, from, *t))
}

/// Somewhere to stroll to: the room it likes, company, or just about.
pub fn stroll(w: &World, rules: &Rules, book: &Book, id: CreatureId, c: &Creature, dice: &mut Dice) -> Option<Tile> {
    let (who, from) = (c.traveller(rules), c.tile());
    let good = |t: &Tile| {
        let cell = &w.map[*t];
        (cell.owner == c.keeper || cell.ground == Ground::Path)
            && cell.latch == Latch::None
            && !book.taken.contains(t)
            && w.links.joined(&w.map, who, from, *t)
    };
    let whim = dice.below(100);
    if whim < 35
        && let Some(room) = rules.kind(c.kind).likes
        && matches!(room, RoomKind::Crypt | RoomKind::WebNest | RoomKind::Vault | RoomKind::Shrine | RoomKind::Pool)
        && let Some(t) = in_room(w, rules, book, c, room, None, dice)
    {
        return Some(t);
    }
    if whim < 60 {
        let company = w.crowd.near(c.walk.at, 8 * ONE).find(|(other, _)| {
            let idle = |o: &Creature| o.driver == Driver::Life && o.keeper == c.keeper && o.life.there && o.life.plan == Plan::Wander;
            *other != id && w.creatures.get(*other).is_some_and(idle)
        });
        if let Some(t) = company.and_then(|(_, at)| w.map.sides(at.tile()).find(good)) {
            return Some(t);
        }
    }
    if whim < 85 && !w.rooms.is_empty() {
        let mine: Vec<&Room> = w.rooms.iter().map(|r| r.1).filter(|r| r.owner == c.keeper).collect();
        if let Some(t) = dice.pick(&mine).and_then(|r| dice.pick(&r.tiles)).filter(|t| good(t) && Some(**t) != w.core(c.keeper)) {
            return Some(*t);
        }
    }
    (0..8).find_map(|_| w.map.at(i32::from(from.x) + dice.between(-5, 5), i32::from(from.y) + dice.between(-5, 5)).filter(good))
}
