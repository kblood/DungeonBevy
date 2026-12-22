//! Owner: lane `cells` (crate ug-cells). Captives, and what becomes of them.
use crate::*;
use serde::{Deserialize, Serialize};

/// Orders of a keeper for the cells.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Jail {
    /// For those who come from now on.
    pub rule: Fate,
    /// For HUD and computer keeper, counted once a second.
    pub captives: u16,
    pub places_free: u16,
    /// Since the start: talked round, turned to bones, fled.
    pub turned: u16,
    pub withered: u16,
    pub fled: u16,
    /// Tick of the last news of each sort, so that they do not come too often; 0 for never.
    #[serde(default)]
    pub told_full: u32,
    #[serde(default)]
    pub told_out: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fate {
    /// Fed and kept.
    #[default]
    Hold,
    /// Gets no food: after [`BaseRow::wither`] it falls to bones and rises as a boneguard of half its level.
    Wither,
    /// To the parlour, with tickling and paperwork: joins as itself after [`BaseRow::persuade`].
    Persuade,
}
impl Fate {
    pub const ALL: [Fate; 3] = [Fate::Hold, Fate::Wither, Fate::Persuade];
}
/// Part of a creature that is a prisoner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Captive {
    pub of: Keeper,
    pub fate: Fate,
    pub since: u32,
    /// 0 to 1000: how far the fate has come. Shown as a bar.
    pub done: u16,
    /// Of this work, ticks so far towards the next point.
    pub ticks: u32,
    /// 0 to 1000: how near it is to breaking out; falls while somebody stands guard.
    pub nerve: u16,
}
