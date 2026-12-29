//! Where a goal is now, and the way there.

use crate::{steer::*, walk::*};
use ug_contract::*;

/// Ticks between two searches after a creature that moves.
const AGAIN: u32 = HZ / 2;
/// A creature after another may lose so much before it walks again.
const SLACK: i32 = 128;

impl Walker<'_> {
    /// There, no way, or before a door: is it still so?
    pub fn look_again(&self, walk: &mut Walk, goal: Goal) {
        let (map, tick) = (&self.w.map, self.w.tick);
        let here = walk.at.tile();
        let holds = match walk.state {
            Going::Walking => true,
            Going::There => match goal {
                Goal::To(t) => t == here,
                Goal::Beside(t) => t.touches(here),
                Goal::Near(id, parts) => match self.prey(id) {
                    Some(p) => walk.at.dist(p) <= parts.max(CLOSE) + SLACK,
                    None => false,
                },
            },
            Going::Door(t) => self.valid(t) && pass(&map[t], self.who, self.ghost, map.mates_of(self.who.keeper)) == Pass::Door,
            Going::NoWay => tick < walk.wait_until || !self.reachable(here, goal),
        };
        if !holds {
            walk.state = Going::Walking;
            walk.path.clear();
            (walk.wait_until, walk.began, walk.stuck) = (0, tick, 0);
            (walk.mark, walk.mark_at) = (walk.at, tick);
        }
    }

    fn reachable(&self, here: Tile, goal: Goal) -> bool {
        let World { map, links, .. } = self.w;
        match goal {
            Goal::To(t) => self.valid(t) && links.joined(map, self.who, here, t),
            Goal::Beside(t) => self.valid(t) && links.beside(map, self.who, here, t),
            Goal::Near(id, _) => self.prey(id).and_then(|p| tile_at(map, p)).is_some_and(|t| links.joined(map, self.who, here, t)),
        }
    }

    pub fn aim(&self, walk: &mut Walk, goal: Goal) -> Aim {
        let map = &self.w.map;
        let here = walk.at.tile();
        match goal {
            Goal::To(t) if t == here => {
                let to = t.middle();
                if walk.at.dist(to) <= CLOSE { Aim::There } else { Aim::Straight(to) }
            }
            Goal::Beside(t) if t.touches(here) => {
                // Up to the wall, not in the middle of the floor.
                let (m, near) = (here.middle(), ONE / 2 - wide(self.row.radius));
                let to = Pos { x: m.x + (i32::from(t.x) - i32::from(here.x)) * near, y: m.y + (i32::from(t.y) - i32::from(here.y)) * near };
                if walk.at.dist(to) <= CLOSE { Aim::There } else { Aim::Straight(to) }
            }
            Goal::Near(id, parts) => {
                let Some(p) = self.prey(id) else { return Aim::Lost };
                let d = walk.at.dist(p);
                if d <= parts.max(CLOSE) && (d <= ONE * 3 / 2 || sees(map, walk.at, p)) {
                    return Aim::There;
                }
                if (walk.path.is_empty() || self.w.turn_of(self.id.0, 4)) && clear(map, self.who, walk.at, p, self.row.radius) {
                    walk.path.clear();
                    return Aim::Straight(p);
                }
                Aim::Path
            }
            _ => Aim::Path,
        }
    }

    pub fn wants_way(&self, walk: &mut Walk, goal: Goal) -> bool {
        if walk.path.iter().any(|t| self.shut.contains(t)) {
            walk.path.clear();
        }
        if walk.path.is_empty() {
            return true;
        }
        let Goal::Near(id, _) = goal else { return false };
        self.w.tick >= walk.wait_until && self.prey(id).map(Pos::tile) != walk.path.first().copied()
    }

    pub fn plan(&self, walk: &mut Walk, goal: Goal, searches: &mut u32) -> Aim {
        let here = walk.at.tile();
        walk.wait_until = self.w.tick + AGAIN;
        let mut way = self.way(self.who, here, goal, searches);
        // A fighter does not break down his own or his friend's locked door: round it, or not at all.
        let mates = self.w.map.mates_of(self.who.keeper);
        let own = |t: &Tile| self.w.map[*t].latch == Latch::Locked && mates.has(self.w.map[*t].owner);
        if !self.ghost && way.as_ref().is_some_and(|w| w.tiles.iter().any(own)) {
            way = self.way(Traveller { breaks: false, ..self.who }, here, goal, searches);
        }
        let Some(way) = way else { return Aim::Lost };
        walk.path = way.tiles;
        walk.path.remove(0);
        walk.path.reverse();
        if walk.path.is_empty() { self.aim(walk, goal) } else { Aim::Path }
    }

    fn way(&self, who: Traveller, here: Tile, goal: Goal, searches: &mut u32) -> Option<Way> {
        let World { map, links, .. } = self.w;
        let to = match goal {
            Goal::To(t) | Goal::Beside(t) if !self.valid(t) => return None,
            Goal::To(t) => {
                *searches = searches.saturating_sub(u32::from(links.joined(map, who, here, t)));
                return way_to(map, links, who, here, t);
            }
            Goal::Beside(t) => {
                *searches = searches.saturating_sub(u32::from(links.beside(map, who, here, t)));
                return way_beside(map, links, who, here, t);
            }
            Goal::Near(id, _) => self.prey(id)?,
        };
        let Goal::Near(_, parts) = goal else { return None };
        let t = tile_at(map, to)?;
        *searches = searches.saturating_sub(1);
        if links.joined(map, who, here, t) {
            return way_to(map, links, who, here, t);
        }
        if parts < ONE {
            return None;
        }
        // Nobody can get there, but perhaps to where it can be hit from.
        let near = (parts / ONE + 1) as u32 * 14;
        let hits = |p: Tile| p.middle().dist(to) <= parts && sees(map, p.middle(), to);
        search(map, who, here, 200, |p| p.far(t).saturating_sub(near), |p, _| hits(p))
    }

    /// The next place on the path, with corners cut where the floor is open.
    pub fn next(&self, walk: &mut Walk) -> Option<Pos> {
        let map = &self.w.map;
        let fresh = walk.wait_until == self.w.tick + AGAIN;
        for _ in 0..if fresh { 6 } else { 1 } {
            let n = walk.path.len();
            if n < 2
                || !fresh && !self.w.turn_of(self.id.0, 3)
                || !clear(map, self.who, walk.at, walk.path[n - 2].middle(), self.row.radius)
            {
                break;
            }
            walk.path.pop();
        }
        let next = walk.path.last()?.middle();
        if walk.at.dist(next) > CLOSE {
            return Some(next);
        }
        walk.path.pop();
        walk.path.last().map(|t| t.middle())
    }
}
