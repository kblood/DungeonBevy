//! Owner: lane `invade` (crate ug-invade). Hero parties and what the town on the surface knows of the dungeon.
use crate::*;
use serde::{Deserialize, Serialize};

/// In [`World::town`]. The hook of the game: a hero who gets out takes home a map.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Town {
    /// One for each tile of the map: what the town believes. The dungeon may have changed since.
    pub known: Vec<Rumour>,
    /// Tiles known in thousandths of the open tiles of the player: raids get smarter.
    pub knowledge: u16,
    /// Rises when parties vanish, up to 1000: raids get larger.
    pub bounty: u16,
    pub parties: Vec<Party>,
    /// Number of the next wave (0 counts as 1), its first tick, and where it comes in.
    pub wave: u16,
    pub next_wave: u32,
    pub entrance: Option<Tile>,
    pub escaped: u16,
    pub slain: u16,
    /// Heroes of the newest wave who have still to come in, the next one last, and when the next one does.
    pub waiting: Vec<(KindId, u8)>,
    pub next_in: u32,
    /// The last raid found no way in: the next one brings somebody who digs.
    pub needs_digger: bool,
    /// Who comes with each wave and at which level, as the level wants it; an empty row or none: as usual.
    pub cast: Vec<Vec<(KindId, u8)>>,
    /// Hundredths of the usual number of heroes; 0 is 100. From 130 on they are a level higher.
    pub force: u16,
    /// Ticks from wave to wave; 0 is [`BaseRow::waves`].
    pub between: u32,
}
impl Town {
    /// Waves that came and of which nobody is left in the dungeon.
    pub fn beaten(&self) -> u16 {
        let sent = self.wave.saturating_sub(1);
        let mut open: Vec<u16> = self.parties.iter().filter(|p| p.wave > 0).map(|p| p.wave).collect();
        open.sort_unstable();
        open.dedup();
        sent.saturating_sub(open.len() as u16)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rumour {
    #[default]
    Unknown,
    Solid,
    Floor,
    Room(RoomKind),
    Trap(TrapKind),
    Door,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Party {
    pub members: Vec<CreatureId>,
    pub leader: Option<CreatureId>,
    pub aim: Option<Tile>,
    pub mood: PartyMood,
    /// Since when it is in this mood.
    pub since: u32,
    /// Strength when it set out, see [`Rules::strength`].
    pub strength: u32,
    /// 0 for heroes a level has put there: they know where the core is and never turn back.
    pub wave: u16,
    /// Whose core they are after.
    pub against: Keeper,
    pub set_out: u32,
    /// How many have joined it, and how many of them got home.
    pub came: u16,
    pub got_out: u16,
    /// Turns back early, only to tell what it saw.
    pub scout: Option<CreatureId>,
    /// Solid tile they are digging away, and who does it.
    pub dig: Option<Tile>,
    pub digger: Option<CreatureId>,
    /// A way round known traps, the next point last.
    pub route: Vec<Tile>,
    pub think_at: u32,
    /// The others stand still until then, while one takes a trap apart.
    pub hold_until: u32,
    /// Half seconds the leader has waited for the slow, and plans in a row that came to nothing.
    pub waits: u8,
    pub failed: u8,
    /// The whole way as they believe it is, and how many doors they expect on it.
    pub way: Vec<Tile>,
    pub doors: u8,
    /// Has gone round a trap the town knew of.
    pub wary: bool,
    /// They have stared at a foe nobody can get at: until then only a real fight stops them.
    #[serde(default)]
    pub bored_until: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartyMood {
    #[default]
    Gather,
    March,
    Fight,
    Regroup,
    /// Home, with the map.
    Retreat,
}
/// Part of a creature that is a hero.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Raider {
    /// Tiles it has seen and what was there, sorted: joins [`Town::known`] when it gets out, is lost when it dies.
    pub seen: Vec<(Tile, Rumour)>,
    pub gold: u16,
    pub going_home: bool,
    /// Doesn't look for another trap or vault before.
    pub think_at: u32,
    /// Where it stood when it last looked round.
    pub looked: Option<Tile>,
    /// Half seconds: at a trap or a vault, without any way, and without coming on.
    pub busy: u16,
    pub stuck: u16,
    pub still: u16,
    pub trap: Option<ThingId>,
    pub vault: Option<Tile>,
    pub dig: Option<Tile>,
}
