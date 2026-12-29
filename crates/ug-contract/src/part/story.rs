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
    /// Every wave of heroes that has come so far, the first one first.
    #[serde(default)]
    pub waves: Vec<WaveNote>,
    /// [`Town::wave`] when last looked at.
    #[serde(default)]
    pub town_wave: u16,
    #[serde(default)]
    pub difficulty: Difficulty,
    /// Raids the level has called by name, the newest last.
    #[serde(default)]
    pub raids: Vec<Raid>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}
impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
}
/// A raid with a captain: it is over when he lies, and not won when he gets home.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Raid {
    /// Number of the wave it comes as.
    pub wave: u16,
    pub captain: KindId,
    pub who: Option<CreatureId>,
    pub end: RaidEnd,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RaidEnd {
    #[default]
    Coming,
    Beaten,
    Home,
}
/// Flags that `ug-level` keeps up to date by itself; levels use numbers from [`FLAG_FREE`] on for their own.
pub const FLAG_WAVES_BEATEN: u8 = 0;
pub const FLAG_WAVES_COME: u8 = 1;
/// Tiles keeper 0 has dug.
pub const FLAG_DUG: u8 = 2;
/// Captives keeper 0 has or has had.
pub const FLAG_CAPTIVES: u8 = 3;
/// Heroes who got out with a map.
pub const FLAG_ESCAPED: u8 = 4;
/// Hundredths of its health the core of keeper 0 has lost.
pub const FLAG_CORE_HURT: u8 = 5;
/// 1 while keeper 0 owns a gate.
pub const FLAG_GATE: u8 = 6;
/// And the next three: set when keeper 0 picks up a find, in the order of [`FindKind`].
pub const FLAG_FIND: u8 = 8;
/// Set when keeper 0 wakes one of those who sleep in caves (creatures of [`NOBODY`]).
pub const FLAG_WOKEN: u8 = 12;
/// Boneguards of keeper 0 there are now, and captives he has talked round.
pub const FLAG_BONES: u8 = 13;
pub const FLAG_TURNED: u8 = 14;
/// 1 while the town knows where the core of keeper 0 is.
pub const FLAG_EMBER_KNOWN: u8 = 15;
/// 1 when the captain of the last raid a level has called lies beaten, and when he got home.
pub const FLAG_RAID_BEATEN: u8 = 16;
pub const FLAG_RAID_HOME: u8 = 17;
pub const FLAG_FREE: u8 = 24;

/// Who came with a wave, to know when it is beaten.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WaveNote {
    pub came: u32,
    pub members: Vec<CreatureId>,
    pub beaten: bool,
}
/// Counted from events by `ug-sim` for keeper 0.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    /// So many ticks since the start.
    After(u32),
    Room {
        keeper: Keeper,
        kind: RoomKind,
        tiles: u16,
    },
    /// Workers and captives don't count.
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
    /// The flag is still smaller than this: for hints to those who have not done it yet.
    FlagBelow {
        nr: u8,
        limit: i32,
    },
    /// The town has this tile on its map as something open.
    Known(Tile),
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
    /// Makes ground another. Open ground never closes over somebody's floor, and a fortified wall is left alone.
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
    /// The next wave is this one, after so many ticks, and the first named leads it.
    Raid {
        who: Vec<(String, u8)>,
        after: u32,
    },
    /// Shows keeper 0 a part of the land.
    Show {
        at: Tile,
        radius: u8,
    },
}
