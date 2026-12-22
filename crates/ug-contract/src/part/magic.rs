//! Owner: lane `magic` (crate ug-magic). Mana, spells, the hand, the rally flag and looking through a creature's eyes.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Magic {
    /// Tenths.
    pub mana: u32,
    /// The last picked up last.
    pub hand: Vec<CreatureId>,
    pub hand_gold: u32,
    /// Where all fighters shall gather.
    pub flag: Option<Tile>,
    /// The creature the player looks through.
    pub eyes: Option<CreatureId>,
    /// Last [`Order::Steer`].
    pub steer: Steer,
    /// Spell to the tick it can be cast again.
    pub ready: BTreeMap<SpellKind, u32>,
    /// Let go of, but not on the floor yet. Their driver is still [`crate::Driver::Hand`], and `walk.at` is where they will land.
    pub falling: Vec<Falling>,
    /// Those in `hand`, and the tick at which each complains next.
    pub held: Vec<(CreatureId, u32)>,
    /// Tick of the last [`Steer`] that wanted a blow, and whether it was only a tap: then the wish ends with that tick.
    pub struck_at: u32,
    pub tapped: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Falling {
    pub who: CreatureId,
    /// Tick at which it touches the floor; it was let go [`Falling::TIME`] before.
    pub lands: u32,
}
impl Falling {
    /// Ticks from the hand to the floor.
    pub const TIME: u32 = 12;
}
/// Directions of length 0 to 1024 in map axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Steer {
    pub go: (i16, i16),
    pub look: (i16, i16),
    /// Attack wanted now.
    pub strike: Option<Slot>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpellKind {
    /// A new worker beside the core; costs gold, not mana.
    CallWorker,
    /// Look through a creature's eyes.
    Possess,
    /// Shows an area of the map for good.
    Reveal,
    Mend,
    Hurry,
    Ward,
    /// Lightning on one enemy.
    Spark,
    /// Fire over an area.
    Firestorm,
    Frost,
    /// Dug floor becomes earth again.
    CaveIn,
    /// Enemies in the area run.
    Dread,
}
impl SpellKind {
    pub const ALL: [SpellKind; 11] = [
        SpellKind::CallWorker,
        SpellKind::Possess,
        SpellKind::Mend,
        SpellKind::Reveal,
        SpellKind::Spark,
        SpellKind::Hurry,
        SpellKind::Ward,
        SpellKind::Frost,
        SpellKind::Dread,
        SpellKind::Firestorm,
        SpellKind::CaveIn,
    ];
}
