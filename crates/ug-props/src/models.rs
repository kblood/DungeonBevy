//! Every model there is, by name. Built when it is first needed, once.

use crate::kit::Parts;
use crate::{cosy, floors, gear, gold, grim, heart, learned, stern, yard};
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
    DoorFrame(DoorKind),
    DoorLeaf(DoorKind),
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
            DoorFrame(kind) => gear::door_frame(kind),
            DoorLeaf(kind) => gear::door_leaf(kind),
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
        )
    }
}
