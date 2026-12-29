//! The map. Only `ug-land` writes cells, except [`Cell::room`], which `ug-rooms` writes. Everyone else sends a [`crate::LandAsk`].

use crate::*;
use serde::{Deserialize, Serialize};
use std::ops::{Index, IndexMut};

/// 0 to 3 are keepers, 4 the heroes, 5 nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Keeper(pub u8);
pub const HEROES: Keeper = Keeper(4);
pub const NOBODY: Keeper = Keeper(5);
/// How many different owners there are, with heroes and nobody.
pub const OWNERS: usize = 6;
impl Default for Keeper {
    fn default() -> Self {
        NOBODY
    }
}

/// A set of keepers, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keepers(pub u8);
impl Keepers {
    pub fn has(self, k: Keeper) -> bool {
        self.0 & (1 << k.0) != 0
    }
    pub fn set(&mut self, k: Keeper, on: bool) {
        if on { self.0 |= 1 << k.0 } else { self.0 &= !(1 << k.0) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ground {
    /// Never dug.
    Rock,
    #[default]
    Earth,
    /// Earth with gold; [`Cell::left`] is what is in it.
    Gold,
    /// Gold without end, dug slowly.
    Gems,
    /// Earth made strong by its owner. Heroes can't dig it, except a sapper; workers of others need ten times as long.
    Wall,
    /// Dug out, nobody's floor.
    Path,
    /// Somebody's floor; rooms stand on it.
    Land,
    Water,
    /// Only the fireproof and the flying cross it.
    Lava,
    /// Over water or lava, has an owner.
    Bridge,
}
impl Ground {
    pub fn open(self) -> bool {
        matches!(self, Ground::Path | Ground::Land | Ground::Water | Ground::Lava | Ground::Bridge)
    }
    pub fn diggable(self) -> bool {
        matches!(self, Ground::Earth | Ground::Gold | Ground::Gems | Ground::Wall)
    }
}

/// What a door does to the tile it stands on. The door belongs to the owner of the tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Latch {
    #[default]
    None,
    /// Lets its owner's creatures pass.
    Shut,
    /// Lets nobody pass.
    Locked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub ground: Ground,
    pub owner: Keeper,
    pub latch: Latch,
    pub room: Option<RoomId>,
    /// Gold in it (Gold, Gems), else unused.
    pub left: u16,
    /// Work left until it is dug, in points of [`crate::KindRow::dig`]. `ug-level` and `ug-land` set it from [`crate::BaseRow`].
    pub hard: u16,
    /// Points done so far on claiming (open tiles) or fortifying (earth), and for whom.
    pub done: u16,
    pub done_for: Keeper,
    /// Who wants it dug.
    pub marked: Keepers,
    /// Who has seen it.
    pub seen: Keepers,
}

const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const AROUND: [(i32, i32); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Map {
    /// At most 128 each.
    pub w: u8,
    pub h: u8,
    pub cells: Vec<Cell>,
    /// By keeper: the keepers that see and pass what it does, its friends. Empty when alone; then not in the save.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mates: Vec<Keepers>,
}
impl Index<Tile> for Map {
    type Output = Cell;
    fn index(&self, t: Tile) -> &Cell {
        &self.cells[self.nr(t)]
    }
}
impl IndexMut<Tile> for Map {
    fn index_mut(&mut self, t: Tile) -> &mut Cell {
        let i = self.nr(t);
        &mut self.cells[i]
    }
}
impl Map {
    /// Earth with rock around it.
    pub fn new(w: u8, h: u8) -> Map {
        let mut map = Map { w, h, cells: vec![Cell::default(); usize::from(w) * usize::from(h)], mates: Vec::new() };
        for i in 0..map.cells.len() {
            let t = map.tile(i);
            if t.x == 0 || t.y == 0 || t.x + 1 == w || t.y + 1 == h {
                map.cells[i].ground = Ground::Rock;
            }
        }
        map
    }
    /// The keepers that see and pass what the keeper does: itself and its friends, itself alone when there are no sides.
    pub fn mates_of(&self, k: Keeper) -> Keepers {
        self.mates.get(usize::from(k.0)).copied().unwrap_or(Keepers(1u8 << k.0))
    }
    pub fn nr(&self, t: Tile) -> usize {
        usize::from(t.y) * usize::from(self.w) + usize::from(t.x)
    }
    pub fn tile(&self, nr: usize) -> Tile {
        Tile { x: (nr % usize::from(self.w)) as u8, y: (nr / usize::from(self.w)) as u8 }
    }
    pub fn tiles(&self) -> impl Iterator<Item = Tile> + use<> {
        let (w, h) = (self.w, self.h);
        (0..h).flat_map(move |y| (0..w).map(move |x| Tile { x, y }))
    }
    pub fn at(&self, x: i32, y: i32) -> Option<Tile> {
        ((0..i32::from(self.w)).contains(&x) && (0..i32::from(self.h)).contains(&y)).then_some(Tile { x: x as u8, y: y as u8 })
    }
    fn near(&self, t: Tile, by: &'static [(i32, i32)]) -> impl Iterator<Item = Tile> + use<> {
        let (w, h) = (i32::from(self.w), i32::from(self.h));
        by.iter().filter_map(move |(dx, dy)| {
            let (x, y) = (i32::from(t.x) + dx, i32::from(t.y) + dy);
            ((0..w).contains(&x) && (0..h).contains(&y)).then_some(Tile { x: x as u8, y: y as u8 })
        })
    }
    /// North, east, south, west. Does not borrow the map, so cells may be changed in the loop.
    pub fn sides(&self, t: Tile) -> impl Iterator<Item = Tile> + use<> {
        self.near(t, &SIDES)
    }
    pub fn around(&self, t: Tile) -> impl Iterator<Item = Tile> + use<> {
        self.near(t, &AROUND)
    }
    /// All tiles that hang together with `from` by sides and are `like`, `from` first.
    pub fn fill(&self, from: Tile, like: impl Fn(Tile, &Cell) -> bool) -> Vec<Tile> {
        let mut seen = vec![false; self.cells.len()];
        let mut out = vec![from];
        seen[self.nr(from)] = true;
        let mut next = 0;
        while next < out.len() {
            for t in self.sides(out[next]) {
                let i = self.nr(t);
                if !seen[i] && like(t, &self.cells[i]) {
                    seen[i] = true;
                    out.push(t);
                }
            }
            next += 1;
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RoomKind {
    /// The Ember: 3 by 3, stands from the start. Its loss is the loss of the game.
    Core,
    /// The Hollow Way, 3 by 3: where creatures come in. Belongs to who claims it.
    Gate,
    /// Stores gold.
    Vault,
    /// Beds.
    Den,
    /// Grows food.
    Larder,
    /// Training.
    DrillYard,
    /// Research.
    Study,
    /// Makes doors and traps.
    Forge,
    /// Creatures dropped here stand watch.
    GuardPost,
    /// Flooded pool: those who like it heal here.
    Pool,
    /// Strange feet stick in it.
    WebNest,
    /// Creatures make mana and calm down.
    Shrine,
    /// The fallen rise as boneguards.
    Crypt,
    /// Holds beaten enemies.
    Cells,
    /// Talks prisoners into changing sides, with tickling and paperwork.
    Parlour,
}
impl RoomKind {
    /// Those a keeper can build, in the order of the menu.
    pub const BUILT: [RoomKind; 13] = [
        RoomKind::Vault,
        RoomKind::Den,
        RoomKind::Larder,
        RoomKind::DrillYard,
        RoomKind::Study,
        RoomKind::Forge,
        RoomKind::GuardPost,
        RoomKind::Pool,
        RoomKind::WebNest,
        RoomKind::Shrine,
        RoomKind::Crypt,
        RoomKind::Cells,
        RoomKind::Parlour,
    ];
}

/// Written by `ug-rooms`: found again by flood fill whenever a tile of it changes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Room {
    pub kind: RoomKind,
    pub owner: Keeper,
    /// Sorted.
    pub tiles: Vec<Tile>,
    /// How well it is built, 256 to 1024.
    pub worth: u16,
    /// Where one can work, sleep or eat in it; at most one creature each. Sorted.
    pub spots: Vec<Tile>,
    /// Tiles with a large piece of furniture on them (anvil, table, dummy). Only for the picture, they can be walked on. Sorted.
    pub fittings: Vec<Tile>,
}
