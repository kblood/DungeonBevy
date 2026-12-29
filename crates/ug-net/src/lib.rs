//! Several people in one game. The whole plan is in docs/MULTIPLAYER.md; in short:
//!
//! * Every machine runs the whole simulation. Only orders travel, and now and then a checksum.
//! * The host puts the orders of all players in one row and closes a [`words::Bundle`] every [`TURN`] ticks. Everybody, the host too,
//!   runs the ticks of a turn when its bundle is there and puts the commands into the queue just before: the queue is part of the save.
//! * The host waits for nobody. An order that comes late goes into a later bundle.
//! * [`Table`] is all the game has to know. It is given the time and never looks at a clock itself, so a test plays an hour in seconds.
//! * How the bytes travel is a [`Link`]. No file but the one that implements it names a network library.
//!
//! This crate knows no engine. Unlike the simulation it may use time and floats, but never to decide anything *inside* the world.

#![forbid(unsafe_code)]

mod door;
mod guest;
mod host;
mod hub;
mod link;
mod pace;
mod pack;
mod pipe;
mod prints;
mod table;
mod turns;
pub mod udp;
pub mod words;

pub use hub::{Hub, Weather};
pub use link::{How, LOOSE, Link, News, Peer, Traffic};
pub use prints::{brief, first_difference, of_rules};
pub use table::{Frame, Notice, Phase, Stats, Table};
pub use words::{Room, Seat, Who, Why, Wish};

/// Counts up when the words or their meaning change. Other numbers are refused at the door.
pub const PROTOCOL: u32 = 1;
/// Ticks in a bundle: 100 ms at normal speed.
pub const TURN: u32 = 2;
/// The host's port when nobody says another.
pub const PORT: u16 = 47810;
