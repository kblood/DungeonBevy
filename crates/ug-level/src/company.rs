//! Beginning a game of several people. Owner: lane `people`.

use crate::{corners, neighbours, story};
use serde::{Deserialize, Serialize};
use ug_contract::*;

/// A map made for several people. Name and description are texts with the keys `level.<key>` and `level.<key>.about`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Land {
    pub key: &'static str,
    /// How many dungeons there are; keepers 0 to `keepers` - 1.
    pub keepers: u8,
}
const LANDS: [Land; 2] = [Land { key: "duel", keepers: 2 }, Land { key: corners::KEY, keepers: 4 }];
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
    let mut timed = crate::timed(rules, time);
    // With fewer dungeons the waves come more seldom, so that each one meets as many as in the duel: with all chairs
    // the first one comes this much sooner.
    timed.base.first_wave = timed.base.first_wave * 2 / chairs.len().max(1) as u32;
    let rules = &timed;

    let mut b = if land.key == corners::KEY { corners::land(setup.seed, rules) } else { neighbours::land(setup.seed, rules) };
    // Nothing for an empty chair: no gate that would be a second one for somebody else.
    for chair in &chairs {
        if land.key == corners::KEY {
            corners::gates(&mut b, chair.keeper, chair.keeper);
        } else {
            b.gate(neighbours::GATES[usize::from(chair.keeper.0)], chair.keeper);
        }
    }
    for chair in &chairs {
        if land.key == corners::KEY {
            corners::dungeon(&mut b, chair.keeper);
        } else {
            neighbours::dungeon(&mut b, chair.keeper, usize::from(chair.keeper.0));
        }
    }
    let mut w = b.w;
    w.story.level = land.key.into();
    w.story.difficulty = setup.difficulty;
    w.story.flags = vec![0; usize::from(FLAG_FREE) + 8];
    w.town.next_wave = rules.base.first_wave;
    w.town.force = force;
    w.town.between = rules.base.waves;
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    let goal = if setup.raids && chairs.iter().all(|c| c.side == chairs[0].side) { setup.goal } else { 0 };
    hints(&mut w.story, rules, setup.raids, land.key, goal);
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
    w.company.goal = goal;
    for chair in &chairs {
        w.keeper(chair.keeper).computer = chair.computer.map(|skill| Rival { skill, ..Rival::default() });
    }
    crate::paint::furnish(&mut w);
    w.links.closed();
    w.links.refresh(&w.map);
    w
}

/// What is said goes to everybody, so only what is true for each. The waves of a goal are counted out to them.
fn hints(story: &mut Story, rules: &Rules, raids: bool, land: &str, goal: u16) {
    story::say(story, vec![When::After(secs(120)), story::not_yet(FLAG_GATE)], "hint.gate");
    if raids {
        story::say(story, vec![When::After(rules.base.first_wave.saturating_sub(secs(60)))], "hint.wave_soon");
        let breach = if land == corners::KEY { corners::breach_ways() } else { neighbours::breach_ways() };
        story::breach(story, rules.base.first_wave, &breach);
    }
    if goal > 0 {
        story::say(story, vec![story::flag(FLAG_WAVES_COME, i32::from(goal))], "hint.goal.last");
        let again = secs(240);
        story.rows.push(Trigger { when: vec![When::After(again)], then: vec![Then::Say("hint.goal.left".into())], again, done_at: None });
    }
}
