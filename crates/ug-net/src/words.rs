//! What machines say to each other. Written with postcard, so no `skip_serializing_if` here; the world inside [`Word::World`] is the
//! save of `ug-level`, packed.

use crate::PROTOCOL;
use serde::{Deserialize, Serialize};
use ug_contract::{Difficulty, Keeper, Order, PERSONS, Pos};
use ug_level::Setup;

/// Four dungeons with [`PERSONS`] people in each.
pub const SEATS: usize = 8;
/// Longer names are cut.
pub const NAME: usize = 24;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Word {
    // ---- a guest to the host
    /// The first word. `program` and `rules` must be those of the host.
    Hello {
        protocol: u32,
        program: String,
        /// [`crate::of_rules`].
        rules: u64,
        name: String,
        /// A number this program made up when it began: who comes back with it gets their seat again.
        pass: u64,
    },
    /// Loose, every turn, also when there is nothing to say.
    Orders(Orders),
    /// Sure.
    Wish(Wish),
    /// Sure: the state after this tick. Now and then `full`: [`ug_sim::print_of`], else [`crate::brief`]. `over`: the game has ended
    /// with this tick, and the print is a full one.
    Print { tick: u32, print: u64, full: bool, over: bool },
    /// "I can't go on": bundles are missing that the host does not say again, or the world could not be read.
    Lost,

    // ---- the host to a guest
    /// Sure: come in; this is your seat (place in [`Room::seats`]).
    Admit { seat: u8 },
    /// Sure, and then the link is closed.
    Refuse(Why),
    /// Sure, whenever something in it has changed.
    Room(Room),
    /// Loose, every turn.
    Bundles(Bundles),
    /// Sure: a part of the packed save of the world after the last tick of turn `turn`. Whoever has all parts throws his own world away.
    World {
        /// Counts the games begun at this table: turns begin at 0 again, so words of an older game must be told apart.
        game: u32,
        turn: u32,
        /// It is sent because the two machines did not agree.
        mend: bool,
        part: u16,
        of: u16,
        bytes: Vec<u8>,
    },

    /// Either way, sure: goodbye.
    Bye,
}
/// All orders of a guest that the host has not confirmed yet, the oldest first, as many as fit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Orders {
    /// The game they were given in (see [`Word::World`]).
    pub game: u32,
    /// Number of the first one below. A guest counts its orders from 0; the count goes on after a new world.
    pub first: u32,
    pub orders: Vec<Order>,
    /// The guest has all bundles before this turn.
    pub next_turn: u32,
    /// And has carried out so many ticks: how far behind it is.
    pub tick: u32,
    /// Where this person's hand is over the land, for the other one in the dungeon to see. It is no order and changes nothing.
    pub hand: Option<Pos>,
}
/// The bundles a guest has not confirmed yet, the oldest first, as many as fit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bundles {
    /// The game these turns belong to (see [`Word::World`]).
    pub game: u32,
    pub bundles: Vec<Bundle>,
    /// The host has all orders of this guest before this number.
    pub next_order: u32,
    /// Where the hand of the other person in this guest's dungeon is.
    pub hand: Option<Pos>,
}
/// Turn `n` is the ticks from `n * TURN + 1` on. Orders are carried out in the first of them, in this sequence.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bundle {
    pub turn: u32,
    /// The dungeon, which of its people, and the order.
    pub orders: Vec<(Keeper, u8, Order)>,
}

/// Why somebody may not come in, or had to go. The menu has a text for each: `net.why.<name in small letters>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// Another version of the program or the words.
    Version,
    /// The same version, but other numbers in the files of the creatures.
    Rules,
    /// No seat is free.
    Full,
    /// The host has closed the game.
    Closed,
    /// Nobody answered.
    Silent,
    /// The port is in use, or the address makes no sense.
    Address,
    /// Sent away by the host.
    Out,
    /// The save cannot be read, or it is from another version of the game.
    Save,
}
/// What people ask for besides orders. The host decides; what comes of it is in the next [`Room`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wish {
    /// Before the game: I want that seat, if it is open.
    Sit(u8),
    Ready(bool),
    /// Anybody may stop time, and anybody may let it go on.
    Pause(bool),

    // ---- only the host's own
    Setting {
        land: String,
        seed: u64,
        difficulty: Difficulty,
        raids: bool,
        goal: u16,
    },
    /// Open, or for the computer; a person who sits there has to go.
    Chair {
        seat: u8,
        who: Who,
        side: u8,
    },
    /// Hundredths: 50, 100, 200, 300.
    Speed(u32),
    /// Begins the game, also anew after its end. Seats that are still open stay empty dungeons.
    Begin,
    /// Everybody back to the table.
    End,
    /// Before the game: the side of my own dungeon. Other persons' ready marks go off.
    Side(u8),
    /// Only the host's own, before the game: a seat for a second person in the dungeon of this chair (`on`), or none; who sits
    /// there has to go. Only a chair with a person in it can have one.
    Second { keeper: Keeper, on: bool },
}
/// The table before and during the game, as everybody sees it. Only the host changes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    pub land: String,
    pub seed: u64,
    pub difficulty: Difficulty,
    pub raids: bool,
    /// See [`Setup::goal`].
    pub goal: u16,
    /// First the chairs of the land, one for each dungeon in its order, then the seats of second persons.
    pub seats: Vec<Seat>,
    pub playing: bool,
    /// Who has stopped time (place in `seats`).
    pub paused: Option<u8>,
    /// Who let time go on again, last (place in `seats`).
    pub went_on: Option<u8>,
    pub speed: u32,
    /// Whom the game waits for, because they are too far behind.
    pub waits_for: Option<u8>,
    /// A saved game waits at this table: its chairs and settings stay as they are until it begins.
    pub saved: bool,
    /// The saved game has a dungeon that stands with nobody in its chair: it cannot begin yet.
    pub stranded: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub keeper: Keeper,
    /// Which of the people of that dungeon: 0 in its chair, 1 for whoever helps there.
    pub person: u8,
    /// Equal numbers are friends. The same for all people of a dungeon.
    pub side: u8,
    pub who: Who,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Who {
    Open,
    /// With this skill, 0 to 1000.
    Computer(u16),
    Person {
        name: String,
        ready: bool,
        /// False while they are gone; the computer looks after the dungeon then.
        here: bool,
        /// There and back in milliseconds; 0 for the host.
        ping: u16,
    },
}
impl Room {
    /// The host in the first seat, the other ones open, everybody for himself.
    pub fn new(land: &str, seed: u64, name: &str) -> Room {
        let land = ug_level::lands().iter().find(|l| l.key == land).unwrap_or(&ug_level::lands()[0]);
        let me = Who::Person { name: name.chars().take(NAME).collect(), ready: true, here: true, ping: 0 };
        let seat = |k: u8| Seat { keeper: Keeper(k), person: 0, side: k, who: if k == 0 { me.clone() } else { Who::Open } };
        Room {
            land: land.key.into(),
            seed,
            difficulty: Difficulty::Normal,
            raids: true,
            goal: ug_level::GOAL,
            seats: (0..land.keepers).map(seat).collect(),
            playing: false,
            paused: None,
            went_on: None,
            speed: 100,
            waits_for: None,
            saved: false,
            stranded: false,
        }
    }
    /// The chairs of the land: one for each dungeon.
    pub fn chairs(&self) -> &[Seat] {
        let n = self.seats.iter().position(|s| s.person > 0).unwrap_or(self.seats.len());
        &self.seats[..n]
    }
    /// The seat of this person of this dungeon.
    pub fn seat_of(&self, keeper: Keeper, person: u8) -> Option<usize> {
        self.seats.iter().position(|s| (s.keeper, s.person) == (keeper, person))
    }
    /// Whether a second person may be asked into this dungeon: a person has its chair, and there is no such seat yet.
    pub fn takes_second(&self, keeper: Keeper) -> bool {
        let chair = self.seat_of(keeper, 0).map(|i| &self.seats[i].who);
        matches!(chair, Some(Who::Person { .. })) && self.seat_of(keeper, PERSONS - 1).is_none() && self.seats.len() < SEATS
    }
    /// What the world is made of when the game begins.
    pub fn setup(&self) -> Setup {
        let chair = |s: &Seat| {
            let computer = match s.who {
                Who::Open => return None,
                Who::Computer(skill) => Some(skill),
                Who::Person { .. } => None,
            };
            Some(ug_level::Chair { keeper: s.keeper, side: s.side, computer })
        };
        Setup {
            land: self.land.clone(),
            seed: self.seed,
            difficulty: self.difficulty,
            raids: self.raids,
            goal: self.goal,
            chairs: self.chairs().iter().filter_map(chair).collect(),
        }
    }
}
impl Word {
    pub fn hello(program: &str, rules: u64, name: &str, pass: u64) -> Word {
        Word::Hello { protocol: PROTOCOL, program: program.into(), rules, name: name.chars().take(NAME).collect(), pass }
    }
    pub fn write(&self) -> Vec<u8> {
        postcard::to_stdvec(self).unwrap_or_default()
    }
    /// `None` for anything that is not a word. Never panics, whatever comes in.
    pub fn read(bytes: &[u8]) -> Option<Word> {
        postcard::from_bytes(bytes).ok()
    }
}
