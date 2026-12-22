//! Owner: lane `work` (crate ug-work). What a worker does.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Work {
    pub task: Option<Task>,
    pub task_since: u32,
    /// A creature that is down, or nothing.
    pub drags: Option<CreatureId>,
    /// Gold it carries.
    pub gold: u16,
    /// Not again before then: tasks it could not get to.
    pub avoid: Vec<(Task, u32)>,
    /// The sort of task the hand asked for by dropping it there.
    pub asked: Option<Task>,
    /// Searches again then.
    pub think_at: u32,
}
/// What a worker does. Two equal tasks are the same task: this is the key of the reservation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Task {
    Dig(Tile),
    /// Gold or gems.
    Mine(Tile),
    Claim(Tile),
    Fortify(Tile),
    /// Loose gold to the vault.
    Haul(ThingId),
    /// A finished blueprint ([`ThingKind::Blueprint`] with `left` 0).
    Install(ThingId),
    /// A friend who is down to its bed, a beaten enemy to the cells.
    Drag(CreatureId),
    /// The gold it carries to the vault or the core.
    Bank,
}
