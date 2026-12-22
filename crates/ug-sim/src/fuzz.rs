//! A careless player: random orders in heaps, sensible ones and nonsense. Nothing may panic, and no rule of [`crate::check`] may break.
//! Deterministic: the same seed and world give the same orders.

use ug_contract::*;

pub struct Fuzz {
    me: Keeper,
}

impl Fuzz {
    pub fn new(me: Keeper) -> Fuzz {
        Fuzz { me }
    }

    /// Everything known and full purses, so that every order can also succeed.
    pub fn spoil(&self, w: &mut World) {
        let state = w.keeper(self.me);
        state.craft.knows.extend(RoomKind::BUILT.map(Goods::Room));
        state.craft.knows.extend(SpellKind::ALL.map(Goods::Spell));
        state.craft.knows.extend(Device::ALL.map(Goods::Device));
        state.stock.gold += 3000;
        state.magic.mana += 5000;
    }

    /// Before each tick. Mostly nothing or a few orders, now and then a whole heap.
    pub fn think(&self, w: &World, rules: &Rules) -> Vec<(Keeper, Order)> {
        let mut d = Dice::at(w.seed ^ 0x00F0_22ED, w.tick, Stream::Magic, 77);
        let many = match d.below(1000) {
            0..=1 => 150,
            2..=60 => 1 + d.below(6),
            _ => 0,
        };
        (0..many)
            .map(|_| {
                let by = if d.chance(20) { Keeper(d.below(9) as u8) } else { self.me };
                (by, self.order(w, rules, &mut d))
            })
            .collect()
    }

    fn tile(&self, w: &World, d: &mut Dice) -> Tile {
        match d.below(100) {
            0..=4 => Tile::new(d.below(256) as u8, d.below(256) as u8),
            5..=14 => Tile::new(d.below(w.map.w.into()) as u8, d.below(w.map.h.into()) as u8),
            15..=39 => {
                let all: Vec<Tile> = w.creatures.iter().map(|(_, c)| c.tile()).collect();
                d.pick(&all).copied().unwrap_or_default()
            }
            40..=49 => {
                let all: Vec<Tile> = w.things.iter().map(|(_, t)| t.at.tile()).collect();
                d.pick(&all).copied().unwrap_or_default()
            }
            50..=74 => {
                let all: Vec<Tile> = w.map.tiles().filter(|t| w.map[*t].owner == self.me).collect();
                d.pick(&all).copied().unwrap_or_default()
            }
            _ => {
                let core = w.core(self.me).unwrap_or_default();
                let near = |a: u8, by: i32| (i32::from(a) + by).clamp(0, 255) as u8;
                Tile::new(near(core.x, d.between(-14, 14)), near(core.y, d.between(-14, 14)))
            }
        }
    }
    fn area(&self, w: &World, d: &mut Dice) -> (Tile, Tile) {
        let from = self.tile(w, d);
        let to = if d.chance(60) {
            self.tile(w, d)
        } else {
            Tile::new(from.x.saturating_add(d.below(5) as u8), from.y.saturating_add(d.below(5) as u8))
        };
        if d.chance(200) { (to, from) } else { (from, to) }
    }
    fn creature(&self, w: &World, d: &mut Dice) -> CreatureId {
        if d.chance(50) {
            return CreatureId(d.below(5000));
        }
        let all = w.creatures.ids();
        let mine: Vec<CreatureId> = all.iter().copied().filter(|id| w.creatures.get(*id).is_some_and(|c| c.keeper == self.me)).collect();
        let own = d.chance(700) && !mine.is_empty();
        d.pick(if own { &mine } else { &all }).copied().unwrap_or_default()
    }

    fn order(&self, w: &World, rules: &Rules, d: &mut Dice) -> Order {
        match d.below(100) {
            0..=17 => {
                let (from, to) = self.area(w, d);
                Order::Mark { from, to, on: !d.chance(200) }
            }
            18..=29 => {
                let (from, to) = self.area(w, d);
                let odd = if d.chance(500) { RoomKind::Core } else { RoomKind::Gate };
                let room = if d.chance(20) { odd } else { d.pick(&RoomKind::BUILT).copied().unwrap_or(odd) };
                Order::Build { room, from, to }
            }
            30..=32 => {
                let (from, to) = self.area(w, d);
                Order::Sell { from, to }
            }
            33 => Order::Refuse { kind: KindId(d.below(rules.kinds.len() as u32 + 3) as u8), on: d.chance(300) },
            34..=43 => Order::Place { what: d.pick(&Device::ALL).copied().unwrap_or(Device::Trap(TrapKind::Dart)), at: self.tile(w, d) },
            44..=45 => Order::Remove { at: self.tile(w, d) },
            46..=47 => {
                let doors: Vec<Tile> =
                    w.things.iter().filter(|(_, t)| matches!(t.kind, ThingKind::Door { .. })).map(|(_, t)| t.at.tile()).collect();
                Order::Lock { door: d.pick(&doors).copied().unwrap_or(Tile::new(255, 3)), on: d.chance(300) }
            }
            48..=49 => Order::Study { what: Goods::Device(d.pick(&Device::ALL).copied().unwrap_or(Device::Trap(TrapKind::Dart))) },
            50..=54 => {
                let captives: Vec<CreatureId> = w.creatures.iter().filter(|(_, c)| c.captive.is_some()).map(|(id, _)| id).collect();
                let captive = d.pick(&captives).copied().unwrap_or(CreatureId(d.below(400)));
                Order::Judge { captive, fate: Fate::ALL[d.below(3) as usize] }
            }
            55 => Order::CellRule { fate: Fate::ALL[d.below(3) as usize] },
            56..=65 => Order::PickUp { creature: self.creature(w, d) },
            66..=67 => {
                let ids = w.things.ids();
                Order::PickGold { thing: d.pick(&ids).copied().unwrap_or(ThingId(9999)) }
            }
            68..=78 => Order::Drop { at: self.tile(w, d), all: d.chance(400) },
            79..=81 => Order::Scold { creature: self.creature(w, d) },
            82..=92 => {
                let whom = if d.chance(500) { Some(self.creature(w, d)) } else { None };
                Order::Cast { spell: SpellKind::ALL[d.below(SpellKind::ALL.len() as u32) as usize], at: self.tile(w, d), whom }
            }
            93..=95 => Order::Flag { at: if d.chance(600) { None } else { Some(self.tile(w, d)) } },
            96 => Order::Release,
            _ => {
                let mut way = || (d.between(-3000, 3000) as i16, d.between(-3000, 3000) as i16);
                let (go, look) = (way(), way());
                Order::Steer(Steer { go, look, strike: d.pick(&[None, Some(Slot::A), Some(Slot::B), Some(Slot::Special)]).copied().flatten() })
            }
        }
    }
}
