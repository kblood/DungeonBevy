//! Maps, levels, triggers, winning and losing, and saves.
//!
//! Owner: lane `level`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

mod arena;
mod bones;
mod cellar;
mod company;
mod corners;
mod fall;
mod meadow;
mod neighbours;
mod paint;
mod save;
mod showcase;
mod siege;
mod story;
#[cfg(test)]
mod tests;
mod whisper;

pub use company::{Chair, GOAL, Land, Setup, lands, start_company};
pub use fall::let_go;
pub use save::{load, save};
pub use story::step;

use ug_contract::*;

/// One line of the choice in the menu. Name and description are texts with the keys `level.<key>` and `level.<key>.about`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub key: &'static str,
    /// Has a computer keeper.
    pub rival: bool,
    /// Place in the campaign, from 1; 0 for those outside it, which are open to everybody at once.
    pub chapter: u8,
}
const LEVELS: [Level; 8] = [
    Level { key: "cellar", rival: false, chapter: 1 },
    Level { key: "meadow", rival: false, chapter: 2 },
    Level { key: "whisper", rival: false, chapter: 3 },
    Level { key: "bones", rival: false, chapter: 4 },
    Level { key: "neighbours", rival: true, chapter: 5 },
    Level { key: "siege", rival: false, chapter: 6 },
    Level { key: "arena", rival: false, chapter: 0 },
    Level { key: "showcase", rival: false, chapter: 0 },
];
pub fn levels() -> Vec<Level> {
    LEVELS.to_vec()
}

/// The level that a win in this one opens.
pub fn next_chapter(key: &str) -> Option<&'static str> {
    let now = LEVELS.iter().find(|l| l.key == key && l.chapter > 0)?.chapter;
    LEVELS.iter().find(|l| l.chapter == now + 1).map(|l| l.key)
}
/// What [`start`] needs to play this level this way: `siege`, `siege:hard`.
pub fn key_with(level: &str, difficulty: Difficulty) -> String {
    match difficulty {
        Difficulty::Easy => format!("{level}:easy"),
        Difficulty::Normal => level.to_owned(),
        Difficulty::Hard => format!("{level}:hard"),
    }
}
/// For "once more": the level and difficulty this game was started with.
pub fn key_of(w: &World) -> String {
    key_with(&w.story.level, w.story.difficulty)
}

/// A new game. An unknown key gives the first level; `:easy` or `:hard` behind the key makes it so.
pub fn start(level: &str, seed: u64, rules: &Rules) -> World {
    let (level, how) = level.split_once(':').unwrap_or((level, ""));
    let difficulty = match how {
        "easy" => Difficulty::Easy,
        "hard" => Difficulty::Hard,
        _ => Difficulty::Normal,
    };
    start_with(level, seed, difficulty, rules)
}

/// How long the town takes, in hundredths, how many come, and how much gold a player alone begins with.
fn heroes_of(difficulty: Difficulty) -> (u32, u16, i32) {
    match difficulty {
        Difficulty::Easy => (125, 65, 1000),
        Difficulty::Normal => (100, 100, 0),
        Difficulty::Hard => (85, 135, -700),
    }
}
/// The rules with the town's waits made so many hundredths as long.
fn timed(rules: &Rules, time: u32) -> Rules {
    let mut rules = rules.clone();
    for ticks in [&mut rules.base.first_wave, &mut rules.base.waves] {
        *ticks = *ticks * time / 100;
    }
    rules
}

pub fn start_with(level: &str, seed: u64, difficulty: Difficulty, rules: &Rules) -> World {
    let (time, force, gold) = heroes_of(difficulty);
    let rules = &timed(rules, time);
    let level = LEVELS.into_iter().find(|l| l.key == level).unwrap_or(LEVELS[0]);
    let mut w = match level.key {
        "cellar" => cellar::make(seed, rules),
        "whisper" => whisper::make(seed, rules),
        "bones" => bones::make(seed, rules),
        "siege" => siege::make(seed, rules),
        "neighbours" => neighbours::make(seed, rules),
        "arena" => arena::make(seed, rules),
        "showcase" => showcase::make(seed, rules),
        _ => meadow::make(seed, rules),
    };
    w.story.level = level.key.into();
    w.story.difficulty = difficulty;
    w.town.force = force;
    if difficulty == Difficulty::Easy {
        w.town.cast.iter_mut().flatten().for_each(|(_, level)| *level = story::milder(*level));
    }
    if w.town.between == 0 {
        w.town.between = rules.base.waves;
    }
    let stock = &mut w.keeper(Keeper(0)).stock;
    stock.gold = stock.gold.saturating_add_signed(gold);
    // The neighbour is as good a keeper as the heroes are heroes.
    for k in w.keepers.iter_mut() {
        if let Some(mind) = &mut k.computer {
            match difficulty {
                Difficulty::Easy => (mind.skill, k.stock.gold) = (0, k.stock.gold / 2),
                Difficulty::Normal => {}
                Difficulty::Hard => mind.skill = (mind.skill * 3).min(1000),
            }
        }
    }
    paint::furnish(&mut w);
    w.story.flags = vec![0; usize::from(FLAG_FREE) + 8];
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    w.links.closed();
    w.links.refresh(&w.map);
    w
}

/// Where the camera should look first: the fight in the arena, else the player's Ember.
pub fn focus(w: &World) -> Tile {
    focus_of(w, Keeper(0))
}
/// The same for any of those who play together.
pub fn focus_of(w: &World, keeper: Keeper) -> Tile {
    let core = || w.keepers.get(usize::from(keeper.0)).and_then(|_| w.core(keeper));
    if w.story.level == "arena" { arena::MIDDLE } else { core().unwrap_or(Tile::new(w.map.w / 2, w.map.h / 2)) }
}
