//! All that the game knows of the others.

use crate::{
    guest::Guest,
    host::Host,
    link::{Link, Traffic},
    words::{Room, Why, Wish},
};
use std::time::Duration;
use ug_contract::{Event, Keeper, Order, Pos, Rules, World};

/// A shared game as this machine sees it, from opening or joining until leaving. The game keeps the world and lends it once a frame.
pub struct Table {
    side: Side,
}
enum Side {
    Host(Box<Host>),
    Guest(Box<Guest>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// A guest waits for an answer.
    Knocking,
    /// People sit round the table and choose.
    Waiting,
    /// A guest has a seat in a game that goes on, and its world is on the way.
    Fetching,
    Playing,
    /// It is over for this machine; throw the table away. The world stays as it was: whoever wants may go on with it.
    Ended(Why),
}
/// Counters for logs and the company program.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    /// Worlds sent (host) or taken (guest).
    pub worlds: u32,
    /// How often two machines did not agree and the world was sent for that.
    pub mended: u32,
    /// The longest a guest stood waiting for a bundle while nobody had stopped time.
    pub stall: Duration,
}
/// What has changed in a frame.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Of all ticks that ran in this frame, in order.
    pub events: Vec<Event>,
    /// 0 to 1: how far the time of the picture is between the last tick and the next.
    pub part: f32,
    /// The world is another one (a new game, or it was fetched anew): whoever draws begins from nothing.
    pub fresh: bool,
    pub notices: Vec<Notice>,
}
/// For the log of the HUD; `net.<name in small letters>` are the texts, with the name of the person in `{}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    Came(String),
    /// The computer looks after their dungeon.
    Left(String),
    Back(String),
    Paused(String),
    GoesOn(String),
    /// Two machines did not agree and the host's world was taken. The first part of the save that differed, for the log file.
    Mended(String),
}
impl Table {
    /// Opens a game. With a world (a save of a shared game) that one goes on: its chairs are taken from `room`.
    /// `program` is the version that everybody must have.
    pub fn host(link: Box<dyn Link>, program: &str, room: Room, world: Option<World>) -> Table {
        Table { side: Side::Host(Box::new(Host::new(link, program, room, world))) }
    }
    /// Knocks at a host's door. The link leads there or will soon.
    pub fn join(link: Box<dyn Link>, program: &str, name: &str, pass: u64) -> Table {
        Table { side: Side::Guest(Box::new(Guest::new(link, program, name, pass))) }
    }
    /// Once in every frame, whatever is on the screen: hears, answers, runs the ticks that are due in `world`. `now` as in [`Link::pump`].
    pub fn frame(&mut self, now: Duration, world: &mut World, rules: &Rules) -> Frame {
        self.frame_with(now, world, rules, &mut |_, _| {})
    }
    /// The same, and shows every tick to `see`: before it, with its orders in the queue (`None`), and after it with its events.
    pub fn frame_with(&mut self, now: Duration, world: &mut World, rules: &Rules, see: &mut dyn FnMut(&World, Option<&[Event]>)) -> Frame {
        match &mut self.side {
            Side::Host(h) => h.frame(now, world, rules, see),
            Side::Guest(g) => g.frame(now, world, rules, see),
        }
    }
    pub fn stats(&self) -> Stats {
        match &self.side {
            Side::Host(h) => h.stats(),
            Side::Guest(g) => g.stats(),
        }
    }
    /// An order of mine. It is carried out by everybody in the same tick, soon.
    pub fn order(&mut self, order: Order) {
        match &mut self.side {
            Side::Host(h) => h.order(order),
            Side::Guest(g) => g.order(order),
        }
    }
    /// My orders that are not in the queue of the world yet: for marks that shall be seen at once.
    pub fn under_way(&self) -> &[Order] {
        match &self.side {
            Side::Host(h) => h.under_way(),
            Side::Guest(g) => g.under_way(),
        }
    }
    pub fn wish(&mut self, wish: Wish) {
        match &mut self.side {
            Side::Host(h) => h.wish(wish),
            Side::Guest(g) => g.wish(wish),
        }
    }
    /// `None` until a guest has heard of it.
    pub fn room(&self) -> Option<&Room> {
        match &self.side {
            Side::Host(h) => Some(h.room()),
            Side::Guest(g) => g.room(),
        }
    }
    /// My place in [`Room::seats`].
    pub fn seat(&self) -> Option<u8> {
        match &self.side {
            Side::Host(h) => h.seat(),
            Side::Guest(g) => g.seat(),
        }
    }
    /// Whose dungeon I have.
    pub fn me(&self) -> Option<Keeper> {
        Some(self.room()?.seats.get(usize::from(self.seat()?))?.keeper)
    }
    /// Which of the people of that dungeon I am: 0, or 1 for whoever helps there.
    pub fn person(&self) -> Option<u8> {
        Some(self.room()?.seats.get(usize::from(self.seat()?))?.person)
    }
    /// Where my hand is over the land; `None` while it is somewhere else. Say it every frame: it is sent with the next turn.
    pub fn point(&mut self, at: Option<Pos>) {
        match &mut self.side {
            Side::Host(h) => h.point(at),
            Side::Guest(g) => g.point(at),
        }
    }
    /// Where the hand of the other person in my dungeon is, as it was last heard: a new place comes once a turn.
    pub fn beside(&self) -> Option<Pos> {
        match &self.side {
            Side::Host(h) => h.beside(),
            Side::Guest(g) => g.beside(),
        }
    }
    pub fn hosts(&self) -> bool {
        matches!(self.side, Side::Host(_))
    }
    pub fn phase(&self) -> Phase {
        match &self.side {
            Side::Host(h) => h.phase(),
            Side::Guest(g) => g.phase(),
        }
    }
    pub fn traffic(&self) -> Traffic {
        match &self.side {
            Side::Host(h) => h.traffic(),
            Side::Guest(g) => g.traffic(),
        }
    }
    /// Says goodbye. One more [`Table::frame`] sends it; then throw the table away.
    pub fn leave(&mut self) {
        match &mut self.side {
            Side::Host(h) => h.leave(),
            Side::Guest(g) => g.leave(),
        }
    }
}
