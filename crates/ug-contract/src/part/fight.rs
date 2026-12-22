//! Owner: lane `fight` (crate ug-fight). Health, status effects and blows. Others send [`Hurt`] and [`Afflict`].
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Body {
    pub health: i32,
    pub full: i32,
    pub effects: Vec<Affliction>,
    /// Tick of the last harm taken: the view flinches, needs and nerve look at it.
    pub hurt_at: u32,
    /// While [`Driver::Down`]: is gone then.
    pub dies_at: u32,
    /// Ticks it has lain where it recovers (its den, beside the core) while down.
    pub rests: u16,
    /// Has got up again by itself or become two already: once in a life.
    pub spent: bool,
}
impl Body {
    pub fn has(&self, status: Status) -> bool {
        self.effects.iter().any(|e| e.status == status)
    }
    /// Hundredths of the full health.
    pub fn share(&self) -> i32 {
        self.health.max(0) * 100 / self.full.max(1)
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Affliction {
    pub status: Status,
    pub until: u32,
    /// Slow, Haste: hundredths of speed. Poison, Burn, Heal: health each second. Shield: harm it still takes.
    pub power: i32,
    pub by: Option<CreatureId>,
}
/// The effects of art/forge.py (first thirteen) and some that only rules give.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Status {
    /// Walks and strikes slower.
    Slow,
    /// Can strike but not walk.
    Root,
    /// Can do nothing.
    Stun,
    /// Every second blow misses, sight is 1 tile.
    Blind,
    Poison,
    Burn,
    /// At once: dragged towards the attacker.
    Pull,
    /// At once with harm below 0, or for a while.
    Heal,
    /// At once: half of the harm heals the attacker.
    Drain,
    /// At once: thrown a tile away, not through walls.
    Push,
    Shield,
    /// Runs from the attacker.
    Fear,
    /// Harm x1.25, no fear.
    Rally,
    Haste,
    /// Nobody chooses it as a foe.
    Unseen,
    /// Under the floor or in the air: nothing can hit it.
    Away,
    /// Lately scolded: works faster, likes it less.
    Scolded,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fight {
    pub foe: Option<Foe>,
    /// The blow under way. The view plays the clip of `slot` from `began`; hits land at the ticks of [`AttackRow::hits`].
    pub blow: Option<Blow>,
    /// Next tick at which A, B and Special may be used.
    pub ready: [u32; 3],
    pub flees_until: u32,
    /// Next look for a foe.
    pub look_at: u32,
    /// Whoever hit it last, and when.
    pub hit_by: Option<(CreatureId, u32)>,
    /// Flies through the air or is thrown: `ug-fight` moves it, it does not walk meanwhile.
    pub thrown: Option<Thrown>,
    /// Not pushed or pulled, and not stunned, rooted or frightened again, before then.
    pub firm_until: u32,
    pub steady_until: u32,
    /// Since when it has this foe, and when it last could reach it: gives up a foe it can't get at.
    pub foe_since: u32,
    pub near_at: u32,
    pub shuns: Option<(Foe, u32)>,
    pub fled_at: u32,
    /// A step back or aside goes on until then; no other one before `step_at`.
    pub step_until: u32,
    pub step_at: u32,
    /// Breath between two blows.
    pub pause_until: u32,
    /// Tick at which it became two (gloop).
    pub halved: u32,
    /// Points of a way round friends who stand before the foe, the next one last.
    #[serde(default)]
    pub detour: Vec<Tile>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Thrown {
    pub to: Pos,
    /// Ticks still to fly.
    pub left: u8,
    /// Its own jump, not a knock.
    pub own: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Blow {
    pub slot: Slot,
    pub began: u32,
    /// Number of the next hit in [`AttackRow::hits`].
    pub next: u8,
    pub foe: Option<Foe>,
    /// Where it was aimed when it began (area on the floor, end of a leap).
    pub aim: Pos,
}
/// The three attacks of a creature; the clips are called attack_a, attack_b and special.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Slot {
    A,
    B,
    Special,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Foe {
    Creature(CreatureId),
    /// A door, a trap or the core of a keeper.
    Thing(ThingId),
}
