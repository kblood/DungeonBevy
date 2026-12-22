//! Research, the forge, doors and traps.
//!
//! Owner: lane `craft`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod doors;
mod forge;
mod place;
mod study;
#[cfg(test)]
mod tests;
mod traps;

pub use place::can_place;
pub use study::menu;

use ug_contract::*;

/// Orders Place, Remove, Lock and Study; work at desks and anvils; blueprints that are finished; traps that spring.
pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    place::orders(w, rules, out);
    if w.tick.is_multiple_of(WORK_EVERY) {
        let (study, forge) = labour(w, rules);
        study::step(w, rules, &study, out);
        forge::step(w, rules, &forge);
    }
    place::finish(w, rules, out);
    if w.tick.is_multiple_of(HZ) {
        doors::upkeep(w, rules, out);
    }
    traps::step(w, rules, out);
}

/// Whether this door or trap may be placed there now. For the preview, too.
pub fn fits(w: &World, rules: &Rules, by: Keeper, what: Device, at: Tile) -> Result<(), Why> {
    can_place(w, rules, by, what, at)
}

/// Desks and anvils are looked at so often, in ticks.
const WORK_EVERY: u32 = 5;
/// Rests are counted in these parts of a point: hundredths of a point, for each tick of a second.
const PARTS: u32 = 100 * HZ;
/// Hundredths of speed for one who works in the room it likes best, and for one scolded lately.
const LIKES_IT: u32 = 125;
const SCOLDED: u32 = 130;

/// Hundredths of a point a second.
type Labour = [u32; OWNERS];

/// How fast each keeper's creatures study and craft at this moment.
fn labour(w: &World, rules: &Rules) -> (Labour, Labour) {
    let (mut study, mut forge) = ([0; OWNERS], [0; OWNERS]);
    for (_, c) in w.creatures.iter() {
        let (at_desk, sum) = match c.act {
            Act::Study => (true, &mut study),
            Act::Craft => (false, &mut forge),
            _ => continue,
        };
        let here = c.tile();
        let Some((_, room)) = w.room_at(here).filter(|_| c.about()) else { continue };
        let place = if at_desk { RoomKind::Study } else { RoomKind::Forge };
        if room.kind != place || room.owner != c.keeper || room.spots.binary_search(&here).is_err() {
            continue;
        }
        let kind = rules.kind(c.kind);
        let mut pace = u32::from(if at_desk { kind.study } else { kind.craft });
        pace = pace * u32::from(room.worth) / 1024 * (90 + 10 * u32::from(c.level)) / 100;
        if !at_desk && kind.has(Trick::Tinkers) {
            pace *= 2;
        }
        if kind.likes == Some(place) {
            pace = pace * LIKES_IT / 100;
        }
        if c.body.has(Status::Scolded) {
            pace = pace * SCOLDED / 100;
        }
        sum[usize::from(c.keeper.0)] += pace;
    }
    (study, forge)
}

/// Adds work to a rest and takes the whole points out of it.
fn points(rest: &mut u32, pace: u32) -> u32 {
    *rest += pace * WORK_EVERY;
    let whole = *rest / PARTS;
    *rest %= PARTS;
    whole
}

/// The keepers 0 to 3 that play.
fn players(w: &World) -> impl Iterator<Item = Keeper> + use<> {
    let plays: [bool; 4] = std::array::from_fn(|i| w.keepers.get(i).is_some_and(|k| k.plays));
    (0..4).filter(move |i| plays[usize::from(*i)]).map(Keeper)
}
