//! Owner: lane `rival` (crate ug-rival). The mind of a computer keeper.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rival {
    pub manner: Manner,
    /// 0 to 1000.
    pub skill: u16,
    pub think_at: u32,
    pub last_attack: u32,
    pub attacks_until: u32,
    /// Rooms being dug: kind, corners, since when.
    pub projects: Vec<(RoomKind, Tile, Tile, u32)>,
    /// First corners of the projects, how many tiles were still to be done at best, and since when.
    pub left: Vec<(Tile, u32, u32)>,
    /// Last decisions with their score, for the debug view and the match program. At most 20.
    pub diary: Vec<(u32, String)>,

    pub war: War,
    /// Strength of the enemy as far as it was seen, fading with time.
    pub foe: u32,
    /// Its own strength when the attack began.
    pub force: u32,
    /// Places where digging or building came to nothing, and until when to leave them alone.
    pub bad: Vec<(Tile, u32)>,
    /// Which place it looks for something at, and since when.
    pub scout: u8,
    pub scout_since: u32,
    /// When it noticed strangers on its land, and a fight; 0 for none.
    pub alarm_since: u32,
    pub fight_since: u32,
    /// Not before: a new site, a door or trap, a move of the flag, a spell.
    pub next_site: u32,
    pub next_device: u32,
    pub next_flag: u32,
    pub next_spell: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum War {
    #[default]
    Peace,
    /// Strangers are on its land.
    Defend,
    /// The fighters come together at home.
    Gather,
    /// The flag goes from hop to hop towards the enemy's Ember.
    March,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Manner {
    /// Vain and rich: vaults and traps.
    Miser,
    /// Hot-tempered: trains and attacks early.
    #[default]
    Smith,
    /// Three voices that vote: studies, takes prisoners.
    Committee,
}
