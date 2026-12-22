//! Owner: lane `level` (crate ug-level). Triggers of a level.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Story {
    /// Key of the level, see `ug_level::levels`.
    pub level: String,
    pub rows: Vec<Trigger>,
    pub flags: Vec<i32>,
    /// Shown by the HUD: key of the text and whether it is reached.
    pub tasks: Vec<(String, bool)>,
    /// For the result page.
    pub tally: Tally,
}
/// Counted from events by `ug-sim` for keeper 0.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub dug: u32,
    pub gold: u32,
    pub came: u32,
    pub lost: u32,
    pub slain: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trigger {
    pub when: Vec<When>,
    pub then: Vec<Then>,
    /// 0 for once, else ticks until it may happen again.
    pub again: u32,
    pub done_at: Option<u32>,
}
/// All of a trigger's conditions must hold.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum When {
    After(u32),
    Room {
        keeper: Keeper,
        kind: RoomKind,
        tiles: u16,
    },
    Creatures {
        keeper: Keeper,
        at_least: u16,
    },
    Gold {
        keeper: Keeper,
        at_least: u32,
    },
    CoreLost(Keeper),
    NoneLeft(Keeper),
    /// Waves of heroes beaten.
    Waves(u16),
    Flag {
        nr: u8,
        at_least: i32,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Then {
    /// Creatures come out at a tile: ids of the roster and levels.
    Bring {
        keeper: Keeper,
        at: Tile,
        who: Vec<(String, u8)>,
    },
    /// Key of a text.
    Say(String),
    Teach {
        keeper: Keeper,
        what: Goods,
    },
    Give {
        keeper: Keeper,
        gold: u32,
    },
    SetFlag {
        nr: u8,
        to: i32,
    },
    Turn {
        at: Tile,
        ground: Ground,
        owner: Keeper,
    },
    Task {
        nr: u8,
        done: bool,
    },
    Win(Keeper),
}
