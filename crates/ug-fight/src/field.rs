//! A picture of who stands where at the beginning of the tick, and what can be seen.

use ug_contract::*;

/// Half the size of a door and of the Ember, for reaches from edge to edge.
const DOOR: i32 = ONE / 2;
const CORE: i32 = ONE * 3 / 4;
const TRAP: i32 = ONE / 4;

#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub id: CreatureId,
    pub keeper: Keeper,
    pub kind: KindId,
    pub at: Pos,
    /// How far it went in the last tick: for aiming ahead.
    pub went: Pos,
    pub radius: i32,
    /// Hundredths of its health.
    pub share: i32,
    pub foe: Option<Foe>,
    /// Tile it goes to, if its goal is one.
    pub goes: Option<Tile>,
    pub worker: bool,
    pub ranged: bool,
    pub unseen: bool,
    pub away: bool,
    pub runs: bool,
}
/// Where a foe is, how wide, and whose.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Pos,
    pub radius: i32,
    pub owner: Keeper,
}

pub struct Field {
    /// By id.
    pub rows: Vec<Fighter>,
    sides: Keepers,
}
impl Field {
    pub fn of(w: &World, rules: &Rules) -> Field {
        let mut sides = Keepers::default();
        let rows: Vec<Fighter> = w
            .creatures
            .iter()
            .filter(|(_, c)| c.about())
            .map(|(id, c)| {
                let kind = rules.kind(c.kind);
                sides.set(c.keeper, true);
                Fighter {
                    id,
                    keeper: c.keeper,
                    kind: c.kind,
                    at: c.walk.at,
                    went: Pos { x: c.walk.at.x - c.walk.was.x, y: c.walk.at.y - c.walk.was.y },
                    radius: kind.radius,
                    share: c.body.share(),
                    foe: if c.driver == Driver::Fight { c.fight.foe } else { None },
                    goes: match c.walk.goal {
                        Some(Goal::To(t)) => Some(t),
                        _ => None,
                    },
                    worker: kind.worker,
                    ranged: main_shot(kind).is_some(),
                    unseen: c.body.has(Status::Unseen),
                    away: c.body.has(Status::Away),
                    runs: c.driver == Driver::Fight && c.fight.flees_until > w.tick,
                }
            })
            .collect();
        Field { rows, sides }
    }
    pub fn get(&self, id: CreatureId) -> Option<&Fighter> {
        self.rows.binary_search_by_key(&id, |f| f.id).ok().map(|i| &self.rows[i])
    }
    /// Whether anybody is there whom `k` is against: a foe, never a friend.
    pub fn enemies_of(&self, w: &World, k: Keeper) -> bool {
        (0..OWNERS as u8).map(Keeper).any(|o| w.foes(k, o) && (self.sides.has(o) || w.state(o).core.is_some()))
    }
    fn around<'a>(&'a self, w: &'a World, at: Pos, parts: i32) -> impl Iterator<Item = &'a Fighter> + 'a {
        w.crowd.near(at, parts).filter_map(|(id, _)| self.get(id))
    }
    /// Enemies one can hit, middles nearer than `parts`.
    pub fn foes<'a>(&'a self, w: &'a World, me: &Fighter, parts: i32) -> impl Iterator<Item = &'a Fighter> + 'a {
        self.foes_at(w, me.keeper, me.at, parts)
    }
    pub fn foes_at<'a>(&'a self, w: &'a World, side: Keeper, at: Pos, parts: i32) -> impl Iterator<Item = &'a Fighter> + 'a {
        self.around(w, at, parts).filter(move |f| w.foes(side, f.keeper) && !f.away)
    }
    /// Friends, itself among them.
    pub fn friends<'a>(&'a self, w: &'a World, me: &Fighter, parts: i32) -> impl Iterator<Item = &'a Fighter> + 'a {
        let side = me.keeper;
        self.around(w, me.at, parts).filter(move |f| f.keeper == side)
    }
    /// Those of its side who fight the same foe, without itself.
    pub fn others_on<'a>(&'a self, me: &Fighter, foe: Foe) -> impl Iterator<Item = &'a Fighter> + 'a {
        let (id, side) = (me.id, me.keeper);
        self.rows.iter().filter(move |f| f.foe == Some(foe) && f.id != id && f.keeper == side)
    }
    pub fn place(&self, w: &World, foe: Foe) -> Option<Place> {
        match foe {
            Foe::Creature(id) => self.get(id).map(|f| Place { at: f.at, radius: f.radius, owner: f.keeper }),
            Foe::Thing(id) => thing_place(w, id),
        }
    }
}
pub fn thing_place(w: &World, id: ThingId) -> Option<Place> {
    let t = w.things.get(id).filter(|t| !t.gone)?;
    let radius = match t.kind {
        ThingKind::Door { .. } => DOOR,
        ThingKind::Core { .. } => CORE,
        ThingKind::Trap { .. } => TRAP,
        _ => return None,
    };
    Some(Place { at: t.at, radius, owner: t.owner })
}
pub fn door_at(w: &World, at: Tile) -> Option<(ThingId, Keeper)> {
    w.things.iter().find(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Door { .. }) && t.at.tile() == at).map(|(id, t)| (id, t.owner))
}
/// A hostile door, trap or core between a creature and a point.
pub fn thing_ahead(w: &World, me: &Fighter, ahead: Pos) -> Option<Foe> {
    let near = |id: ThingId| {
        thing_place(w, id)
            .is_some_and(|p| {
                w.foes(me.keeper, p.owner)
                    && within_cone(me.at, ahead, p.at, me.at.dist(ahead) + p.radius, p.radius + ONE / 4)
            })
    };
    w.things.iter().map(|(id, _)| id).find(|id| near(*id)).map(Foe::Thing)
}

/// The slot with which a kind fights from afar, if that is its way: it shoots first of all, shoots often, or heals.
pub fn main_shot(kind: &KindRow) -> Option<Slot> {
    /// Ticks between two shots of one who lives by them.
    const OFTEN: u32 = 45;
    let shoots = |s: Slot| matches!(kind.attack(s).kind, AttackKind::Projectile | AttackKind::Beam);
    match () {
        _ if kind.worker => None,
        _ if shoots(Slot::A) => Some(Slot::A),
        _ if shoots(Slot::B) && (kind.attack(Slot::B).wait <= OFTEN || kind.has(Trick::Heals)) => Some(Slot::B),
        _ => None,
    }
}

pub fn see_through(map: &Map, t: Tile) -> bool {
    t.x < map.w && t.y < map.h && map[t].ground.open() && map[t].latch == Latch::None
}
/// Nothing solid and no door between two points. The tiles of both ends don't count, so that a door itself can be hit.
pub fn clear(map: &Map, a: Pos, b: Pos) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let n = dx.abs().max(dy.abs()) / (ONE / 3) + 1;
    let (from, to) = (a.tile(), b.tile());
    (1..n).all(|i| {
        let t = Pos { x: a.x + dx * i / n, y: a.y + dy * i / n }.tile();
        t == from || t == to || see_through(map, t)
    })
}
/// Whether a point lies in front: at most `long` away along the line `from`-`to`, and beside it at most `wide` at the end of that line,
/// less on the way (a third of it at the very beginning).
pub fn within_cone(from: Pos, to: Pos, point: Pos, long: i32, wide: i32) -> bool {
    let (along, beside) = split(from, to, point);
    let length = i64::from(from.dist(to).max(1));
    let part = (along.max(0) * 1000 / length).min(1000);
    along >= 0 && along <= i64::from(long) && beside <= i64::from(wide) * (333 + part * 667 / 1000) / 1000
}
/// Distance of a point along a line and beside it.
pub fn split(from: Pos, to: Pos, point: Pos) -> (i64, i64) {
    let (dx, dy) = (i64::from(to.x - from.x), i64::from(to.y - from.y));
    let (px, py) = (i64::from(point.x - from.x), i64::from(point.y - from.y));
    let length = i64::from(from.dist(to).max(1));
    ((dx * px + dy * py) / length, (dx * py - dy * px).abs() / length)
}
