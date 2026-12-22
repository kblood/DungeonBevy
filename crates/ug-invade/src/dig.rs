//! Ways that are not there yet, and ways round what is.

use crate::hero::near;
use ug_contract::*;

/// Points a tick on earth: an ordinary hero scrapes, a powderbeard digs. On fortified walls it uses powder.
const SCRAPE: u16 = 2;
const DIG: u16 = 4;
const BLAST: u16 = 10;

/// The first solid tile to dig away on the best way from here to there; `None` when digging doesn't help.
pub fn tunnel(map: &Map, who: Traveller, from: Tile, to: Tile, walls: bool) -> Option<Tile> {
    let mut dream = map.clone();
    for cell in &mut dream.cells {
        // A latch makes a tile dear for one who breaks doors: just what earth shall be here.
        match cell.ground {
            Ground::Earth => (cell.ground, cell.latch) = (Ground::Path, Latch::Locked),
            Ground::Wall if walls => (cell.ground, cell.latch) = (Ground::Water, Latch::Locked),
            _ => {}
        }
    }
    let who = Traveller { breaks: true, ..who };
    let way = search(&dream, who, from, 100_000, |t| t.far(to), |t, _| t == to)?;
    let solid = |t: Tile| !map[t].ground.open();
    way.tiles.windows(2).find_map(|step| {
        let (a, b) = (step[0], step[1]);
        let corners = [Tile::new(a.x, b.y), Tile::new(b.x, a.y)];
        // A step across needs one of its corners first, or nobody could stand beside the tile.
        if !a.touches(b) && corners.iter().all(|t| solid(*t)) { Some(corners[0]) } else { Some(b).filter(|t| solid(*t)) }
    })
}

/// Points of a way that touches none of the known traps, the first one last; empty when there is none.
pub fn round_traps(map: &Map, who: Traveller, from: Tile, to: Tile, traps: &[Tile]) -> Vec<Tile> {
    let mut dream = map.clone();
    for t in traps.iter().filter(|t| **t != from && **t != to) {
        dream[*t].ground = Ground::Rock;
    }
    let Some(way) = search(&dream, who, from, 100_000, |t| t.far(to), |t, _| t == to) else { return Vec::new() };
    let mut points: Vec<Tile> = way.tiles.iter().skip(3).step_by(3).copied().collect();
    points.reverse();
    points
}

/// The world as they think it is: what nobody has seen is solid, doors and traps are dear, and what they remember as open is open.
pub fn dream(map: &Map, known: &[Rumour]) -> Map {
    let mut dream = map.clone();
    for (cell, rumour) in dream.cells.iter_mut().zip(known) {
        let ground = if cell.ground.open() { cell.ground } else { Ground::Path };
        (cell.ground, cell.latch) = match rumour {
            Rumour::Unknown | Rumour::Solid => (Ground::Rock, Latch::None),
            Rumour::Door | Rumour::Trap(_) => (ground, Latch::Locked),
            Rumour::Floor | Rumour::Room(_) => (ground, Latch::None),
        };
    }
    dream
}
/// The first tile to dig on a way that uses no door at all; `None` when that is too much work.
pub fn past_doors(map: &Map, who: Traveller, from: Tile, to: Tile) -> Option<Tile> {
    let mut shut = map.clone();
    for cell in shut.cells.iter_mut().filter(|c| c.latch != Latch::None) {
        (cell.ground, cell.latch) = (Ground::Rock, Latch::None);
    }
    tunnel(&shut, who, from, to, true).filter(|t| from.far(*t) < 200)
}

/// Goes to a solid tile and works on it. False when it is open or can't be reached.
pub fn work(w: &mut World, rules: &Rules, id: CreatureId, at: Tile, out: &mut Vec<Event>) -> bool {
    let ground = w.map[at].ground;
    let Some(c) = w.creatures.get_mut(id) else { return false };
    let tunnels = rules.kind(c.kind).has(Trick::Tunnels);
    let points = match ground {
        Ground::Earth if tunnels => DIG,
        Ground::Earth => SCRAPE,
        Ground::Wall if tunnels => BLAST,
        _ => return false,
    };
    if c.walk.state == Going::NoWay && c.walk.goal == Some(Goal::Beside(at)) {
        c.halt();
        return false;
    }
    c.go(Goal::Beside(at));
    let here = c.walk.at;
    if here.tile().touches(at) && near(here.tile(), at, 1) {
        let to = at.middle();
        c.walk.look = Pos { x: to.x - here.x, y: to.y - here.y };
        c.does(Act::Dig, w.tick);
        w.asks.land.push(LandAsk::Dig { at, by: HEROES, points: points * crate::THINK as u16 });
        out.push(Event::Stroke { at, act: Act::Dig, who: id });
    } else {
        c.does(Act::Go, w.tick);
    }
    true
}
