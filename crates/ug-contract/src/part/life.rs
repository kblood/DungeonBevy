//! Owner: lane `life` (crate ug-life). Needs, moods and plans of a dungeon creature.
use crate::*;
use serde::{Deserialize, Serialize};

/// Needs go from 0 (none) to 1000.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Life {
    pub plan: Plan,
    /// Thinks again then; ticks are spread by id, so that not all think at once.
    pub think_at: u32,
    pub plan_since: u32,
    pub hunger: u16,
    pub tired: u16,
    pub bored: u16,
    /// 0 furious, 600 content, 1000 proud.
    pub mood: u16,
    /// Why, for the player: reason, amount, until which tick. At most 8.
    pub reasons: Vec<(Reason, i16, u32)>,
    /// Experience towards the next level, see [`BaseRow::xp`].
    pub xp: u32,
    /// Its bed in a den.
    pub bed: Option<Tile>,
    /// Wages not yet paid. `ug-rooms` adds to it on payday and pays it.
    pub owed: u32,
    /// Payday it missed in a row.
    pub missed: u8,
    /// What the hand asked for, and until when.
    pub asked: Option<(Plan, u32)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Plan {
    #[default]
    Idle,
    FindBed,
    Sleep,
    Eat,
    FetchPay,
    Train,
    Study,
    Craft,
    Guard,
    Pray,
    Bathe,
    Wander,
    Rally,
    /// To the gate and away.
    Leave,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Reason {
    Paid,
    Unpaid,
    Gift,
    LikedRoom,
    WonFight,
    NoBed,
    Hungry,
    Scolded,
    HeldLong,
    BadNeighbour,
    Bored,
    LostFriend,
    Possessed,
}
