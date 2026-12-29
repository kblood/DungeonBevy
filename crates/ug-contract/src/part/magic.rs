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
    /// The hands and eyes of the second person and on; those above are the first one's. Empty in a dungeon with one person.
    /// Ask [`Magic::hand_of`], [`Magic::eyes_of`] and the like instead of the fields wherever it is not certain whose are meant.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub more: Vec<Grip>,
}
/// What one person of a dungeon holds and looks through; the fields are those of [`Magic`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grip {
    pub hand: Vec<CreatureId>,
    pub hand_gold: u32,
    pub eyes: Option<CreatureId>,
    pub steer: Steer,
    pub falling: Vec<Falling>,
    pub held: Vec<(CreatureId, u32)>,
    pub struck_at: u32,
    pub tapped: bool,
}
impl Magic {
    /// Puts this person's grip where the first one's is, or back again: do it, act as for the first person, do it once more.
    /// For person 0 nothing happens.
    pub fn swap(&mut self, person: u8) {
        let Some(nr) = usize::from(person.min(PERSONS - 1)).checked_sub(1) else { return };
        if self.more.len() <= nr {
            self.more.resize_with(nr + 1, Grip::default);
        }
        let grip = &mut self.more[nr];
        std::mem::swap(&mut self.hand, &mut grip.hand);
        std::mem::swap(&mut self.hand_gold, &mut grip.hand_gold);
        std::mem::swap(&mut self.eyes, &mut grip.eyes);
        std::mem::swap(&mut self.steer, &mut grip.steer);
        std::mem::swap(&mut self.falling, &mut grip.falling);
        std::mem::swap(&mut self.held, &mut grip.held);
        std::mem::swap(&mut self.struck_at, &mut grip.struck_at);
        std::mem::swap(&mut self.tapped, &mut grip.tapped);
    }
    /// How many people have a grip here: 1, or more once a second one has given an order.
    pub fn persons(&self) -> u8 {
        1 + self.more.len().min(usize::from(PERSONS) - 1) as u8
    }
    pub fn hand_of(&self, person: u8) -> &[CreatureId] {
        match usize::from(person).checked_sub(1) {
            None => &self.hand,
            Some(nr) => self.more.get(nr).map_or(&[], |g| &g.hand),
        }
    }
    pub fn gold_of(&self, person: u8) -> u32 {
        match usize::from(person).checked_sub(1) {
            None => self.hand_gold,
            Some(nr) => self.more.get(nr).map_or(0, |g| g.hand_gold),
        }
    }
    pub fn eyes_of(&self, person: u8) -> Option<CreatureId> {
        match usize::from(person).checked_sub(1) {
            None => self.eyes,
            Some(nr) => self.more.get(nr)?.eyes,
        }
    }
    pub fn steer_of(&self, person: u8) -> Steer {
        match usize::from(person).checked_sub(1) {
            None => self.steer,
            Some(nr) => self.more.get(nr).map_or(Steer::default(), |g| g.steer),
        }
    }
    pub fn falling_of(&self, person: u8) -> &[Falling] {
        match usize::from(person).checked_sub(1) {
            None => &self.falling,
            Some(nr) => self.more.get(nr).map_or(&[], |g| &g.falling),
        }
    }
    /// Whether somebody of this dungeon has it in the hand.
    pub fn holds(&self, id: CreatureId) -> bool {
        (0..self.persons()).any(|p| self.hand_of(p).contains(&id))
    }
    /// Who of this dungeon looks through this creature.
    pub fn looks(&self, id: CreatureId) -> Option<u8> {
        (0..self.persons()).find(|p| self.eyes_of(*p) == Some(id))
    }
    /// The gold in all hands of this dungeon.
    pub fn in_hands(&self) -> u32 {
        (0..self.persons()).map(|p| self.gold_of(p)).sum()
    }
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
