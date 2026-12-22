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
    /// Last decisions with their score, for the debug view and the match program. At most 20.
    pub diary: Vec<(u32, String)>,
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
