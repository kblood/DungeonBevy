//! In: orders of players, computer keepers and replays. Between systems: asks. Out: events for view, sound and HUD.

use crate::*;
use serde::{Deserialize, Serialize};

/// All a keeper can do, whether a person, a script or the computer. Whoever answers an order checks it and may say
/// [`Event::Refused`]; an order never panics, whatever is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    // ---- ug-land
    /// To dig or not, a rectangle.
    Mark {
        from: Tile,
        to: Tile,
        on: bool,
    },
    // ---- ug-rooms
    Build {
        room: RoomKind,
        from: Tile,
        to: Tile,
    },
    /// Rooms in the rectangle, for half the price.
    Sell {
        from: Tile,
        to: Tile,
    },
    /// Kinds that shall not come through the gate.
    Refuse {
        kind: KindId,
        on: bool,
    },
    // ---- ug-craft
    /// Puts a blueprint there and pays for it.
    Place {
        what: Device,
        at: Tile,
    },
    /// Takes a blueprint (all the money back), door or trap (half) away.
    Remove {
        at: Tile,
    },
    Lock {
        door: Tile,
        on: bool,
    },
    Study {
        what: Goods,
    },
    // ---- ug-cells
    /// What shall become of one captive.
    Judge {
        captive: CreatureId,
        fate: Fate,
    },
    /// What shall become of those who come from now on.
    CellRule {
        fate: Fate,
    },
    // ---- ug-magic
    PickUp {
        creature: CreatureId,
    },
    PickGold {
        thing: ThingId,
    },
    /// The last one picked up, or all.
    Drop {
        at: Tile,
        all: bool,
    },
    /// A shake of the lantern: faster work, worse mood, wakes sleepers.
    Scold {
        creature: CreatureId,
    },
    Cast {
        spell: SpellKind,
        at: Tile,
        whom: Option<CreatureId>,
    },
    /// Where all fighters shall gather; `None` ends it.
    Flag {
        at: Option<Tile>,
    },
    /// Out of the creature's eyes.
    Release,
    /// While possessing, sent when it changes.
    Steer(Steer),
    // ---- ug-level
    GiveUp,
    /// The computer looks after this dungeon from now on, or its person is back. Only the host of a shared game sends it.
    Computer {
        on: bool,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    /// Carried out in this tick.
    pub tick: u32,
    pub by: Keeper,
    /// Which of the people of that dungeon, 0 to [`PERSONS`] - 1. Their hands and eyes are their own, all else is shared.
    #[serde(default, skip_serializing_if = "first")]
    pub person: u8,
    pub order: Order,
}
/// People in one dungeon, at most.
pub const PERSONS: u8 = 2;
/// In [`Event::Refused`]: nobody asked for it, all people of the dungeon hear of it.
pub const ANYBODY: u8 = u8::MAX;
fn first(person: &u8) -> bool {
    *person == 0
}

// ---- asks: from system to system. Vectors are emptied by the crate that answers, with `std::mem::take`. ------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Asks {
    /// Answered by `ug-land` at the end of the same tick.
    pub land: Vec<LandAsk>,
    /// Answered by `ug-fight`, all together, so that who strikes first in the list has no advantage.
    pub hurt: Vec<Hurt>,
    pub afflict: Vec<Afflict>,
    /// Answered by `ug-life`: makes the creature.
    pub arrive: Vec<Arrive>,
    pub mood: Vec<(CreatureId, Mood)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandAsk {
    /// Work on a solid tile; at [`Cell::hard`] 0 it becomes Path. For Earth and Wall.
    Dig {
        at: Tile,
        by: Keeper,
        points: u16,
    },
    /// Gold taken out of a seam; an empty Gold tile becomes Path. The asker has checked [`Cell::left`].
    Mined {
        at: Tile,
        by: Keeper,
        gold: u16,
    },
    Claim {
        at: Tile,
        by: Keeper,
        points: u16,
    },
    Fortify {
        at: Tile,
        by: Keeper,
        points: u16,
    },
    /// A door stands, is locked, or is gone.
    Latch {
        at: Tile,
        latch: Latch,
    },
    See {
        at: Tile,
        radius: u8,
        by: Keeper,
    },
    /// Scripts and spells.
    Turn {
        at: Tile,
        ground: Ground,
        owner: Keeper,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hurt {
    pub whom: Foe,
    /// Before armour. Below 0 heals.
    pub harm: i32,
    pub element: Element,
    pub by: Option<CreatureId>,
    pub from: Option<Source>,
    pub keeper: Keeper,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Afflict {
    pub whom: CreatureId,
    pub status: Status,
    pub ticks: u32,
    pub power: i32,
    pub by: Option<CreatureId>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arrive {
    pub kind: KindId,
    pub level: u8,
    pub keeper: Keeper,
    pub at: Tile,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mood {
    Scolded,
    Dropped,
    HeldLong,
    Gift(u16),
    WonFight,
    SawDeath,
    Paid,
    Unpaid,
    Possessed,
    /// Experience earned, by fighting or training.
    Learned(u16),
}

// ---- events: only for eyes and ears. The simulation never reads them (`ug-sim` counts some for the tally), and they are not saved. -

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Ground, owner, room, door, mark or sight of the tile is another now: draw it anew, with its neighbours.
    Tile(Tile),
    /// One stroke of a worker, for sound and dust.
    Stroke {
        at: Tile,
        act: Act,
        who: CreatureId,
    },
    Dug(Tile, Keeper),
    Claimed(Tile, Keeper),
    Built(RoomId, Keeper),
    Sold(Tile, Keeper),
    Came(CreatureId, Keeper),
    /// Walks out for good; still in the table during this event's tick only.
    Left(CreatureId, Keeper),
    LevelUp(CreatureId),
    /// A blow begins.
    Swing {
        who: CreatureId,
        slot: Slot,
    },
    /// The moment it lands (or a shot, cloud or spell takes effect): draw the effect here, whether it hits anybody or not.
    Strike {
        from: Source,
        who: Option<CreatureId>,
        at: Pos,
        aim: Pos,
    },
    /// A shot has left; follow the thing.
    Shot(ThingId),
    Hit {
        whom: Foe,
        harm: i32,
        element: Element,
        at: Pos,
    },
    Healed {
        whom: CreatureId,
        by: i32,
    },
    Missed(CreatureId),
    Afflicted(CreatureId, Status),
    Downed(CreatureId, Pos),
    Died {
        who: CreatureId,
        kind: KindId,
        keeper: Keeper,
        at: Pos,
    },
    /// A beaten enemy lies behind bars now.
    Jailed(CreatureId, Keeper),
    /// A captive starved in the cells: it falls to bones (no blood), and a boneguard comes at the same place if `rises`.
    Withered {
        who: CreatureId,
        kind: KindId,
        at: Pos,
        rises: bool,
    },
    /// Talked round in the parlour: it is this keeper's now.
    Turned(CreatureId, Keeper),
    /// Out of the cells of this keeper, and on its way home.
    BrokeOut(CreatureId, Keeper),
    Picked(Keeper, CreatureId),
    Dropped(Keeper, CreatureId, Pos),
    Scolded(CreatureId),
    TrapSprung(ThingId, TrapKind, Pos),
    DoorBroken(Tile),
    CoreHit(Keeper),
    CoreLost(Keeper),
    /// Paid, and still owed.
    Payday(Keeper, u32, u32),
    GoldBanked(Keeper, u16, Tile),
    Learned(Keeper, Goods),
    /// The keeper, and which of their people asked for it; [`ANYBODY`] when nobody did.
    Refused(Keeper, u8, Why),
    Alarm(Keeper, Tile, News),
    /// A hero got out: so many tiles of your dungeon are on the town's map now.
    Escaped(CreatureId, u16),
    WaveComes {
        wave: u16,
        at: Tile,
        size: u8,
    },
    /// Row in [`Story::rows`] whose `Say` shall be shown.
    Say(u16),
    Over {
        winner: Keeper,
    },
    /// It has had an idea of its own; with whom or against whom.
    Whim {
        who: CreatureId,
        what: Whim,
        whom: Option<CreatureId>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    NotYours,
    NoGold,
    NoMana,
    NotKnown,
    NotThere,
    HandFull,
    TooSoon,
}
/// The one who sends it keeps the same news for the same keeper apart by at least 30 seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum News {
    UnderAttack,
    CoreUnderAttack,
    NowhereForGold,
    GoldLow,
    NoBeds,
    NoFood,
    PaydaySoon,
    Unpaid,
    Angry,
    HeroesCome,
    WallBroken,
    CellsFull,
    BreakOut,
    /// As many as can live here: the gate sends nobody.
    GateFull,
    /// Dropped at the gate of a full dungeon: once more, and it goes.
    ShowOut,
    /// The dummies have taught somebody all they can.
    TrainedOut,
    /// A master begins to teach, and that costs.
    Lessons,
    NothingToLearn,
}
