//! Beginning a game of several people. Owner: lane `people`.

use crate::{neighbours, story};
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

/// [`Setup::goal`] of a new table.
pub const GOAL: u16 = 8;

/// Who has which dungeon, as the players have agreed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// Key of a [`Land`]; an unknown one gives the first.
    pub land: String,
    pub seed: u64,
    pub difficulty: Difficulty,
    /// Whether heroes come.
    pub raids: bool,
    /// Where all chairs are on one side: that side wins once so many waves are beaten; 0: it goes on until all have fallen.
    /// Means nothing while there is another side to outlast.
    pub goal: u16,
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

/// The first world of a shared game. Every chair gets the same; the difficulty changes the heroes alone.
pub fn start_company(setup: &Setup, rules: &Rules) -> World {
    let land = LANDS.iter().find(|l| l.key == setup.land).unwrap_or(&LANDS[0]);
    let chairs: Vec<Chair> = (0..land.keepers).filter_map(|k| setup.chairs.iter().find(|c| c.keeper.0 == k).copied()).collect();
    let (time, force, _) = crate::heroes_of(setup.difficulty);
    let rules = &crate::timed(rules, time);

    let mut b = neighbours::land(setup.seed, rules);
    // Nothing for an empty chair: no gate that would be a second one for somebody else.
    for chair in &chairs {
        b.gate(neighbours::GATES[usize::from(chair.keeper.0)], chair.keeper);
    }
    for chair in &chairs {
        neighbours::dungeon(&mut b, chair.keeper, usize::from(chair.keeper.0));
    }
    let mut w = b.w;
    w.story.level = land.key.into();
    w.story.difficulty = setup.difficulty;
    w.story.flags = vec![0; usize::from(FLAG_FREE) + 8];
    w.town.next_wave = rules.base.first_wave;
    w.town.force = force;
    w.town.between = rules.base.waves;
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    hints(&mut w.story, rules, setup.raids);
    if !setup.raids {
        w.town.entrance = None;
    }

    // Whoever has no chair gets a number of his own: nobody is friends with him by chance.
    w.company.sides = (0..OWNERS as u8).map(|k| chairs.iter().find(|c| c.keeper.0 == k).map_or(100 + k, |c| c.side)).collect();
    w.company.tallies = vec![Tally::default(); OWNERS];
    // Friends see and pass each other's doors. The table is kept only when somebody has a friend, so other games keep their saves.
    let mates: Vec<Keepers> = (0..OWNERS as u8).map(|k| w.company.mates(Keeper(k))).collect();
    if mates.iter().any(|m| m.0.count_ones() > 1) {
        w.map.mates = mates;
    }
    w.company.goal = if setup.raids && chairs.iter().all(|c| c.side == chairs[0].side) { setup.goal } else { 0 };
    for chair in &chairs {
        w.keeper(chair.keeper).computer = chair.computer.map(|skill| Rival { skill, ..Rival::default() });
    }
    crate::paint::furnish(&mut w);
    w.links.closed();
    w.links.refresh(&w.map);
    w
}

/// What is said goes to everybody, so only what is true for each.
fn hints(story: &mut Story, rules: &Rules, raids: bool) {
    story::say(story, vec![When::After(secs(120)), story::not_yet(FLAG_GATE)], "hint.gate");
    if raids {
        story::say(story, vec![When::After(rules.base.first_wave.saturating_sub(secs(60)))], "hint.wave_soon");
        story::breach(story, rules.base.first_wave, &neighbours::breach_ways());
    }
}
