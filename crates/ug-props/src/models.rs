//! Every model there is, by name. Built when it is first needed, once.

use crate::kit::Parts;
use crate::{comfort, cosy, floors, gear, gold, grim, heart, learned, marvels, plenty, stern, yard};
use ug_contract::{Device, DoorKind, RoomKind, TrapKind};

/// Numbers are variants, unless something else is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Model {
    Floor(RoomKind, u8),
    /// How badly it is hurt, 0 to 3.
    EmberHeart(u8),
    EmberCrust(u8),
    /// The owner.
    EmberRing(u8),
    EmberShard(u8),
    GateHole,
    GateArch,
    Mote(u8),
    Fire(u8),
    Brazier,
    /// How high, 1 to 5; and variant.
    Heap(u8, u8),
    Chest(bool),
    /// 0 to 2 by size.
    Loose(u8),
    /// Row of `FindKind`.
    Find(u8),
    /// Variant, and whether somebody lives there.
    Bed(u8, bool),
    StrawPile(u8),
    Mushrooms(u8),
    Roots(u8),
    Stores(u8),
    Pot,
    Meal(u8),
    Dummy(u8),
    Rack(u8),
    Desk(u8),
    Books(u8),
    Shelf(u8),
    FloatingCandle(u8),
    GuardTable,
    Stool,
    /// The owner.
    Spears(u8),
    Chair,
    Feather,
    FeatherStand,
    Forms(u8),
    Furnace,
    Anvil(u8),
    Bellows,
    BellowsLid,
    Chains(u8),
    Coal,
    PoolRim,
    PoolSteps,
    Lily(u8),
    Cocoon(u8),
    Spindle,
    CornerWeb,
    Idol,
    Candles(u8),
    /// 0 to 2 a small heap, 3 stacked.
    Bones(u8),
    Coffin(u8),
    Grave(u8),
    GreenLamp,
    Bars,
    CellGate,
    /// Variant, and whether somebody sits there.
    Pallet(u8, bool),
    Shackles,
    /// Against a wall; shut.
    Cage(bool, bool),
    Window,
    Keys,
    Forgotten,
    TickleStand,
    TickleRotor,
    Maiden,
    Clock,
    Pendulum,
    RoundTable(u8),
    ParlourLamp,
    Gramophone,
    Record,
    SurpriseBox,
    Surprise,
    Portrait(u8),
    Rug(u8),
    Hams(u8),
    Pantry(u8),
    Sacks(u8),
    Target(u8),
    YardPiece(u8),
    ForgePiece(u8),
    /// The owner.
    Arms(u8),
    Crates(u8),
    BellFrame,
    Bell,
    Bullion(u8),
    Orrery,
    OrreryArms(u8),
    Lectern,
    /// Which sides have a rim, in bits, and variant.
    PoolTile(u8, u8),
    Ripples(u8),
    Fountain,
    Jet,
    Duck,
    Puff(u8),
    WallWeb(u8),
    SilkMound,
    Eggs,
    SilkPost(u8),
    Pillar(u8),
    Drape,
    Incense,
    Skulls(u8),
    Socks(u8),
    GateVeil,
    GateStone(u8),
    DoorFrame(DoorKind),
    DoorLeaf(DoorKind),
    Wound(DoorKind, u8),
    Eyes(bool),
    Lock,
    TrapBase(TrapKind),
    TrapMove(TrapKind),
    Drawing(Device),
    Site,
    /// 0 to do, 1 forged, 2 set up.
    Tick(u8),
}
impl Model {
    pub fn build(self) -> Parts {
        use Model::*;
        match self {
            Floor(kind, nr) => floors::floor(kind, nr),
            EmberHeart(worn) => heart::ember_heart(worn),
            EmberCrust(worn) => heart::ember_crust(worn),
            EmberRing(owner) => heart::ember_ring(owner),
            EmberShard(nr) => heart::ember_shard(nr),
            GateHole => heart::gate_hole(),
            GateArch => heart::gate_arch(),
            Mote(nr) => heart::mote(nr),
            Fire(nr) => heart::fire_drop(nr),
            Brazier => learned::brazier(),
            Heap(full, nr) => gold::heap(full, nr),
            Chest(open) => gold::chest(open),
            Loose(size) => gold::loose(size),
            Find(kind) => gold::find(kind),
            Bed(nr, used) => cosy::bed(nr, used),
            StrawPile(nr) => cosy::straw_pile(nr),
            Mushrooms(nr) => cosy::mushrooms(nr),
            Roots(nr) => cosy::roots(nr),
            Stores(nr) => cosy::stores(nr),
            Pot => cosy::pot(),
            Meal(nr) => cosy::meal(nr),
            Dummy(nr) => yard::dummy(nr),
            Rack(nr) => yard::rack(nr),
            Desk(nr) => learned::desk(nr),
            Books(nr) => learned::books(nr),
            Shelf(nr) => learned::shelf(nr),
            FloatingCandle(nr) => learned::floating_candle(nr),
            GuardTable => learned::guard_table(),
            Stool => learned::stool(),
            Spears(owner) => learned::spears(owner),
            Chair => learned::chair(),
            Feather => learned::feather(),
            FeatherStand => learned::feather_stand(),
            Forms(nr) => learned::forms(nr),
            Furnace => stern::furnace(),
            Anvil(nr) => stern::anvil(nr),
            Bellows => stern::bellows(),
            BellowsLid => stern::bellows_lid(),
            Chains(nr) => stern::chains(nr),
            Coal => stern::coal(),
            PoolRim => stern::pool_rim(),
            PoolSteps => stern::pool_steps(),
            Lily(nr) => stern::lily(nr),
            Cocoon(nr) => stern::cocoon(nr),
            Spindle => stern::spindle(),
            CornerWeb => stern::corner_web(),
            Idol => grim::idol(),
            Candles(nr) => grim::candles(nr),
            Bones(nr) => grim::bones(nr),
            Coffin(nr) => grim::coffin(nr),
            Grave(nr) => grim::grave(nr),
            GreenLamp => grim::green_lamp(),
            Bars => grim::bars(),
            CellGate => grim::cell_gate(),
            Pallet(nr, busy) => grim::pallet(nr, busy),
            Shackles => grim::shackles(),
            Cage(walled, shut) => comfort::cage(walled, shut),
            Window => comfort::window(),
            Keys => comfort::keys(),
            Forgotten => comfort::forgotten(),
            TickleStand => comfort::tickle_stand(),
            TickleRotor => comfort::tickle_rotor(),
            Maiden => comfort::maiden(),
            Clock => comfort::clock(),
            Pendulum => comfort::pendulum(),
            RoundTable(nr) => comfort::round_table(nr),
            ParlourLamp => comfort::parlour_lamp(),
            Gramophone => comfort::gramophone(),
            Record => comfort::record(),
            SurpriseBox => comfort::surprise_box(),
            Surprise => comfort::surprise(),
            Portrait(nr) => comfort::portrait(nr),
            Rug(nr) => comfort::rug(nr),
            Hams(nr) => plenty::hams(nr),
            Pantry(nr) => plenty::pantry(nr),
            Sacks(nr) => plenty::sacks(nr),
            Target(nr) => plenty::target(nr),
            YardPiece(nr) => plenty::yard_piece(nr),
            ForgePiece(nr) => plenty::forge_piece(nr),
            Arms(owner) => plenty::arms(owner),
            Crates(nr) => plenty::crates(nr),
            BellFrame => plenty::bell_frame(),
            Bell => plenty::bell(),
            Bullion(nr) => plenty::bullion(nr),
            Orrery => marvels::orrery(),
            OrreryArms(nr) => marvels::orrery_arms(nr),
            Lectern => marvels::lectern(),
            PoolTile(rim, nr) => marvels::pool_tile(rim, nr),
            Ripples(nr) => marvels::ripples(nr),
            Fountain => marvels::fountain(),
            Jet => marvels::jet(),
            Duck => marvels::duck(),
            Puff(nr) => marvels::puff(nr),
            WallWeb(nr) => marvels::wall_web(nr),
            SilkMound => marvels::silk_mound(),
            Eggs => marvels::eggs(),
            SilkPost(nr) => marvels::silk_post(nr),
            Pillar(nr) => marvels::pillar(nr),
            Drape => marvels::drape(),
            Incense => marvels::incense(),
            Skulls(nr) => marvels::skulls(nr),
            Socks(nr) => marvels::socks(nr),
            GateVeil => heart::gate_veil(),
            GateStone(nr) => heart::gate_stone(nr),
            DoorFrame(kind) => gear::door_frame(kind),
            DoorLeaf(kind) => gear::door_leaf(kind),
            Wound(kind, bad) => gear::wound(kind, bad),
            Eyes(lit) => gear::eyes(lit),
            Lock => gear::lock(),
            TrapBase(kind) => gear::trap_base(kind),
            TrapMove(kind) => gear::trap_move(kind).1,
            Drawing(what) => gear::drawing(what),
            Site => gear::site(),
            Tick(state) => gear::tick(state),
        }
    }
    /// Too flat or too thin for a shadow that anybody would miss.
    pub fn flat(self) -> bool {
        use Model::*;
        matches!(
            self,
            Floor(..) | Lily(_) | CornerWeb | Site | Tick(_) | GateHole | Mote(_) | Fire(_) | FloatingCandle(_) | Shackles | EmberShard(_)
                | Window | Keys | Portrait(_) | Rug(_) | PoolTile(..) | Ripples(_) | Jet | Puff(_) | WallWeb(_) | Eggs | Pendulum | GateVeil
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Model::*;

    /// A room has twenty of these, a dungeon has twenty rooms.
    #[test]
    fn no_piece_is_too_fine() {
        let mut all = vec![GateHole, GateArch, GateVeil, Brazier, Chest(true), Chest(false), Pot, GuardTable, Chair, Furnace, Bellows, Idol];
        all.extend([GreenLamp, Window, Keys, Forgotten, TickleStand, TickleRotor, Maiden, Clock, Pendulum, ParlourLamp, Gramophone, Record]);
        all.extend([SurpriseBox, Surprise, BellFrame, Bell, Orrery, Lectern, Fountain, Jet, Duck, SilkMound, Eggs, Drape, Incense, Lock]);
        all.extend([Cage(true, true), Cage(false, false), Spindle, Feather, FeatherStand, CornerWeb, PoolSteps, PoolRim, EmberRing(0)]);
        for i in 0..4 {
            all.extend([Heap(5, i), Bed(i, true), StrawPile(i), Mushrooms(i), Roots(i), Stores(i), Meal(i), Dummy(i), Rack(i), Desk(i), Books(i)]);
            all.extend([Shelf(i), Spears(i), Forms(i), Anvil(i), Chains(i), Lily(i), Cocoon(i), Candles(i), Bones(i), Coffin(i), Grave(i)]);
            all.extend([Pallet(i, true), RoundTable(i), Portrait(i), Rug(i), Hams(i), Pantry(i), Sacks(i), Target(i), YardPiece(i), ForgePiece(i)]);
            all.extend([Arms(i), Crates(i), Bullion(i), OrreryArms(i), PoolTile(15, i), Ripples(i), Puff(i), WallWeb(i), SilkPost(i), Pillar(i)]);
            all.extend([Skulls(i), Socks(i), GateStone(i), EmberHeart(i), EmberCrust(i)]);
        }
        for kind in [DoorKind::Wood, DoorKind::Iron, DoorKind::Rune] {
            all.extend([DoorFrame(kind), DoorLeaf(kind), Wound(kind, 3), Drawing(Device::Door(kind))]);
        }
        for kind in [TrapKind::Gong, TrapKind::Dart, TrapKind::Snap, TrapKind::Gas, TrapKind::Frost, TrapKind::Boulder] {
            all.extend([TrapBase(kind), TrapMove(kind), Drawing(Device::Trap(kind))]);
        }
        let count = |m: Model| {
            let p = m.build();
            [&p.solid, &p.metal, &p.glow, &p.water, &p.ghost, &p.spark].iter().map(|s| s.places.len() / 3).sum::<usize>()
        };
        let mut fine: Vec<(usize, Model)> = all.into_iter().map(|m| (count(m), m)).filter(|(n, _)| *n > LIMIT).collect();
        fine.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        assert!(fine.is_empty(), "{fine:?}");
    }
    const LIMIT: usize = 2500;
}
