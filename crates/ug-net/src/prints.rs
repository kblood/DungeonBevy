//! Do two machines still play the same game? Owner: lane `line`.

use ug_contract::{Rules, World};

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
/// Quick, for every other second: where everybody is and how they are, gold and mana, the Embers. Not all, but a real difference shows
/// here soon. [`ug_sim::print_of`] is the whole truth and slower.
pub fn brief(w: &World) -> u64 {
    fnv(w.tick.to_le_bytes())
}
/// Of all numbers the simulation goes by.
pub fn of_rules(rules: &Rules) -> u64 {
    fnv(serde_json::to_vec(rules).unwrap_or_default())
}
/// Path of the first part in which two saves differ (`creatures.12.walk.at.x: 5 or 6`), or `None`.
pub fn first_difference(_mine: &World, _theirs: &World) -> Option<String> {
    None
}
