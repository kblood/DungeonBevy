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
    /// All on one side against the town: they have won when so many waves are beaten. 0: no such goal.
    #[serde(skip_serializing_if = "none")]
    pub goal: u16,
}
fn none(goal: &u16) -> bool {
    *goal == 0
}
/// The colour of each keeper (red, green, blue), then of the heroes and of nobody: floors, banners, map, menu. One table for all.
pub const COLOURS: [u32; OWNERS] = [0x22BFAE, 0xD94436, 0x9A5FE0, 0xB9CC3A, 0x5B8FF0, 0x8A8078];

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
    /// Against each other: both are somebody, and they are neither the same keeper nor friends. Alone that is `a != b`.
    pub fn foes(&self, a: Keeper, b: Keeper) -> bool {
        a != NOBODY && b != NOBODY && !self.friends(a, b)
    }
    /// Who sees what `k` sees: `k` itself and its friends.
    pub fn mates(&self, k: Keeper) -> Keepers {
        let mut out = Keepers::default();
        for o in 0..OWNERS as u8 {
            if self.friends(k, Keeper(o)) {
                out.set(Keeper(o), true);
            }
        }
        out
    }
}
impl World {
    /// Whether this keeper has won, by himself or with his side. [`World::over`] names one of the winners, the lowest number.
    pub fn won(&self, k: Keeper) -> bool {
        self.over.is_some_and(|winner| self.company.friends(winner, k))
    }
    /// Whether two keepers are foes: see [`Company::foes`].
    pub fn foes(&self, a: Keeper, b: Keeper) -> bool {
        self.company.foes(a, b)
    }
    /// What this keeper has done so far, for the result page.
    pub fn tally(&self, k: Keeper) -> Tally {
        self.company.tallies.get(usize::from(k.0)).unwrap_or(&self.story.tally).clone()
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    fn team() -> World {
        let mut w = World::new(1, 12, 8);
        w.company.sides = vec![1, 1, 2, 3, 4, 105];
        w.map.mates = (0..OWNERS as u8).map(|k| w.company.mates(Keeper(k))).collect();
        w
    }
    fn pass(k: u8) -> Traveller {
        Traveller { keeper: Keeper(k), fireproof: false, breaks: false }
    }

    #[test]
    fn friends_are_no_foes() {
        let w = team();
        assert!(!w.foes(Keeper(0), Keeper(1)) && !w.foes(Keeper(0), Keeper(0)));
        assert!(w.foes(Keeper(0), Keeper(2)) && w.foes(HEROES, Keeper(0)));
        assert!(!w.foes(Keeper(0), NOBODY));
    }

    #[test]
    fn alone_everybody_else_is_a_foe() {
        let w = World::new(1, 12, 8);
        assert!(w.foes(Keeper(0), Keeper(1)) && !w.foes(Keeper(0), Keeper(0)) && !w.foes(Keeper(0), NOBODY));
        assert_eq!(w.map.mates_of(Keeper(0)), Keepers(1));
    }

    #[test]
    fn friends_pass_shut_doors_but_not_locked_ones() {
        let mut w = team();
        let t = Tile::new(3, 3);
        w.map[t] = Cell { ground: Ground::Land, owner: Keeper(1), latch: Latch::Shut, ..Cell::default() };
        assert!(price(&w.map[t], pass(0), w.map.mates_of(Keeper(0))).is_some());
        assert!(price(&w.map[t], pass(2), w.map.mates_of(Keeper(2))).is_none());
        w.map[t].latch = Latch::Locked;
        assert!(price(&w.map[t], pass(0), w.map.mates_of(Keeper(0))).is_none());
    }
}
