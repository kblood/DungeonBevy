//! Beginning a game of several people. Owner: lane `people`.

use crate::neighbours;
use serde::{Deserialize, Serialize};
use ug_contract::*;

/// A map made for several people. Name and description are texts with the keys `level.<key>` and `level.<key>.about`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Land {
    pub key: &'static str,
    /// How many dungeons there are; keepers 0 to `keepers` - 1.
    pub keepers: u8,
}
const LANDS: [Land; 1] = [Land { key: "duel", keepers: 2 }];
pub fn lands() -> &'static [Land] {
    &LANDS
}

/// Who has which dungeon, as the players have agreed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// Key of a [`Land`]; an unknown one gives the first.
    pub land: String,
    pub seed: u64,
    pub difficulty: Difficulty,
    /// Whether heroes come.
    pub raids: bool,
    pub chairs: Vec<Chair>,
}
/// One dungeon. Dungeons without a chair stay empty: no Ember, `plays` false.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chair {
    pub keeper: Keeper,
    /// Equal numbers are friends.
    pub side: u8,
    /// The computer plays it, with this skill (0 to 1000).
    pub computer: Option<u16>,
}

/// The first world of a shared game.
pub fn start_company(setup: &Setup, rules: &Rules) -> World {
    // Only until the lane has done its work: the neighbours without their story.
    let mut w = neighbours::make(setup.seed, rules);
    w.story = Story::default();
    w.story.level = "duel".into();
    w.story.difficulty = setup.difficulty;
    w.story.flags = vec![0; usize::from(FLAG_FREE) + 8];
    crate::paint::furnish(&mut w);
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    w.town.force = 100;
    w.town.between = rules.base.waves;
    if !setup.raids {
        w.town.entrance = None;
    }
    w.company.sides = (0..OWNERS as u8).map(|k| setup.chairs.iter().find(|c| c.keeper.0 == k).map_or(100 + k, |c| c.side)).collect();
    w.company.tallies = vec![Tally::default(); OWNERS];
    for chair in &setup.chairs {
        if let Some(state) = w.keepers.get_mut(usize::from(chair.keeper.0)) {
            state.computer = chair.computer.map(|skill| Rival { skill, ..Rival::default() });
        }
    }
    w.links.closed();
    w.links.refresh(&w.map);
    w
}
