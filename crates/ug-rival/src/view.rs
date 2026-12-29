//! What a keeper knows at the moment of a thought. The only place that looks at the lands and creatures of others, and only where
//! [`Cell::seen`] has its bit.

use crate::field::Field;
use ug_contract::*;

pub struct View {
    pub me: Keeper,
    pub core: Tile,
    pub field: Field,
    /// Gold and gems it has seen and can get to, the cheapest first.
    pub gold: Vec<(u32, Tile)>,
    /// The nearest gate that nobody has claimed, middle tile.
    pub gate: Option<Tile>,
    pub my_gate: Option<Tile>,
    pub foe_core: Option<Tile>,
    pub workers: u32,
    pub fighters: Vec<CreatureId>,
    /// Sum of [`Rules::strength`] of the fighters, by health.
    pub force: u32,
    /// The same of strangers on its land, and where the one nearest to the core is.
    pub threat: u32,
    pub threat_at: Option<Tile>,
    pub wages: u32,
    /// What it may still spend during this thought.
    pub purse: u32,
}

pub fn strength(rules: &Rules, c: &Creature) -> u32 {
    rules.strength(c.kind, c.level) * c.body.share().clamp(10, 100) as u32 / 100
}

impl View {
    pub fn of(w: &World, rules: &Rules, me: Keeper, mind: &mut Rival) -> Option<View> {
        let core = w.core(me)?;
        let field = Field::new(w, me, core, &mind.bad);
        let mut v = View {
            me,
            core,
            field,
            gold: Vec::new(),
            gate: None,
            my_gate: None,
            foe_core: None,
            workers: 0,
            fighters: Vec::new(),
            force: 0,
            threat: 0,
            threat_at: None,
            wages: 0,
            purse: w.state(me).stock.gold,
        };
        for t in w.map.tiles() {
            let cell = &w.map[t];
            if matches!(cell.ground, Ground::Gold | Ground::Gems)
                && cell.seen.has(me)
                && let Some(cost) = v.field.to(&w.map, t)
            {
                v.gold.push((cost, t));
            }
        }
        v.gold.sort();
        v.places(w);
        v.creatures(w, rules, mind);
        Some(v)
    }

    fn places(&mut self, w: &World) {
        let sees = |t: Tile| w.map[t].seen.has(self.me);
        let mut near = u32::MAX;
        for (_, room) in w.rooms.iter().filter(|(_, r)| r.kind == RoomKind::Gate) {
            let Some(middle) = room.tiles.get(room.tiles.len() / 2).copied() else { continue };
            if room.owner == self.me {
                self.my_gate = Some(middle);
            } else if room.owner == NOBODY && room.tiles.iter().any(|t| sees(*t)) {
                let far = self.field.to(&w.map, middle).unwrap_or(u32::MAX);
                if far < near {
                    (near, self.gate) = (far, Some(middle));
                }
            }
        }
        near = u32::MAX;
        for (_, thing) in w.things.iter().filter(|(_, t)| !t.gone && matches!(t.kind, ThingKind::Core { .. }) && w.foes(t.owner, self.me)) {
            let at = thing.at.tile();
            let far = self.field.to(&w.map, at).unwrap_or(u32::MAX - 1);
            if sees(at) && far < near {
                (near, self.foe_core) = (far, Some(at));
            }
        }
    }

    fn creatures(&mut self, w: &World, rules: &Rules, mind: &mut Rival) {
        let (mut foe, mut near) = (0, u32::MAX);
        for (id, c) in w.creatures.iter().filter(|(_, c)| c.about()) {
            let row = rules.kind(c.kind);
            if c.keeper == self.me {
                if row.worker {
                    self.workers += 1;
                } else {
                    self.fighters.push(id);
                    self.force += strength(rules, c);
                    self.wages += row.pay * u32::from(c.level.max(1));
                }
                continue;
            }
            let at = c.tile();
            if !w.foes(c.keeper, self.me) || !w.map[at].seen.has(self.me) || c.body.has(Status::Unseen) {
                continue;
            }
            let strong = strength(rules, c);
            if c.keeper != HEROES {
                foe += strong;
            }
            // Strange workers near the core are worth a look, but no alarm.
            if !row.worker && (w.map[at].owner == self.me || at.far(self.core) < 60) {
                self.threat += strong;
                if at.far(self.core) < near {
                    (near, self.threat_at) = (at.far(self.core), Some(at));
                }
            }
        }
        // It remembers for some minutes what it has seen.
        mind.foe = foe.max(mind.foe - mind.foe.div_ceil(200));
    }

    /// Money it keeps back for the next payday.
    pub fn reserve(&self, w: &World) -> u32 {
        let soon = w.state(self.me).stock.next_payday.saturating_sub(w.tick) < secs(120);
        if soon { self.wages } else { self.wages / 2 }
    }
}
