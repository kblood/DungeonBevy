//! Owner: lane `people` (crate ug-level). A game of several people. Alone it is empty, and then it is not in the save either:
//! saves and prints of a game alone stay as they were.
use crate::*;
use serde::{Deserialize, Serialize};

/// In [`World::company`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Company {
    /// By keeper: whose side somebody is on. Keepers of one side are friends. Empty when alone.
    pub sides: Vec<u8>,
    /// By keeper, counted by `ug-sim`; [`Story::tally`] stays that of keeper 0.
    pub tallies: Vec<Tally>,
    /// Whose Ember is out or who gave up, and in which tick. The game goes on while two sides are left.
    pub out: Vec<(Keeper, u32)>,
}
impl Company {
    /// One person and perhaps computer keepers: all the rules are those of before.
    pub fn alone(&self) -> bool {
        self.sides.is_empty()
    }
    pub fn is_out(&self, k: Keeper) -> bool {
        self.out.iter().any(|o| o.0 == k)
    }
    /// The same keeper, or one of the same side.
    pub fn friends(&self, a: Keeper, b: Keeper) -> bool {
        let side = |k: Keeper| self.sides.get(usize::from(k.0));
        a == b || side(a).is_some_and(|s| side(b) == Some(s) && a < HEROES && b < HEROES)
    }
}
impl World {
    /// Whether this keeper has won, by himself or with his side. [`World::over`] names one of the winners, the lowest number.
    pub fn won(&self, k: Keeper) -> bool {
        self.over.is_some_and(|winner| self.company.friends(winner, k))
    }
    /// What this keeper has done so far, for the result page.
    pub fn tally(&self, k: Keeper) -> Tally {
        self.company.tallies.get(usize::from(k.0)).unwrap_or(&self.story.tally).clone()
    }
}
