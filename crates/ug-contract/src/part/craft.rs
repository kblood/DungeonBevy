//! Owner: lane `craft` (crate ug-craft). Research, and what the forge works on.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Craft {
    /// Rooms, spells and devices this keeper may use.
    pub knows: BTreeSet<Goods>,
    /// What the study works on.
    pub topic: Option<Goods>,
    /// Points done, kept when the topic changes. The key is [`Goods::key`].
    pub points: BTreeMap<String, u32>,
    /// What the forge works on now: a blueprint, or a standing trap that wants shots. `None`: nothing to do at the anvil.
    pub job: Option<ThingId>,
    /// Parts of a point of study and of forge work not yet counted.
    pub study_rest: u32,
    pub forge_rest: u32,
    /// Tick from which a trap or gong may call "under attack" again.
    pub alarm_at: u32,
}
impl Craft {
    pub fn done(&self, what: Goods) -> u32 {
        self.points.get(&what.key()).copied().unwrap_or(0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Goods {
    Room(RoomKind),
    Spell(SpellKind),
    Device(Device),
}
impl Goods {
    /// Name in [`Craft::points`]: a save in JSON wants text for keys.
    pub fn key(self) -> String {
        format!("{self:?}")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DoorKind {
    Wood,
    Iron,
    Rune,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TrapKind {
    /// Calls free fighters, does no harm.
    Gong,
    Dart,
    Gas,
    Frost,
    /// Rolls straight until a wall and hurts everybody, friends too.
    Boulder,
    /// Holds feet; what a kobold drops.
    Snap,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Device {
    Door(DoorKind),
    Trap(TrapKind),
}
impl Device {
    pub const ALL: [Device; 9] = [
        Device::Door(DoorKind::Wood),
        Device::Door(DoorKind::Iron),
        Device::Door(DoorKind::Rune),
        Device::Trap(TrapKind::Gong),
        Device::Trap(TrapKind::Dart),
        Device::Trap(TrapKind::Snap),
        Device::Trap(TrapKind::Gas),
        Device::Trap(TrapKind::Frost),
        Device::Trap(TrapKind::Boulder),
    ];
}
