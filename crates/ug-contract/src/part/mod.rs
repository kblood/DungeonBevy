//! One file for each lane: the state it alone writes. The owner may add fields (with a `Default`), nobody else edits the file.

pub mod cells;
pub mod company;
pub mod craft;
pub mod fight;
pub mod invade;
pub mod life;
pub mod magic;
pub mod rival;
pub mod rooms;
pub mod story;
pub mod walk;
pub mod work;
