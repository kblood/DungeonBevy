//! Everybody's way, one tick at a time.

use crate::steer::*;
use ug_contract::*;

/// Searches for a way in one tick; who comes too late waits for the next.
const SEARCHES: u32 = 24;
/// Ticks until "no way" is looked at again by itself.
const HOPE: u32 = 3 * HZ;
/// Ticks for one errand, whatever happens.
const LONGEST: u32 = 240 * HZ;
/// So near to the middle counts as there.
pub const CLOSE: i32 = ONE / 10;
/// Length of the arm of somebody who drags a body.
const ARM: i32 = ONE / 2;

pub fn all(w: &mut World, rules: &Rules) {
    if w.map.w < 3 || w.map.h < 3 {
        return;
    }
    let ids = w.creatures.ids();
    if ids.is_empty() {
        return;
    }
    let shut: Vec<Tile> = w.changed.iter().copied().filter(|t| !w.map[*t].ground.open() || w.map[*t].latch != Latch::None).collect();
    let mut searches = SEARCHES;
    // Another one begins each time, so that the searches go round.
    let start = (w.tick as usize).wrapping_mul(SEARCHES as usize) % ids.len();
    for i in 0..ids.len() {
        let id = ids[(start + i) % ids.len()];
        let Some(c) = w.creatures.get_mut(id) else { continue };
        let mut walk = std::mem::take(&mut c.walk);
        let (right, bottom) = (i32::from(w.map.w - 1) * ONE - 1, i32::from(w.map.h - 1) * ONE - 1);
        walk.at = Pos { x: walk.at.x.clamp(ONE, right), y: walk.at.y.clamp(ONE, bottom) };
        // After a jump or a drop nothing is drawn in between.
        let jumped = walk.last == Pos::default() || walk.last.dist(walk.at) > 3 * ONE;
        walk.was = if jumped { walk.at } else { walk.last };
        if let Some(c) = w.creatures.get(id)
            && !c.gone
            && !matches!(c.driver, Driver::Hand | Driver::Player | Driver::Down)
        {
            let who = c.traveller(rules);
            let row = rules.kind(c.kind);
            Walker { w, rules, id, c, row, who, ghost: row.has(Trick::PassesDoors), shut: &shut }.step(&mut walk, &mut searches);
        }
        walk.last = walk.at;
        if let Some(c) = w.creatures.get_mut(id) {
            c.walk = walk;
        }
    }
    drag(w);
}

/// Bodies come after those who drag them, as on a rope.
fn drag(w: &mut World) {
    let pairs: Vec<(Pos, CreatureId)> = w
        .creatures
        .iter()
        .filter(|(_, c)| matches!(c.driver, Driver::Work | Driver::Raid) && !c.gone)
        .filter_map(|(_, c)| Some((c.walk.at, c.work.drags?)))
        .collect();
    for (hand, id) in pairs {
        let Some(c) = w.creatures.get_mut(id) else { continue };
        let far = c.walk.at.dist(hand);
        if c.driver != Driver::Down || far <= ARM {
            continue;
        }
        let to = c.walk.at.toward(hand, (far - ARM).min(ONE / 3));
        c.walk.at = if tile_at(&w.map, to).is_some_and(|t| w.map[t].ground.open()) { to } else { hand };
        c.walk.look = Pos { x: hand.x - to.x, y: hand.y - to.y };
        c.walk.last = c.walk.at;
    }
}

pub struct Walker<'a> {
    pub w: &'a World,
    pub rules: &'a Rules,
    pub id: CreatureId,
    /// Its `walk` is taken out.
    pub c: &'a Creature,
    pub row: &'a KindRow,
    pub who: Traveller,
    pub ghost: bool,
    pub shut: &'a [Tile],
}

/// Where a goal is now.
pub enum Aim {
    There,
    /// Straight to this place.
    Straight(Pos),
    /// Along the path.
    Path,
    Lost,
}

impl Walker<'_> {
    pub fn valid(&self, t: Tile) -> bool {
        self.w.map.at(i32::from(t.x), i32::from(t.y)).is_some()
    }
    pub fn prey(&self, id: CreatureId) -> Option<Pos> {
        // A creature after itself finds its own walk taken out: no goal.
        let c = self.w.creatures.get(id).filter(|c| id != self.id && !c.gone && c.driver != Driver::Hand)?;
        Some(c.walk.at)
    }
    /// Parts in this tick.
    fn speed(&self, walk: &Walk) -> i32 {
        let hurry = if walk.hurry == 0 { 1000 } else { i32::from(walk.hurry) };
        let mut speed = self.row.speed * hurry.min(4000) / 1000;
        for e in &self.c.body.effects {
            speed = match e.status {
                Status::Slow => speed * if (10..100).contains(&e.power) { e.power } else { 60 } / 100,
                Status::Haste => speed * if (101..=300).contains(&e.power) { e.power } else { 140 } / 100,
                _ => speed,
            };
        }
        if let Some(t) = tile_at(&self.w.map, walk.at) {
            let cell = &self.w.map[t];
            match cell.ground {
                Ground::Land if cell.owner == self.c.keeper => speed = speed * 11 / 10,
                Ground::Water if !self.row.flies => speed = speed * 7 / 10,
                _ => {}
            }
        }
        if self.c.work.drags.is_some() {
            speed = speed * 7 / 10;
        }
        speed.clamp(8, ONE / 2)
    }

    fn step(&self, walk: &mut Walk, searches: &mut u32) {
        let (map, tick, body) = (&self.w.map, self.w.tick, &self.c.body);
        let here = walk.at.tile();
        let blow = self.c.fight.blow.is_some();
        let rising = self.c.act == Act::Rise && tick.saturating_sub(self.c.act_since) < HZ;
        let held = blow || rising || body.has(Status::Stun) || body.has(Status::Root);
        if walk.goal.is_none() {
            walk.path.clear();
            walk.sought = None;
        } else if walk.sought != walk.goal {
            walk.path.clear();
            (walk.sought, walk.state) = (walk.goal, Going::Walking);
            (walk.wait_until, walk.began, walk.stuck) = (0, tick, 0);
            (walk.mark, walk.mark_at) = (walk.at, tick);
        }
        if price(&map[here], self.who, map.mates_of(self.who.keeper)).is_none() {
            // Buried, in lava, or in a door that was shut on it.
            if let Some(out) = way_out(map, self.who, walk.at) {
                let at = walk.at.toward(out, self.speed(walk).max(ONE / 12));
                turn(walk, out);
                walk.at = at;
                walk.path.clear();
            }
            return;
        }
        let Some(goal) = walk.goal else { return self.stand(walk, blow) };

        self.look_again(walk, goal);
        if walk.state != Going::Walking {
            return self.stand(walk, blow);
        }
        if held {
            walk.mark_at = tick;
            return self.stand(walk, true);
        }
        let mut aim = self.aim(walk, goal);
        if matches!(aim, Aim::Path) && self.wants_way(walk, goal) {
            if *searches > 0 {
                aim = self.plan(walk, goal, searches);
            } else if walk.path.is_empty() {
                walk.mark_at = tick;
                return self.stand(walk, blow);
            }
        }
        match aim {
            Aim::There => {
                walk.state = Going::There;
                walk.path.clear();
                match goal {
                    Goal::Beside(t) => turn(walk, t.middle()),
                    Goal::Near(id, _) => {
                        if let Some(p) = self.prey(id) {
                            turn(walk, p);
                        }
                    }
                    Goal::To(_) => {}
                }
                self.stand(walk, blow);
            }
            Aim::Lost => {
                (walk.state, walk.wait_until) = (Going::NoWay, tick + HOPE);
                walk.path.clear();
                self.stand(walk, blow);
            }
            Aim::Straight(to) => self.stride(walk, to),
            Aim::Path => {
                if let Some(to) = self.next(walk) {
                    self.stride(walk, to);
                }
            }
        }
        if walk.state == Going::Walking {
            self.watch(walk, goal);
        }
    }

    /// One step towards a place, giving way to others and never into a wall.
    fn stride(&self, walk: &mut Walk, to: Pos) {
        let map = &self.w.map;
        let step = self.speed(walk);
        let from = walk.at;
        let here = from.tile();
        let mates = map.mates_of(self.who.keeper);
        let free = |p: Pos| tile_at(map, p).is_some_and(|t| t == here || pass(&map[t], self.who, self.ghost, mates) == Pass::Free);
        let to_there = from.toward(to, step);
        if let Some(t) = tile_at(map, to_there)
            && t != here
            && pass(&map[t], self.who, self.ghost, map.mates_of(self.who.keeper)) == Pass::Door
        {
            walk.state = Going::Door(t);
            turn(walk, t.middle());
            return;
        }
        let heading = Pos { x: to.x - from.x, y: to.y - from.y };
        let aside = if self.c.body.has(Status::Away) {
            Pos::default()
        } else {
            push(self.w, self.rules, self.id, from, self.row.radius, Some(heading), step)
        };
        let want = Pos { x: to_there.x + aside.x, y: to_there.y + aside.y };
        let tries = [want, to_there, Pos { x: to_there.x, y: from.y }, Pos { x: from.x, y: to_there.y }];
        match tries.into_iter().find(|p| *p != from && free(*p)) {
            Some(p) => walk.at = p,
            None => {
                // Something has closed before it, or it stands badly at a corner: from the middle every way is free.
                walk.at = from.toward(here.middle(), step);
                if self.w.tick >= walk.wait_until {
                    walk.path.clear();
                }
            }
        }
        if step < heading.dist(Pos::default()) {
            let off = off_walls(map, self.who, self.ghost, walk.at, self.row.radius, step / 3);
            if free(off) {
                walk.at = off;
            }
        }
        turn(walk, to);
    }

    /// Whoever does not move makes room, unless it works, sleeps or strikes.
    fn stand(&self, walk: &mut Walk, fixed: bool) {
        let busy = !matches!(self.c.act, Act::Stand | Act::Go | Act::Guard | Act::Cheer | Act::Attack(_)) || self.c.spot.is_some();
        if fixed || busy || self.c.driver == Driver::Captive || self.c.body.has(Status::Away) {
            return;
        }
        let aside = push(self.w, self.rules, self.id, walk.at, self.row.radius, None, 0);
        if aside == Pos::default() {
            return;
        }
        let (map, here) = (&self.w.map, walk.at.tile());
        let to = Pos { x: walk.at.x + aside.x, y: walk.at.y + aside.y };
        let to = off_walls(map, self.who, self.ghost, to, self.row.radius, 14);
        // Where it was sent it stays on the tile.
        let bound = walk.state == Going::There && !matches!(walk.goal, Some(Goal::Near(..)));
        let mates = map.mates_of(self.who.keeper);
        if tile_at(map, to).is_some_and(|t| t == here || !bound && map[t].latch == Latch::None && price(&map[t], self.who, mates) == Some(0)) {
            walk.at = to;
        }
    }

    /// Every plan ends: who gets nowhere looks for another way, and then says so.
    fn watch(&self, walk: &mut Walk, goal: Goal) {
        let tick = self.w.tick;
        if tick < walk.mark_at + HZ {
            return;
        }
        let little = (self.speed(walk) * HZ as i32 / 6).min(ONE / 4);
        let moved = walk.mark.dist(walk.at) > little;
        (walk.mark, walk.mark_at) = (walk.at, tick);
        walk.stuck = if moved { 0 } else { walk.stuck + 1 };
        if !moved {
            walk.path.clear();
        }
        let late = !matches!(goal, Goal::Near(..)) && tick > walk.began + LONGEST;
        if walk.stuck >= 3 || late {
            let here = walk.at.tile();
            let there = match goal {
                Goal::To(t) => t == here,
                Goal::Beside(t) => t.touches(here),
                Goal::Near(..) => false,
            };
            (walk.state, walk.stuck) = (if there { Going::There } else { Going::NoWay }, 0);
            walk.wait_until = tick + HOPE;
        }
    }
}

fn turn(walk: &mut Walk, to: Pos) {
    let look = Pos { x: to.x - walk.at.x, y: to.y - walk.at.y };
    if look != Pos::default() {
        walk.look = look;
    }
}
