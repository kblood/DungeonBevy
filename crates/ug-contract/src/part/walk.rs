//! Owner: lane `land` (crate ug-land). Movement of one creature.
use crate::*;
use serde::{Deserialize, Serialize};

/// Written by `ug-land::walk`, except `goal`, `state` and `hurry`, which the driver writes through [`Creature::go`].
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Walk {
    pub at: Pos,
    /// Where it was a tick ago. The view goes from here to `at`.
    pub was: Pos,
    /// The way it looks, any length. The driver may turn it while standing (towards a foe, the anvil).
    pub look: Pos,
    pub goal: Option<Goal>,
    /// Answer to `goal`. Set goals with [`Creature::go`], which sets this back.
    pub state: Going,
    /// Thousandths of the usual speed; 0 means 1000. Over 1400 the view runs.
    pub hurry: u16,
    /// Tiles still to go, the next one last.
    pub path: Vec<Tile>,
    /// What `path` was looked for.
    pub sought: Option<Goal>,
    /// No new search before then.
    pub wait_until: u32,
    /// Where the last tick left it, so that a push between two walks is drawn too.
    pub last: Pos,
    /// Tick at which it set out for `sought`.
    pub began: u32,
    /// Where it was at `mark_at`: whoever has not come away from there is stuck.
    pub mark: Pos,
    pub mark_at: u32,
    pub stuck: u8,
    /// The tile it last looked about from.
    pub saw: Tile,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    /// On the tile.
    To(Tile),
    /// Beside a tile, for digging, walls and doors.
    Beside(Tile),
    /// After a creature, until the middles are nearer than so many parts.
    Near(CreatureId, i32),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Going {
    #[default]
    Walking,
    There,
    /// No way, for now. The driver has to choose something else.
    NoWay,
    /// A strange door is in the way. The driver breaks it or chooses something else.
    Door(Tile),
}
