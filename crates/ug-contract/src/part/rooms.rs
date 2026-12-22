//! Owner: lane `rooms` (crate ug-rooms). Gold, wages and the gates of a keeper.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stock {
    /// Everybody may take with [`KeeperState::spend`] and add with [`KeeperState::earn`].
    pub gold: u32,
    /// Core and vaults together. Written by `ug-rooms`.
    pub room_for_gold: u32,
    /// Claimed tiles, counted once a second.
    pub territory: u32,
    pub next_payday: u32,
    /// Next try of its gates.
    pub next_guest: u32,
    /// Kinds the player does not want.
    pub refused: BTreeSet<KindId>,
    /// Free beds, meals in store: for HUD and computer keeper, counted once a second.
    pub beds_free: u16,
    pub meals: u16,
}
