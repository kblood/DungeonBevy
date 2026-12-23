//! Creatures and things. A creature is made of parts; each part has one crate that writes it (files in `part/`).

use crate::*;
use serde::{Deserialize, Serialize};

/// Row in [`Rules::kinds`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KindId(pub u8);

/// Who decides what a creature does now. **Only the driver writes `walk.goal`, `act` and `spot`.** It changes hands in one place:
/// [`Creature::give`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Driver {
    /// `ug-life`: everything a creature does by itself in peace.
    #[default]
    Life,
    /// `ug-work`: workers.
    Work,
    /// `ug-invade`: heroes on a raid, while no foe is near.
    Raid,
    /// `ug-fight`: it has a foe or runs from one. Takes it from Life, Work and Raid, and gives it back with [`Creature::home`].
    Fight,
    /// `ug-magic`: lies in a keeper's hand, or falls out of it.
    Hand,
    /// `ug-magic`: a player looks through its eyes.
    Player,
    /// `ug-fight`: down, waiting to be saved, dragged off or to be gone.
    Down,
    /// `ug-cells`: a prisoner. Sits behind bars or walks to the parlour; nobody fights it.
    Captive,
}

/// What the body does, for the view: clip in brackets. `Attack` is set by `ug-fight` for as long as the blow lasts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    /// idle
    #[default]
    Stand,
    /// walk, or run with `walk.hurry` over 1400; idle while it does not move
    Go,
    /// work
    Dig,
    Mine,
    Claim,
    Fortify,
    Install,
    Craft,
    Study,
    Pray,
    /// attack_a again and again, on a dummy
    Train,
    /// eat
    Eat,
    /// sleep
    Sleep,
    /// idle, looking about
    Guard,
    /// attack_a, attack_b, special; once
    Attack(Slot),
    /// cheer
    Cheer,
    /// carried
    Dangle,
    /// death, and stays on its last frame
    Lie,
    /// spawn, once
    Rise,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Creature {
    pub kind: KindId,
    pub keeper: Keeper,
    /// 1 to 10.
    pub level: u8,
    /// Picks name and looks, in the view.
    pub seed: u32,
    pub driver: Driver,
    pub act: Act,
    /// Tick at which `act` began: the view starts the clip anew when it changes.
    pub act_since: u32,
    /// The place in a room it has taken (see [`Room::spots`]). Whoever dies or leaves gives it back by not being there.
    pub spot: Option<Tile>,
    /// Whose prisoner it is, and what becomes of it. `ug-cells` writes it. `keeper` stays its old side until it is talked round.
    pub captive: Option<Captive>,
    /// Removed at the end of the tick.
    pub gone: bool,

    pub walk: Walk,
    pub body: Body,
    pub fight: Fight,
    pub life: Life,
    pub work: Work,
    pub raid: Raider,
}
impl Creature {
    /// Hands the creature to another driver. The way is forgotten, so that nobody goes on with another's errand.
    pub fn give(&mut self, to: Driver) {
        if self.driver != to {
            self.driver = to;
            self.walk.goal = None;
            self.walk.state = Going::Walking;
            self.walk.hurry = 0;
            self.spot = None;
        }
    }
    /// Its driver when there is no foe and no hand.
    pub fn home(&self, rules: &Rules) -> Driver {
        match () {
            _ if self.keeper == HEROES => Driver::Raid,
            _ if rules.kind(self.kind).worker => Driver::Work,
            _ => Driver::Life,
        }
    }
    /// The driver sends it somewhere. The same goal again changes nothing; after `NoWay` choose another goal, or call [`Creature::halt`].
    pub fn go(&mut self, goal: Goal) {
        if self.walk.goal != Some(goal) {
            self.walk.goal = Some(goal);
            self.walk.state = Going::Walking;
        }
    }
    pub fn halt(&mut self) {
        self.walk.goal = None;
        self.walk.state = Going::Walking;
    }
    pub fn does(&mut self, act: Act, tick: u32) {
        if self.act != act {
            (self.act, self.act_since) = (act, tick);
        }
    }
    /// Alive and somewhere on the map, on its own feet.
    pub fn about(&self) -> bool {
        !self.gone && !matches!(self.driver, Driver::Hand | Driver::Down | Driver::Captive)
    }
    pub fn tile(&self) -> Tile {
        self.walk.at.tile()
    }
    pub fn traveller(&self, rules: &Rules) -> Traveller {
        let kind = rules.kind(self.kind);
        let ghost = kind.has(Trick::PassesDoors);
        Traveller {
            // The jailer's own doors open for a captive that is led somewhere.
            keeper: self.captive.map_or(self.keeper, |c| c.of),
            fireproof: kind.fireproof || kind.flies,
            // Those who follow a flag as well: before a strange door ug-fight takes them over.
            breaks: ghost || matches!(self.driver, Driver::Fight | Driver::Raid) || self.driver == Driver::Life && self.life.plan == Plan::Rally,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Thing {
    pub kind: ThingKind,
    pub at: Pos,
    pub was: Pos,
    pub owner: Keeper,
    pub since: u32,
    pub gone: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThingKind {
    /// Loose gold on the floor. Gold in the vault is only a number, [`Stock::gold`]. Made by anybody, taken by `ug-work`.
    Gold(u16),
    /// A meal on a larder tile. Made by `ug-rooms`, eaten by `ug-life`.
    Food,
    /// Made by `ug-fight`, used by `ug-rooms` (crypt) and the graveknight.
    Corpse { of: KindId, level: u8 },
    /// Standing door; the tile has the [`Latch`]. `ug-craft` makes it, `ug-fight` harms it.
    Door { kind: DoorKind, health: i32 },
    /// `ug-craft`.
    Trap { kind: TrapKind, health: i32, shots: u8, ready_at: u32 },
    /// A door or trap that is paid but not built. The forge takes craft points off `left`; at 0 a worker sets it up (`work`), and
    /// `ug-craft` puts the real thing there when `built` has reached 1000.
    Blueprint { what: Device, left: u32, built: u16 },
    /// Under way. `ug-fight` moves it and lets it hit.
    Shot { from: Source, by: Option<CreatureId>, to: Pos, target: Option<Foe>, speed: i32 },
    /// Stays on the floor for a while and works on enemies in it: spores, webs, fire. `ug-fight`.
    /// `by` learns from whoever falls in it; nobody's in the case of spells and traps.
    Cloud {
        from: Source,
        status: Status,
        power: i32,
        radius: i32,
        until: u32,
        #[serde(default)]
        by: Option<CreatureId>,
    },
    /// The Ember of a keeper, on the middle tile. `ug-fight` harms it.
    Core { health: i32 },
    /// On the middle tile of a gate.
    Gate,
    /// Found on the map, used once by whoever walks there. `ug-level`.
    Find(FindKind),
}
/// What a blow, a shot or a cloud comes from: enough for the view to choose colour and shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Attack(KindId, Slot),
    Trap(TrapKind),
    Spell(SpellKind),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FindKind {
    Gold(u16),
    LevelUp,
    ShowMap,
    Worker,
}
