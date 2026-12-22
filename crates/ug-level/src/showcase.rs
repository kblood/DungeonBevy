//! A finished dungeon with every room, door and trap in it, for looking at.

use crate::{
    paint::{self, Brush},
    story,
};
use ug_contract::{RoomKind as R, *};

const ME: Keeper = Keeper(0);
/// First wave, and from wave to wave: shorter than in a real game.
const FIRST: u32 = secs(45);
const BETWEEN: u32 = secs(90);

/// Room, north-west corner, size, and its opening towards the corridor.
const ROOMS: [(R, (u8, u8), (u8, u8), (u8, u8)); 14] = [
    (R::DrillYard, (8, 11), (4, 4), (9, 15)),
    (R::Study, (13, 11), (4, 4), (14, 15)),
    (R::Vault, (19, 11), (5, 4), (21, 15)),
    (R::Forge, (26, 11), (4, 4), (27, 15)),
    (R::GuardPost, (31, 12), (4, 3), (32, 15)),
    (R::Larder, (8, 19), (4, 4), (9, 18)),
    (R::Cells, (26, 19), (4, 4), (27, 18)),
    (R::Parlour, (31, 19), (4, 4), (32, 18)),
    (R::Pool, (8, 24), (4, 4), (9, 28)),
    (R::WebNest, (13, 24), (4, 4), (14, 28)),
    (R::Crypt, (26, 24), (4, 4), (27, 28)),
    (R::Shrine, (31, 24), (4, 4), (32, 28)),
    (R::Den, (19, 32), (5, 5), (21, 31)),
    (R::Den, (13, 32), (4, 4), (14, 31)),
];
const DOORS: [(DoorKind, (u8, u8)); 7] = [
    (DoorKind::Iron, (35, 17)),
    (DoorKind::Rune, (21, 15)),
    (DoorKind::Wood, (14, 15)),
    (DoorKind::Iron, (27, 18)),
    (DoorKind::Wood, (32, 18)),
    (DoorKind::Wood, (21, 31)),
    (DoorKind::Rune, (27, 28)),
];
const TRAPS: [(TrapKind, (u8, u8)); 6] = [
    (TrapKind::Gong, (43, 16)),
    (TrapKind::Dart, (42, 17)),
    (TrapKind::Snap, (41, 16)),
    (TrapKind::Gas, (40, 17)),
    (TrapKind::Frost, (38, 16)),
    (TrapKind::Boulder, (37, 17)),
];
/// Where each one is found first, and its level.
const CREATURES: [(&str, R, u8); 24] = [
    ("slagmaw", R::Forge, 3),
    ("anvilhorn", R::Forge, 4),
    ("kobold", R::Forge, 2),
    ("cinderhound", R::GuardPost, 3),
    ("ironhusk", R::GuardPost, 3),
    ("gravelback", R::DrillYard, 3),
    ("graveknight", R::DrillYard, 4),
    ("goblin", R::DrillYard, 2),
    ("goblin", R::Larder, 2),
    ("goblin", R::Den, 3),
    ("rotcap", R::Larder, 2),
    ("mirebelly", R::Larder, 3),
    ("boneclerk", R::Study, 3),
    ("gloomwing", R::Study, 2),
    ("hexcrow", R::Shrine, 4),
    ("hollowregent", R::Shrine, 2),
    ("lanternjaw", R::Pool, 3),
    ("gloop", R::Pool, 2),
    ("skitterloom", R::WebNest, 3),
    ("candlewraith", R::Crypt, 3),
    ("boneguard", R::Crypt, 2),
    ("boneguard", R::Parlour, 2),
    ("chestnapper", R::Vault, 3),
    ("coilmaw", R::Den, 2),
];
const CAPTIVES: [(&str, Fate, u8, usize); 4] = [
    ("levyman", Fate::Hold, 2, 1),
    ("greenwarden", Fate::Wither, 2, 6),
    ("lockfinger", Fate::Wither, 3, 9),
    ("dawnpriest", Fate::Persuade, 3, 12),
];

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 48, 48, rules);
    // Outside: enough land for the eye, and seams to dig.
    b.blob((40, 34), 5, 4, Ground::Water);
    b.blob((6, 40), 3, 3, Ground::Lava);
    b.blob((40, 8), 3, 2, Ground::Rock);
    b.blob((30, 42), 4, 2, Ground::Gold);
    b.blob((20, 5), 4, 2, Ground::Gold);
    b.rect((13, 19), (16, 22), Ground::Gold);
    b.rect((26, 32), (29, 35), Ground::Gold);
    b.rect((28, 34), (29, 35), Ground::Gems);
    b.rect((45, 16), (46, 17), Ground::Path);
    b.base(ME, Tile::new(21, 23));
    let mut w = b.w;
    let mut floor = |(x0, y0): (u8, u8), (x1, y1): (u8, u8)| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                paint::set(&mut w.map[Tile::new(x, y)], rules, Ground::Land, ME);
            }
        }
    };
    // Two corridors, a lane between them in the west, and the hall of the Ember in the middle of both.
    floor((5, 16), (34, 17));
    floor((5, 29), (34, 30));
    floor((5, 16), (6, 30));
    floor((20, 18), (22, 20));
    floor((20, 26), (22, 28));
    // The way in: narrow at the iron door, then the traps.
    floor((35, 17), (35, 17));
    floor((36, 16), (44, 17));
    for (.., (x, y)) in ROOMS {
        floor((x, y), (x, y));
    }
    floor((9, 31), (9, 31));
    for (kind, (x, y), (wide, high), _) in ROOMS {
        let tiles: Vec<Tile> = (y..y + high).flat_map(|y| (x..x + wide).map(move |x| Tile::new(x, y))).collect();
        paint::room(&mut w, rules, kind, ME, &tiles);
    }
    let gate = Tile::new(9, 33);
    let tiles = paint::square(&w.map, gate, 1);
    paint::room(&mut w, rules, R::Gate, ME, &tiles);
    w.add_thing(ThingKind::Gate, gate.middle(), ME);
    for ((x0, y0), (x1, y1)) in [((13, 18), (16, 20)), ((26, 31), (29, 32))] {
        for t in w.map.tiles().filter(|t| (x0..=x1).contains(&t.x) && (y0..=y1).contains(&t.y)) {
            w.map[t].marked.set(ME, true);
        }
    }
    for t in w.map.tiles() {
        let mine = |t: Tile| w.map[t].owner == ME && w.map[t].ground == Ground::Land;
        if w.map[t].ground == Ground::Earth && !w.map[t].marked.has(ME) && w.map.around(t).any(mine) {
            paint::set(&mut w.map[t], rules, Ground::Wall, ME);
        }
        w.map[t].seen.set(ME, true);
    }
    for (kind, (x, y)) in DOORS {
        let at = Tile::new(x, y);
        w.map[at].latch = Latch::Shut;
        w.add_thing(ThingKind::Door { kind, health: rules.device(Device::Door(kind)).health }, at.middle(), ME);
    }
    for (kind, (x, y)) in TRAPS {
        let row = rules.device(Device::Trap(kind));
        let trap = ThingKind::Trap { kind, health: row.health, shots: row.shots, ready_at: 0 };
        w.add_thing(trap, Tile::new(x, y).middle(), ME);
    }
    for (gold, x, y) in [(80, 13, 17), (60, 15, 17), (90, 28, 30), (40, 24, 16)] {
        w.add_thing(ThingKind::Gold(gold), Tile::new(x, y).middle(), ME);
    }
    people(&mut w, rules);
    let vault = w.worth_of(ME, R::Vault) * rules.room(R::Vault).per_tile;
    let land = w.map.cells.iter().filter(|c| c.owner == ME && c.ground == Ground::Land).count() as u32;
    let state = w.keeper(ME);
    state.craft.knows = paint::goods().collect();
    state.stock.room_for_gold = rules.base.core_gold + vault;
    state.stock.gold = state.stock.room_for_gold * 4 / 5;
    state.stock.territory = land;
    state.magic.mana = u32::from(rules.base.most_mana) / 2;
    (state.jail.captives, state.jail.places_free) = (4, 4);
    w.town.entrance = Some(Tile::new(46, 16));
    w.town.next_wave = FIRST;
    // Old acquaintances: the first party is already more than two boys with spears.
    w.town.bounty = 250;
    // Land forgets the list of changed tiles before rooms reads it, so a corner of each room is still dark and seen in the first tick:
    // that makes it a changed tile, and rooms finds the whole room again.
    let corners: Vec<Tile> = w.rooms.iter().filter_map(|(_, r)| r.tiles.first().copied()).collect();
    for at in corners {
        w.map[at].seen.set(ME, false);
        w.asks.land.push(LandAsk::See { at, radius: 1, by: ME });
    }
    story::say(&mut w.story, vec![When::After(secs(2))], "hint.showcase");
    story::finds(&mut w.story);
    w
}

fn people(w: &mut World, rules: &Rules) {
    for (x, y) in [(12, 17), (25, 30)] {
        w.add_creature(rules, Arrive { kind: rules.worker(), level: 2, keeper: ME, at: Tile::new(x, y) });
    }
    for (i, (id, room, level)) in CREATURES.into_iter().enumerate() {
        let Some(kind) = rules.find(id) else { continue };
        let tiles = w.rooms_of(ME, room).next().map(|r| r.1.tiles.clone()).unwrap_or_default();
        // Three or four go into one room: a step of five tiles keeps them apart.
        let Some(at) = tiles.get((i * 5 + 1) % tiles.len().max(1)).copied() else { continue };
        w.add_creature(rules, Arrive { kind, level, keeper: ME, at });
    }
    let cells = w.rooms_of(ME, R::Cells).next().map(|r| r.1.tiles.clone()).unwrap_or_default();
    for (id, fate, level, place) in CAPTIVES {
        let (Some(kind), Some(at)) = (rules.find(id), cells.get(place).copied()) else { continue };
        let id = w.add_creature(rules, Arrive { kind, level, keeper: HEROES, at });
        if let Some(c) = w.creatures.get_mut(id) {
            c.give(Driver::Captive);
            c.spot = Some(at);
            c.act = Act::Stand;
            c.captive = Some(Captive { of: ME, fate, since: 0, done: 0, ticks: 0, nerve: 0 });
            c.body.health = c.body.full / 2;
        }
    }
    // One who was just beaten, and waits for a worker to take him along.
    if let Some(kind) = rules.find("levyman") {
        let id = w.add_creature(rules, Arrive { kind, level: 3, keeper: HEROES, at: Tile::new(30, 17) });
        if let Some(c) = w.creatures.get_mut(id) {
            c.give(Driver::Down);
            c.act = Act::Lie;
            c.body.health = 0;
            c.body.dies_at = 2 * rules.base.down;
        }
    }
}

/// `ug-invade` plans the next wave by the numbers of a real game; here it comes sooner.
pub fn step(w: &mut World) {
    let latest = w.tick + BETWEEN;
    if w.town.next_wave > latest && w.town.next_wave != u32::MAX {
        w.town.next_wave = latest;
    }
}
