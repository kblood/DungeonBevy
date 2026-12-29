//! What all picture and sound crates share: the running game, places in the world, who has the mouse, the paints, the order of a frame.
//! Nobody draws anything here. The coordinator owns this crate; a lane that needs something says so in its report.

#![forbid(unsafe_code)]

mod game;
mod shared;
mod space;

pub use game::*;
pub use shared::*;
pub use space::*;

/// The contract under a short name. Its `World` is not Bevy's.
pub use ug_contract as c;
/// The words of shared games, for crates that only need their names.
pub use ug_net as net;
