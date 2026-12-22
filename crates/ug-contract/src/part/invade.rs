//! Owner: lane `invade` (crate ug-invade). Hero parties and what the town on the surface knows of the dungeon.
use crate::*;
use serde::{Deserialize, Serialize};

/// In [`World::town`]. The hook of the game: a hero who gets out takes home a map.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Town {
    /// One for each tile of the map: what the town believes. The dungeon may have changed since.
    pub known: Vec<Rumour>,
    /// Tiles known in thousandths of the open tiles of the player: raids get smarter.
    pub knowledge: u16,
    /// Rises when parties vanish, up to 1000: raids get larger.
    pub bounty: u16,
    pub parties: Vec<Party>,
    /// Number of the next wave, its first tick, and where it comes in.
    pub wave: u16,
    pub next_wave: u32,
    pub entrance: Option<Tile>,
    pub escaped: u16,
    pub slain: u16,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rumour {
    #[default]
    Unknown,
    Solid,
    Floor,
    Room(RoomKind),
    Trap(TrapKind),
    Door,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Party {
    pub members: Vec<CreatureId>,
    pub leader: Option<CreatureId>,
    pub aim: Option<Tile>,
    pub mood: PartyMood,
    pub since: u32,
    /// Strength when it set out, see [`Rules::strength`].
    pub strength: u32,
    pub wave: u16,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartyMood {
    #[default]
    Gather,
    March,
    Fight,
    Regroup,
    /// Home, with the map.
    Retreat,
}
/// Part of a creature that is a hero.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Raider {
    /// Tiles it has seen and what was there: joins [`Town::known`] when it gets out, is lost when it dies.
    pub seen: Vec<(Tile, Rumour)>,
    pub gold: u16,
    pub going_home: bool,
    pub think_at: u32,
}
