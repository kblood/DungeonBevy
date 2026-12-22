//! Maps, levels, triggers, winning and losing, and saves.
//!
//! Owner: lane `level`. Rules in its brief and docs/PLAN.md.

#![forbid(unsafe_code)]

use ug_contract::*;

/// One line of the choice in the menu. Name and description are texts with the keys `level.<key>` and `level.<key>.about`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub key: &'static str,
    /// Has a computer keeper.
    pub rival: bool,
}
pub fn levels() -> Vec<Level> {
    vec![Level { key: "meadow", rival: false }, Level { key: "neighbours", rival: true }, Level { key: "arena", rival: false }]
}

/// A new game. An unknown key gives the first level.
pub fn start(level: &str, seed: u64, rules: &Rules) -> World {
    let level = levels().into_iter().find(|l| l.key == level).unwrap_or(levels()[0]);
    let mut w = World::new(seed, 48, 48);
    w.story.level = level.key.into();
    let tiles: Vec<Tile> = w.map.tiles().collect();
    for t in &tiles {
        w.map[*t].hard = rules.base.earth;
    }
    if level.key == "arena" {
        arena(&mut w, rules);
        return w;
    }
    let mut dice = Dice::at(seed, 0, Stream::Level, 0);
    for _ in 0..14 {
        let (x, y) = (dice.between(3, 43), dice.between(3, 43));
        for (dx, dy) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2), (2, 2)] {
            if let Some(t) = w.map.at(x + dx, y + dy) {
                let cell = &mut w.map[t];
                (cell.ground, cell.left) = (Ground::Gold, rules.base.gold_in_seam);
            }
        }
    }
    // The way in for heroes, with the gate on it.
    for y in 24..47 {
        for x in 24..26 {
            w.map[Tile::new(x, y)].ground = Ground::Path;
        }
    }
    w.town.entrance = Some(Tile::new(24, 46));
    w.town.next_wave = rules.base.first_wave;
    room(&mut w, RoomKind::Gate, NOBODY, Tile::new(24, 24));
    base(&mut w, rules, Keeper(0), Tile::new(12, 34));
    if level.rival {
        base(&mut w, rules, Keeper(1), Tile::new(36, 12));
        w.keeper(Keeper(1)).computer = Some(Rival { skill: 500, ..Rival::default() });
    }
    w.links.refresh(&w.map);
    w
}

/// Both casts in one hall, for looking at them: the dungeon's side in the north, the heroes in the south.
fn arena(w: &mut World, rules: &Rules) {
    base(w, rules, Keeper(0), Tile::new(24, 8));
    for t in w.map.fill(Tile::new(24, 20), |t, _| (8..=40).contains(&t.x) && (10..=32).contains(&t.y)) {
        let cell = &mut w.map[t];
        if cell.ground != Ground::Land {
            (cell.ground, cell.owner, cell.left, cell.hard) = (Ground::Land, Keeper(0), 0, 0);
        }
        cell.seen.set(Keeper(0), true);
    }
    for hero in [false, true] {
        let kinds: Vec<KindId> =
            (0..rules.kinds.len() as u8).map(KindId).filter(|k| rules.kind(*k).hero == hero && !rules.kind(*k).worker).collect();
        for (i, kind) in kinds.into_iter().enumerate() {
            let (column, row) = ((i % 11) as u8, (i / 11) as u8);
            let (keeper, y) = if hero { (HEROES, 28 + 2 * row) } else { (Keeper(0), 15 - 2 * row) };
            w.add_creature(rules, Arrive { kind, level: 3, keeper, at: Tile::new(9 + 3 * column, y) });
        }
    }
    w.town.entrance = Some(Tile::new(24, 32));
    w.town.next_wave = u32::MAX;
    w.links.refresh(&w.map);
}

/// A 3 by 3 room that nobody builds: core or gate.
fn room(w: &mut World, kind: RoomKind, owner: Keeper, middle: Tile) {
    let mut tiles = vec![middle];
    tiles.extend(w.map.around(middle));
    tiles.sort();
    let ground = if owner == NOBODY { Ground::Path } else { Ground::Land };
    let id = w.rooms.add(Room { kind, owner, tiles: tiles.clone(), worth: 1024, spots: Vec::new(), fittings: Vec::new() });
    for t in tiles {
        let cell = &mut w.map[t];
        (cell.ground, cell.owner, cell.room, cell.left, cell.hard) = (ground, owner, Some(id), 0, 0);
    }
}

fn base(w: &mut World, rules: &Rules, k: Keeper, middle: Tile) {
    for t in w.map.fill(middle, |t, _| t.x.abs_diff(middle.x) <= 3 && t.y.abs_diff(middle.y) <= 3) {
        w.map[t].seen.set(k, true);
        if t.x.abs_diff(middle.x) <= 2 && t.y.abs_diff(middle.y) <= 2 {
            let cell = &mut w.map[t];
            (cell.ground, cell.owner, cell.left, cell.hard) = (Ground::Land, k, 0, 0);
        }
    }
    room(w, RoomKind::Core, k, middle);
    let core = w.add_thing(ThingKind::Core { health: rules.base.core }, middle.middle(), k);
    let goods = RoomKind::BUILT.map(Goods::Room).into_iter().chain(SpellKind::ALL.map(Goods::Spell)).chain(Device::ALL.map(Goods::Device));
    let state = w.keeper(k);
    state.plays = true;
    state.core = Some(core);
    state.craft.knows = goods.filter(|g| rules.study(*g) == 0).collect();
    state.stock = Stock {
        gold: 2500,
        room_for_gold: rules.base.core_gold,
        next_payday: rules.base.payday,
        next_guest: rules.base.guest,
        ..Stock::default()
    };
    state.magic.mana = 1000;
    for (x, y) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        if let Some(at) = w.map.at(i32::from(middle.x) + x, i32::from(middle.y) + y) {
            w.add_creature(rules, Arrive { kind: rules.worker(), level: 1, keeper: k, at });
        }
    }
}

/// Triggers, finds, and who has won: writes [`World::story`] and [`World::over`].
pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let _ = rules;
    let gave_up = w.orders().iter().any(|(by, order)| *by == Keeper(0) && *order == Order::GiveUp);
    if gave_up || w.core(Keeper(0)).is_none() {
        let winner = if w.state(Keeper(1)).plays { Keeper(1) } else { HEROES };
        w.over = Some(winner);
        out.push(Event::Over { winner });
    } else if w.state(Keeper(1)).plays && w.core(Keeper(1)).is_none() {
        w.over = Some(Keeper(0));
        out.push(Event::Over { winner: Keeper(0) });
    }
}

const SAVE: u32 = 1;

pub fn save(w: &World) -> Vec<u8> {
    serde_json::to_vec(&(SAVE, w)).unwrap_or_default()
}
pub fn load(bytes: &[u8]) -> Result<World, String> {
    let (version, mut w): (u32, World) = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if version != SAVE {
        return Err(format!("save of version {version}"));
    }
    w.links.closed();
    w.links.refresh(&w.map);
    Ok(w)
}
