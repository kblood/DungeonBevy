//! The shape of all numbers of the game. `ug-rules` fills them in; the code of the systems contains none.

use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rules {
    pub kinds: Vec<KindRow>,
    pub rooms: BTreeMap<RoomKind, RoomRow>,
    pub spells: BTreeMap<SpellKind, SpellRow>,
    pub doors: BTreeMap<DoorKind, DeviceRow>,
    pub traps: BTreeMap<TrapKind, DeviceRow>,
    pub base: BaseRow,
}
impl Rules {
    pub fn kind(&self, id: KindId) -> &KindRow {
        &self.kinds[usize::from(id.0)]
    }
    pub fn find(&self, id: &str) -> Option<KindId> {
        self.kinds.iter().position(|k| k.id == id).map(|i| KindId(i as u8))
    }
    pub fn worker(&self) -> KindId {
        self.kinds.iter().position(|k| k.worker).map(|i| KindId(i as u8)).unwrap_or_default()
    }
    pub fn room(&self, kind: RoomKind) -> RoomRow {
        self.rooms.get(&kind).copied().unwrap_or_default()
    }
    pub fn spell(&self, kind: SpellKind) -> SpellRow {
        self.spells.get(&kind).copied().unwrap_or_default()
    }
    pub fn device(&self, what: Device) -> DeviceRow {
        match what {
            Device::Door(d) => self.doors.get(&d).copied(),
            Device::Trap(t) => self.traps.get(&t).copied(),
        }
        .unwrap_or_default()
    }
    /// Research points until this is known; 0 for known from the start.
    pub fn study(&self, what: Goods) -> u32 {
        match what {
            Goods::Room(r) => self.room(r).study,
            Goods::Spell(s) => self.spell(s).study,
            Goods::Device(d) => self.device(d).study,
        }
    }
    /// A value at level 1, grown to a level.
    pub fn grown(&self, kind: KindId, value: i32, level: u8) -> i32 {
        value + value * i32::from(self.kind(kind).grows) * i32::from(level.max(1) - 1) / 1000
    }
    /// How strong a healthy fighter is. Add them up to compare groups: with 1.2 times the sum one wins nearly always.
    pub fn strength(&self, kind: KindId, level: u8) -> u32 {
        let row = self.kind(kind);
        if row.worker {
            return 0;
        }
        let per_second = |a: &AttackRow| row.harm * a.power / 100 * a.hits.len().max(1) as i32 * HZ as i32 * 10 / a.wait.max(1) as i32;
        let blows = per_second(&row.attacks[0]).max(per_second(&row.attacks[1])) + per_second(&row.attacks[2]) / 3;
        let tough = row.health * (100 + i32::from(row.armour)) / 100;
        self.grown(kind, (i64::from(tough) * i64::from(blows) / 10).isqrt() as i32, level) as u32
    }
}

/// Damage kinds of art/forge.py.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Element {
    #[default]
    Physical,
    Fire,
    Cold,
    Poison,
    /// Also "arcane".
    Magic,
    Shadow,
    Holy,
    /// Only the effect counts.
    None,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AttackKind {
    /// Hits the foe; with a radius also others in front (half harm).
    #[default]
    Melee,
    /// Sends a [`ThingKind::Shot`]; with a radius it bursts.
    Projectile,
    /// Everybody in front, `reach` long and `radius` wide at its end.
    Cone,
    /// Everybody within `radius` of the aim; reach 0 is round itself.
    Area,
    /// A line held to one foe.
    Beam,
    /// On itself.
    OnSelf,
    /// Jumps to the foe, then hits there.
    Leap,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AttackRow {
    pub label: String,
    pub kind: AttackKind,
    pub element: Element,
    pub status: Option<Status>,
    /// Ticks the status lasts.
    pub lasts: u32,
    /// Hundredths of [`KindRow::harm`] for each hit.
    pub power: i32,
    /// Ticks after the beginning at which it hits.
    pub hits: Vec<u16>,
    /// Ticks of the clip: so long the creature stands still.
    pub length: u16,
    /// Parts, from edge to edge of the two bodies.
    pub reach: i32,
    /// Parts.
    pub radius: i32,
    /// Ticks until it can be used again.
    pub wait: u32,
    /// From this level on.
    pub level: u8,
}
/// Things only some kinds do. The lane that answers is in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trick {
    /// Becomes two at half health, each with half of it, once (fight).
    Splits,
    /// Its special makes boneguards of the corpses near (fight).
    RaisesDead,
    /// Its special takes it out of reach for a moment (fight).
    Dives,
    /// Its special puts it a few tiles away from its foe (fight).
    Blinks,
    /// Heals friends with its special before it fights (fight).
    Heals,
    /// Its special brings nearby friends (fight).
    CallsGang,
    /// Comes through the gate as so many (rooms).
    Gang(u8),
    /// Takes gold from vaults and runs (invade, fight).
    Steals,
    /// Builds and repairs traps in the forge at double speed (craft).
    Tinkers,
    /// Digs its own way, also through fortified walls (invade). Its keg breaks them (fight). At home it helps with what is marked (work).
    Tunnels,
    /// Traps don't see it, and it takes them apart (craft, invade; for a keeper: fight).
    Disarms,
    BreaksDoors,
    PassesDoors,
    /// Chooses casters first (fight).
    HuntsCasters,
    /// Stands watch in vaults (life).
    GuardsVault,
    /// Leads a party (invade). Those who train beside it learn more (life).
    Leads,
    /// Friends near never run (fight).
    Heartens,
    /// Only one for each keeper (rooms).
    Unique,
    /// Doesn't come through the gate, only out of the crypt or by magic (rooms).
    OnlyRises,
    /// Eats no food, takes no wage.
    NeedsNothing,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct KindRow {
    /// File name in assets/creatures, key for texts.
    pub id: String,
    pub worker: bool,
    pub hero: bool,
    /// At level 1; each level adds `grows` thousandths to health and harm.
    pub health: i32,
    pub harm: i32,
    pub grows: u16,
    /// Harm is divided by (100 + armour) hundredths; not for Magic, Shadow and Holy.
    pub armour: u8,
    /// Parts per tick, see [`speed`].
    pub speed: i32,
    /// Half its width in parts.
    pub radius: i32,
    /// Tiles.
    pub sight: u8,
    pub fireproof: bool,
    pub flies: bool,
    /// Runs when health is under so many hundredths.
    pub flees: u8,
    /// Points per tick on earth.
    pub dig: u16,
    pub carries: u16,
    /// Ticks from sated to starving, and from rested to worn out. 0 for never.
    pub eats: u32,
    pub sleeps: u32,
    pub pay: u32,
    /// Hundredths of the usual speed at the dummy, the desk and the anvil; 0 can't.
    pub train: u16,
    pub study: u16,
    pub craft: u16,
    /// Room it likes best: works and rests there with pleasure.
    pub likes: Option<RoomKind>,
    /// Bad neighbours.
    pub dislikes: Vec<KindId>,
    /// Good company.
    #[serde(default)]
    pub friends: Vec<KindId>,
    /// What it wants to see before it comes through a gate: room and tiles.
    pub wants: Vec<(RoomKind, u16)>,
    /// How likely it is among those who would come; 0 never.
    pub common: u16,
    pub tricks: Vec<Trick>,
    /// In the order of [`Slot`].
    pub attacks: [AttackRow; 3],
}
impl KindRow {
    pub fn has(&self, trick: Trick) -> bool {
        self.tricks.contains(&trick)
    }
    pub fn attack(&self, slot: Slot) -> &AttackRow {
        &self.attacks[slot as usize]
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct RoomRow {
    /// Gold for each tile.
    pub cost: u32,
    pub study: u32,
    /// What a tile holds or does at full worth: gold, or thousandths of speed.
    pub per_tile: u32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct SpellRow {
    /// Whole points; [`Magic::mana`] counts tenths.
    pub mana: u32,
    pub study: u32,
    pub wait: u32,
    pub power: i32,
    /// Tiles; 0 for one creature.
    pub radius: u8,
    pub lasts: u32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct DeviceRow {
    pub cost: u32,
    /// Points of forge work.
    pub craft: u32,
    pub study: u32,
    pub health: i32,
    pub power: i32,
    pub shots: u8,
    pub wait: u32,
    /// Tiles.
    pub radius: u8,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct BaseRow {
    /// Points of digging a tile has.
    pub earth: u16,
    pub wall: u16,
    /// Points to claim a tile, to fortify one, and to set up a blueprint.
    pub claim: u16,
    pub fortify: u16,
    pub install: u16,
    /// Gold in a seam tile, and gold one worker gets out of gold and gems each second.
    pub gold_in_seam: u16,
    pub mine_gold: u16,
    pub mine_gems: u16,
    /// Health of the core, and what it gets back each second in peace.
    pub core: i32,
    pub core_heals: i32,
    /// Gold the core holds without a vault.
    pub core_gold: u32,
    pub payday: u32,
    /// Ticks between two arrivals at a gate.
    pub guest: u32,
    pub most_creatures: u16,
    pub hand: u8,
    /// Tenths of mana each second: always, and for 25 tiles.
    pub mana: u16,
    pub mana_land: u16,
    pub most_mana: u16,
    pub free_workers: u8,
    pub worker_cost: u32,
    pub worker_more: u32,
    /// Ticks one lies down before it is gone.
    pub down: u32,
    /// Experience from level n to n + 1 is n times this.
    pub xp: u32,
    pub train_xp: u16,
    /// Gold for each second of training.
    pub train_cost: u16,
    pub train_cap: u8,
    /// From there on to this level a master teaches whom the hand has dropped in the yard, for so much gold each second.
    pub master_cost: u16,
    pub master_cap: u8,
    /// Ticks until a larder tile has grown a new meal at full worth.
    pub meal: u32,
    /// Ticks until a captive without food is bones, and until one in the parlour changes sides (longer with a higher level).
    pub wither: u32,
    pub persuade: u32,
    /// Ticks until an unguarded captive breaks out.
    pub break_out: u32,
    /// First wave of heroes and time between waves.
    pub first_wave: u32,
    pub waves: u32,
}
