//! Tools to make maps with: the skeleton is set by hand, the edges come from the dice.

use ug_contract::*;

pub struct Brush<'a> {
    pub w: World,
    pub rules: &'a Rules,
    pub dice: Dice,
    /// Everything is done a second time at the point opposite the middle: fair for two keepers.
    pub mirror: bool,
}
impl<'a> Brush<'a> {
    pub fn new(seed: u64, w: u8, h: u8, rules: &'a Rules) -> Brush<'a> {
        let mut world = World::new(seed, w, h);
        for cell in &mut world.map.cells {
            cell.hard = rules.base.earth;
        }
        Brush { w: world, rules, dice: Dice::at(seed, 0, Stream::Level, 0), mirror: false }
    }
    /// The tile and, with a mirror, its twin. The rock at the edge stays.
    fn spots(&self, x: i32, y: i32) -> impl Iterator<Item = Tile> + use<> {
        let (w, h) = (i32::from(self.w.map.w), i32::from(self.w.map.h));
        let twin = self.mirror.then_some((w - 1 - x, h - 1 - y));
        [Some((x, y)), twin]
            .into_iter()
            .flatten()
            .filter(move |(x, y)| (1..w - 1).contains(x) && (1..h - 1).contains(y))
            .map(|(x, y)| Tile::new(x as u8, y as u8))
    }
    pub fn put(&mut self, x: i32, y: i32, ground: Ground) {
        for t in self.spots(x, y) {
            set(&mut self.w.map[t], self.rules, ground, NOBODY);
        }
    }
    /// Corners included.
    pub fn rect(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), ground: Ground) {
        for y in y0.min(y1)..=y0.max(y1) {
            for x in x0.min(x1)..=x0.max(x1) {
                self.put(x, y, ground);
            }
        }
    }
    /// A round thing with a ragged edge. Only where there is still earth.
    pub fn blob(&mut self, (cx, cy): (i32, i32), rx: i32, ry: i32, ground: Ground) {
        let limit = rx * rx * ry * ry;
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let d = (x - cx).pow(2) * ry * ry + (y - cy).pow(2) * rx * rx;
                let inside = d * 10 <= limit * 6 || (d <= limit && self.dice.chance(600));
                if inside && self.w.map.at(x, y).is_some_and(|t| self.w.map[t].ground == Ground::Earth) {
                    self.put(x, y, ground);
                }
            }
        }
    }
    /// A small hollow, a tile this way or that, with something in it.
    pub fn cave(&mut self, (x, y): (i32, i32), find: Option<FindKind>) {
        let (x, y) = (x + self.dice.between(-1, 1), y + self.dice.between(-1, 1));
        for (dx, dy) in [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0), (1, 1), (-1, -1)] {
            if (dx, dy) == (0, 0) || self.dice.chance(750) {
                self.put(x + dx, y + dy, Ground::Path);
            }
        }
        if let Some(find) = find {
            for t in self.spots(x, y) {
                self.w.add_thing(ThingKind::Find(find), t.middle(), NOBODY);
            }
        }
    }
    /// A gate nobody owns yet. The keeper knows that it is there: it is what he digs for first.
    pub fn gate(&mut self, middle: Tile, known_to: Keeper) {
        let tiles = square(&self.w.map, middle, 1);
        room(&mut self.w, self.rules, RoomKind::Gate, NOBODY, &tiles);
        self.w.add_thing(ThingKind::Gate, middle.middle(), NOBODY);
        see(&mut self.w, known_to, middle, 2);
    }
    /// The Ember on its floor of 5 by 5, four workers and what a keeper starts with.
    pub fn base(&mut self, k: Keeper, middle: Tile) {
        let (w, rules) = (&mut self.w, self.rules);
        see(w, k, middle, 3);
        for t in square(&w.map, middle, 2) {
            set(&mut w.map[t], rules, Ground::Land, k);
        }
        let tiles = square(&w.map, middle, 1);
        room(w, rules, RoomKind::Core, k, &tiles);
        let core = w.add_thing(ThingKind::Core { health: rules.base.core }, middle.middle(), k);
        let state = w.keeper(k);
        state.plays = true;
        state.core = Some(core);
        state.craft.knows = goods().filter(|g| rules.study(*g) == 0).collect();
        state.stock = Stock {
            gold: 2500,
            room_for_gold: rules.base.core_gold,
            next_payday: rules.base.payday,
            next_guest: rules.base.guest,
            territory: 25,
            ..Stock::default()
        };
        state.magic.mana = 1000;
        for (x, y) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
            if let Some(at) = w.map.at(i32::from(middle.x) + x, i32::from(middle.y) + y) {
                w.add_creature(rules, Arrive { kind: rules.worker(), level: 1, keeper: k, at });
            }
        }
    }
}

/// Everything there is to know.
pub fn goods() -> impl Iterator<Item = Goods> {
    let rooms = RoomKind::BUILT.into_iter().map(Goods::Room);
    rooms.chain(SpellKind::ALL.into_iter().map(Goods::Spell)).chain(Device::ALL.into_iter().map(Goods::Device))
}

pub fn set(cell: &mut Cell, rules: &Rules, ground: Ground, owner: Keeper) {
    let hard = match ground {
        Ground::Earth | Ground::Gold | Ground::Gems => rules.base.earth,
        Ground::Wall => rules.base.wall,
        _ => 0,
    };
    let left = if matches!(ground, Ground::Gold | Ground::Gems) { rules.base.gold_in_seam } else { 0 };
    *cell = Cell { ground, owner, hard, left, seen: cell.seen, ..Cell::default() };
}
pub fn square(map: &Map, middle: Tile, r: i32) -> Vec<Tile> {
    let (x, y) = (i32::from(middle.x), i32::from(middle.y));
    (y - r..=y + r).flat_map(|y| (x - r..=x + r).filter_map(move |x| map.at(x, y))).collect()
}
pub fn see(w: &mut World, k: Keeper, middle: Tile, r: i32) {
    for t in square(&w.map, middle, r) {
        w.map[t].seen.set(k, true);
    }
}

/// A finished room on these tiles, as `ug-rooms` would write it. It finds the furniture again itself, since the tiles count as changed.
pub fn room(w: &mut World, rules: &Rules, kind: RoomKind, owner: Keeper, tiles: &[Tile]) -> RoomId {
    let mut tiles = tiles.to_vec();
    tiles.sort();
    let beds = matches!(kind, RoomKind::Den | RoomKind::Cells | RoomKind::Larder | RoomKind::Pool | RoomKind::GuardPost);
    let bare = matches!(kind, RoomKind::Core | RoomKind::Gate);
    let (low, high) = (tiles.first().copied().unwrap_or_default(), tiles.last().copied().unwrap_or_default());
    let fittings: Vec<Tile> = if beds || bare {
        Vec::new()
    } else {
        // Every second tile, away from the walls: always a free tile beside each.
        let inner = |t: &Tile| t.x > low.x && t.x < high.x && t.y > low.y && t.y < high.y;
        tiles.iter().copied().filter(|t| inner(t) && (t.x - low.x) % 2 == 1 && (t.y - low.y) % 2 == 1).collect()
    };
    let spots = match () {
        _ if bare => Vec::new(),
        _ if beds => tiles.clone(),
        _ => tiles.iter().copied().filter(|t| fittings.iter().any(|f| f.touches(*t))).collect(),
    };
    let id = w.rooms.add(Room { kind, owner, tiles: tiles.clone(), worth: 1024, spots, fittings });
    let ground = if owner == NOBODY { Ground::Path } else { Ground::Land };
    for t in &tiles {
        set(&mut w.map[*t], rules, ground, owner);
        w.map[*t].room = Some(id);
    }
    w.changed.extend(tiles);
    id
}
