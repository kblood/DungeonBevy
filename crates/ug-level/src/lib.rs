//! Maps, levels, triggers, winning and losing, and saves.
//!
//! Owner: lane `level`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod arena;
mod meadow;
mod neighbours;
mod paint;
mod save;
mod showcase;
mod story;
#[cfg(test)]
mod tests;

pub use save::{load, save};
pub use story::step;

use ug_contract::*;

/// One line of the choice in the menu. Name and description are texts with the keys `level.<key>` and `level.<key>.about`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub key: &'static str,
    /// Has a computer keeper.
    pub rival: bool,
}
const LEVELS: [Level; 4] = [
    Level { key: "meadow", rival: false },
    Level { key: "neighbours", rival: true },
    Level { key: "arena", rival: false },
    Level { key: "showcase", rival: false },
];
pub fn levels() -> Vec<Level> {
    LEVELS.to_vec()
}

/// A new game. An unknown key gives the first level.
pub fn start(level: &str, seed: u64, rules: &Rules) -> World {
    let level = LEVELS.into_iter().find(|l| l.key == level).unwrap_or(LEVELS[0]);
    let mut w = match level.key {
        "neighbours" => neighbours::make(seed, rules),
        "arena" => arena::make(seed, rules),
        "showcase" => showcase::make(seed, rules),
        _ => meadow::make(seed, rules),
    };
    w.story.level = level.key.into();
    w.story.flags = vec![0; usize::from(FLAG_FREE)];
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    w.links.closed();
    w.links.refresh(&w.map);
    w
}

/// Where the camera should look first: the fight in the arena, else the player's Ember.
pub fn focus(w: &World) -> Tile {
    if w.story.level == "arena" { arena::MIDDLE } else { w.core(Keeper(0)).unwrap_or(Tile::new(w.map.w / 2, w.map.h / 2)) }
}
