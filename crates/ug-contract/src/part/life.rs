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

    // ---- the rest is only for ug-life itself
    /// Where the plan takes it, and whether it has arrived.
    pub place: Option<Tile>,
    pub there: bool,
    /// The plan is done then; counts from the arrival.
    pub until: u32,
    /// The meal it has chosen; nobody else takes it.
    pub meal: Option<ThingId>,
    /// The plan before this one: a change is pleasant.
    pub last: Plan,
    /// Plans that came to nothing lately, not again before then.
    pub barred: Vec<(Plan, u32)>,
    /// The hand let go of it and it has not looked yet where it is.
    pub dropped: bool,
    /// Room the hand asked for.
    pub asked_room: Option<RoomId>,
    /// Has won, and cheers if it gets to it before then.
    pub joy: u32,
    /// Furious since then; 0 for not.
    pub angry_since: u32,
    /// What it is up to on its own account, see [`Plan::Whim`], and with whom.
    #[serde(default)]
    pub whim: Option<Whim>,
    #[serde(default)]
    pub whom: Option<CreatureId>,
    /// The latest one of any kind, also of heroes and fighters, and when: the card tells of it. [`World::whim`] writes it.
    #[serde(default)]
    pub last_whim: Option<(Whim, u32)>,
    /// Has told its keeper that it is about to go.
    #[serde(default)]
    pub warned_at: u32,
    /// The level a master is to take it to; the hand has asked for it. 0 for no lessons.
    #[serde(default)]
    pub lessons: u8,
    /// Last tick the hand dropped it at the gate of a full dungeon: the next time it goes for good.
    #[serde(default)]
    pub shown_out: u32,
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
    /// Something nobody asked for: see [`Whim`].
    Whim,
}
/// What gives them character. Each begins with an [`Event::Whim`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Whim {
    // ---- at home (ug-life)
    /// Two that can't stand each other.
    Quarrel,
    /// The best blow, in the yard, for whoever looks.
    ShowOff,
    /// Looks on and claps.
    Applaud,
    /// Tells a story by the Ember; the others listen.
    Tale,
    Listen,
    /// Trots after its favourite.
    Follow,
    /// Takes a little out of the vault and hides it.
    Pinch,
    /// Has caught one at it.
    Catch,
    /// Workers, when a boneguard rises.
    CheerBones,
    /// To the Ember, stamping: soon it will leave.
    Warn,
    /// Runs to where enemies are.
    Answer,
    // ---- in a fight (ug-fight)
    /// Its friend is down, or it is badly hurt and brave.
    Rage,
    /// Too many of them.
    Panic,
    /// Takes on whoever beats a hurt friend.
    Protect,
    /// The way is full of friends: another way round.
    Flank,
    // ---- heroes (ug-invade)
    /// Has seen enough and runs home to tell.
    Scout,
    /// Drags a fallen friend out.
    Rescue,
    /// Knows of the trap.
    AvoidTrap,
    /// The map of the town was wrong.
    Astray,
    /// Through the wall beside a door.
    DigPast,
    Retreat,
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
    Quarrelled,
    /// Good company.
    Company,
}
