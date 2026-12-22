//! Both casts meet in one lit hall, for looking at them. Whoever is losing gets fresh ones, so that it never ends.

use crate::paint::{self, Brush};
use ug_contract::*;

const ME: Keeper = Keeper(0);
/// The hall: 24 by 18.
const LOW: Tile = Tile::new(6, 8);
const HIGH: Tile = Tile::new(29, 25);
pub const MIDDLE: Tile = Tile::new(17, 16);
const NORTH_DOORS: [Tile; 2] = [Tile::new(10, 5), Tile::new(25, 5)];
const SOUTH_DOOR: Tile = Tile::new(17, 28);
/// Fresh ones come this often, so many at once, up to so many on a side.
const FRESH: u32 = secs(40);
const AT_ONCE: usize = 7;
const MOST: usize = 24;
/// Under this many even the winning side gets some.
const FEW: usize = 8;

pub fn make(seed: u64, rules: &Rules) -> World {
    let mut b = Brush::new(seed, 36, 32, rules);
    b.rect((1, 1), (34, 30), Ground::Rock);
    b.base(ME, Tile::new(17, 4));
    let mut w = b.w;
    for id in w.creatures.ids() {
        if let Some(c) = w.creatures.get_mut(id) {
            c.gone = true;
        }
    }
    w.creatures.retain(|_, c| !c.gone);
    // The dungeon's half is its own floor, the heroes come over bare ground.
    for y in LOW.y..=HIGH.y {
        for x in LOW.x..=HIGH.x {
            let (ground, owner) = if y <= MIDDLE.y { (Ground::Land, ME) } else { (Ground::Path, NOBODY) };
            paint::set(&mut w.map[Tile::new(x, y)], rules, ground, owner);
        }
    }
    let mut four = |x: u8, y: u8, ground, owner| {
        for (x, y) in [(x, y), (35 - x, y), (x, 33 - y), (35 - x, 33 - y)] {
            paint::set(&mut w.map[Tile::new(x, y)], rules, ground, owner);
        }
    };
    // Pillars, a pool in each corner and an ember glow in the sides: marks for the eye, out of the way of the rows.
    four(8, 16, Ground::Wall, ME);
    four(14, 16, Ground::Wall, ME);
    for (x, y) in [(6, 8), (7, 8), (6, 9)] {
        four(x, y, Ground::Water, NOBODY);
    }
    for y in 14..=16 {
        four(6, y, Ground::Lava, NOBODY);
    }
    for door in NORTH_DOORS {
        for y in door.y..LOW.y {
            paint::set(&mut w.map[Tile::new(door.x, y)], rules, Ground::Land, ME);
        }
    }
    for y in HIGH.y + 1..=SOUTH_DOOR.y {
        for x in [SOUTH_DOOR.x, SOUTH_DOOR.x + 1] {
            paint::set(&mut w.map[Tile::new(x, y)], rules, Ground::Path, NOBODY);
        }
    }
    // Fortified all round, behind it only rock: no worker and no powderbeard gets to the Ember.
    for t in w.map.tiles() {
        let hall = |t: Tile| (LOW.x - 1..=HIGH.x + 1).contains(&t.x) && (LOW.y - 1..=HIGH.y + 1).contains(&t.y);
        if hall(t) && w.map[t].ground == Ground::Rock {
            paint::set(&mut w.map[t], rules, Ground::Wall, ME);
        }
        w.map[t].seen.set(ME, true);
    }
    let cast = |hero: bool| -> Vec<KindId> {
        let mut kinds: Vec<KindId> = (0..rules.kinds.len() as u8).map(KindId).filter(|k| rules.kind(*k).hero == hero).collect();
        // The broadest stand at the back, where one still sees them.
        kinds.sort_by_key(|k| (rules.kind(*k).radius, *k));
        kinds
    };
    for (i, kind) in cast(false).into_iter().enumerate() {
        let at = Tile::new(7 + 2 * (i % 11) as u8, 12 - 2 * (i / 11) as u8);
        w.add_creature(rules, Arrive { kind, level: 3, keeper: ME, at });
    }
    let mut members = Vec::new();
    // Two of each but the marshal: against a cast of the dungeon that lasts about a minute.
    let heroes = cast(true).into_iter().flat_map(|k| vec![k; if rules.kind(k).has(Trick::Unique) { 1 } else { 2 }]);
    for (i, kind) in heroes.enumerate() {
        let at = Tile::new(10 + 2 * (i % 8) as u8, 19 + 2 * (i / 8) as u8);
        let id = w.add_creature(rules, Arrive { kind, level: 3, keeper: HEROES, at });
        if let Some(c) = w.creatures.get_mut(id) {
            c.walk.look = Pos { x: 0, y: -ONE };
        }
        members.push(id);
    }
    w.town.parties.push(party(&w, rules, members));
    w.town.entrance = Some(SOUTH_DOOR);
    w.town.next_wave = u32::MAX;
    let stock = &mut w.keeper(ME).stock;
    (stock.next_payday, stock.next_guest) = (u32::MAX, u32::MAX);
    // Everybody to the middle, by the same order a player would give.
    w.send(ME, Order::Flag { at: Some(MIDDLE) });
    w
}

fn party(w: &World, rules: &Rules, members: Vec<CreatureId>) -> Party {
    let row = |id: &CreatureId| w.creatures.get(*id);
    let leader = members.iter().copied().find(|id| row(id).is_some_and(|c| rules.kind(c.kind).has(Trick::Leads)));
    let strength = members.iter().filter_map(row).map(|c| rules.strength(c.kind, c.level)).sum();
    Party {
        leader: leader.or(members.first().copied()),
        aim: Some(MIDDLE),
        mood: PartyMood::March,
        since: w.tick,
        strength,
        members,
        ..Party::default()
    }
}

pub fn step(w: &mut World, rules: &Rules) {
    if w.tick % secs(1) == 7 {
        keep_fresh(w);
        aim(w);
    }
    if !w.tick.is_multiple_of(FRESH) {
        return;
    }
    w.send(ME, Order::Flag { at: Some(MIDDLE) });
    // Number and strength of each side.
    let mut sides = [(0usize, 0u32); 2];
    for (_, c) in w.creatures.iter().filter(|(_, c)| c.about()) {
        let side = &mut sides[usize::from(c.keeper == HEROES)];
        side.0 += 1;
        side.1 += rules.strength(c.kind, c.level) * c.body.share() as u32 / 100;
    }
    let goal = sides[0].1.max(sides[1].1).max(1);
    let mut dice = w.dice(Stream::Level, 7);
    for (i, (count, strength)) in sides.into_iter().enumerate() {
        let hero = i == 1;
        let kinds: Vec<KindId> = (0..rules.kinds.len() as u8)
            .map(KindId)
            .filter(|k| {
                let row = rules.kind(*k);
                let there = || w.creatures.iter().any(|(_, c)| c.kind == *k && !c.gone);
                row.hero == hero && !row.worker && !(row.has(Trick::Unique) && there())
            })
            .collect();
        let (mut count, mut strength) = (count, strength);
        let mut chosen: Vec<KindId> = Vec::new();
        for n in 0..AT_ONCE {
            if count >= MOST || (strength >= goal && count >= FEW) {
                break;
            }
            // Not the same one twice in a group.
            let Some(kind) = (0..4).filter_map(|_| dice.pick(&kinds).copied()).find(|k| !chosen.contains(k)) else { break };
            chosen.push(kind);
            let level = dice.between(2, 4) as u8;
            let (keeper, at) = if hero {
                (HEROES, Tile::new(SOUTH_DOOR.x + (n % 2) as u8, SOUTH_DOOR.y - (n / 2 % 3) as u8))
            } else {
                (ME, Tile::new(NORTH_DOORS[n % 2].x, NORTH_DOORS[n % 2].y + (n / 2 % 3) as u8))
            };
            w.asks.arrive.push(Arrive { kind, level, keeper, at });
            count += 1;
            strength += rules.strength(kind, level);
        }
    }
}

/// There are no beds and no larder here: nobody shall think of them, or leave.
fn keep_fresh(w: &mut World) {
    for (_, c) in w.creatures.iter_mut().filter(|(_, c)| c.keeper == ME) {
        (c.life.hunger, c.life.tired, c.life.bored) = (0, 0, 0);
        c.life.mood = c.life.mood.max(600);
    }
}

/// `ug-invade` makes a party of fresh heroes; they shall come to the hall, not look for an Ember behind the rock.
fn aim(w: &mut World) {
    for p in w.town.parties.iter_mut().filter(|p| p.wave == 0) {
        p.aim = Some(MIDDLE);
    }
}
