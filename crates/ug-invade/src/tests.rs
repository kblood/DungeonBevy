use super::*;
use ug_contract::testing::draw;

fn hero(w: &mut World, rules: &Rules, id: &str, at: Tile) -> CreatureId {
    let kind = rules.find(id).unwrap();
    w.add_creature(rules, Arrive { kind, level: 1, keeper: HEROES, at })
}
fn tick(w: &mut World, rules: &Rules) -> Vec<Event> {
    let mut out = Vec::new();
    w.begin();
    step(w, rules, &mut out);
    out
}
fn small() -> World {
    let mut w = draw(&["RRRRRRRRR", "R..,,,,,R", "R..,,,,,R", "RRRRRRRRR"]);
    w.town.entrance = Some(Tile::new(1, 1));
    w.town.next_wave = u32::MAX;
    w
}

#[test]
fn an_escaped_hero_tells_what_he_saw() {
    let rules = ug_rules::rules();
    let mut w = small();
    let id = hero(&mut w, &rules, "levyman", Tile::new(6, 1));
    w.creatures.get_mut(id).unwrap().raid.going_home = true;
    for _ in 0..THINK {
        tick(&mut w, &rules);
    }
    assert_eq!(w.town.knowledge, 0);
    w.creatures.get_mut(id).unwrap().walk.at = Tile::new(1, 1).middle();
    let events: Vec<Event> = (0..THINK).flat_map(|_| tick(&mut w, &rules)).collect();
    assert!(events.iter().any(|e| matches!(e, Event::Escaped(who, tiles) if *who == id && *tiles > 3)));
    assert!(w.town.knowledge > 500, "{}", w.town.knowledge);
    assert_eq!(w.town.escaped, 1);
}

#[test]
fn a_party_that_vanishes_raises_the_bounty_and_tells_nothing() {
    let rules = ug_rules::rules();
    let mut w = small();
    let id = hero(&mut w, &rules, "levyman", Tile::new(6, 1));
    w.town.parties.push(Party { wave: 1, members: vec![id], came: 1, mood: PartyMood::March, ..Party::default() });
    for _ in 0..THINK {
        tick(&mut w, &rules);
    }
    w.creatures.get_mut(id).unwrap().gone = true;
    w.end();
    tick(&mut w, &rules);
    assert!(w.town.parties.is_empty());
    assert!(w.town.bounty > 0 && w.town.knowledge == 0);
    assert_eq!(w.town.slain, 1);
}

#[test]
fn a_wave_comes_in_one_by_one_as_the_hud_said() {
    let rules = ug_rules::rules();
    let mut w = small();
    w.town.next_wave = 5;
    let (left, size) = next(&w).unwrap();
    assert_eq!(left, 5);
    for _ in 0..200 {
        tick(&mut w, &rules);
        for new in std::mem::take(&mut w.asks.arrive) {
            w.add_creature(&rules, new);
        }
    }
    assert_eq!((w.town.parties.len(), w.town.wave), (1, 2));
    assert_eq!(w.town.parties[0].members.len(), usize::from(size));
    assert_eq!((w.town.beaten(), w.town.parties[0].mood), (0, PartyMood::March));
}

#[test]
fn a_thief_robs_a_vault_and_a_beaten_one_drops_it() {
    let rules = ug_rules::rules();
    let mut w = small();
    let at = Tile::new(7, 1);
    let room = Room { kind: RoomKind::Vault, owner: Keeper(0), tiles: vec![at], worth: 1024, spots: vec![], fittings: vec![] };
    w.map[at].room = Some(w.rooms.add(room));
    w.keepers[0].stock.gold = 1000;
    let id = hero(&mut w, &rules, "lockfinger", at);
    w.town.parties.push(Party { wave: 1, members: vec![id], came: 1, mood: PartyMood::March, ..Party::default() });
    for _ in 0..THINK * 7 {
        tick(&mut w, &rules);
    }
    let c = w.creatures.get_mut(id).unwrap();
    assert!(c.raid.gold > 0 && c.raid.going_home);
    let gold = c.raid.gold;
    assert_eq!(w.keepers[0].stock.gold, 1000 - u32::from(gold));
    w.creatures.get_mut(id).unwrap().give(Driver::Down);
    tick(&mut w, &rules);
    assert!(w.things.iter().any(|(_, t)| t.kind == ThingKind::Gold(gold)));
}

#[test]
fn earth_in_the_way_is_dug_and_walls_only_with_powder() {
    let who = Traveller { keeper: HEROES, fireproof: false, breaks: true };
    let w = draw(&["RRRRRR", "R.#H,R", "RRRRRR"]);
    let (from, to) = (Tile::new(1, 1), Tile::new(4, 1));
    assert_eq!(dig::tunnel(&w.map, who, from, to, false), None);
    assert_eq!(dig::tunnel(&w.map, who, from, to, true), Some(Tile::new(2, 1)));
}

/// The whole game with nobody at the lantern: the first wave finds only walls and goes home, the second brings powder.
#[test]
fn whole_raids_come_to_an_end() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("meadow", 5, &rules);
    w.town.next_wave = 40;
    let (mut sizes, mut out) = (0, 0);
    let mut events = Vec::new();
    while w.tick < secs(900) && w.over.is_none() && (w.town.wave < 3 || !w.town.parties.is_empty()) {
        match w.town.wave {
            2 => w.town.next_wave = secs(100),
            3 => w.town.next_wave = u32::MAX,
            _ => {}
        }
        for e in ug_sim::step(&mut w, &rules) {
            match e {
                Event::WaveComes { size, .. } => sizes += u16::from(size),
                Event::Escaped(..) => out += 1,
                _ => {}
            }
            events.push(e);
        }
    }
    assert!(w.over.is_some() || w.town.parties.is_empty());
    assert!(out == w.town.escaped && out <= sizes);
    assert!(events.iter().any(|e| matches!(e, Event::Downed(..) | Event::CoreHit(_))));
}

/// The hook of the game: the town has heard of a short way that is shut now, so that is where they go, and there they find out.
#[test]
fn a_wrong_map_leads_them_astray() {
    let rules = ug_rules::rules();
    // The short way along the top is known, and fallen in at 6,1; nobody has told of the long one along the bottom.
    let mut w = draw(&[
        "RRRRRRRRRRRRRR",
        "R.....#......R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R.RRRRRRRRRR.R",
        "R............R",
        "RRRRRRRRRRRRRR",
    ]);
    w.town.entrance = Some(Tile::new(1, 5));
    w.town.next_wave = u32::MAX;
    let core = Tile::new(12, 1);
    w.map[core].room =
        Some(w.rooms.add(Room { kind: RoomKind::Core, owner: Keeper(0), tiles: vec![core], worth: 1024, spots: vec![], fittings: vec![] }));
    // The drawing has a rival, but without an Ember it has lost at once.
    w.keepers[1].plays = false;
    w.keepers[0].core = Some(w.add_thing(ThingKind::Core { health: 4000 }, core.middle(), Keeper(0)));
    w.town.known = vec![Rumour::Unknown; w.map.cells.len()];
    for t in (1..=8).map(|y| Tile::new(1, y)).chain((1..12).map(|x| Tile::new(x, 1))) {
        let nr = w.map.nr(t);
        w.town.known[nr] = Rumour::Floor;
    }
    let nr = w.map.nr(core);
    w.town.known[nr] = Rumour::Room(RoomKind::Core);
    let id = hero(&mut w, &rules, "levyman", Tile::new(1, 7));
    w.town.parties.push(Party { wave: 1, members: vec![id], came: 1, mood: PartyMood::March, strength: 1, ..Party::default() });
    let (mut lost, mut far) = (None, 0);
    for _ in 0..secs(90) {
        let news = ug_sim::step(&mut w, &rules);
        if news.iter().any(|e| matches!(e, Event::Whim { what: Whim::Astray, .. })) {
            lost = lost.or(Some(w.creatures.get(id).unwrap().tile()));
        }
        let Some(c) = w.creatures.get(id) else { break };
        far = far.max(if lost.is_some() { c.tile().y } else { 0 });
    }
    let lost = lost.expect("he finds out that the map is wrong");
    assert!(lost.y < 7, "he believed in the short way: {lost:?}");
    assert!(far >= 9, "and then he looks for another one");
}

#[test]
fn a_fallen_keepers_core_is_no_target() {
    let rules = ug_rules::rules();
    let chairs = (0..4).map(|k| ug_level::Chair { keeper: Keeper(k), side: k, computer: None }).collect();
    let setup = ug_level::Setup { land: "corners".into(), seed: 2, difficulty: Difficulty::Normal, raids: true, goal: 0, chairs };
    let mut w = ug_level::start_company(&setup, &rules);
    assert!(party::core_of(&w, Keeper(1)).is_some());
    w.send(Keeper(1), Order::GiveUp);
    let mut out = Vec::new();
    w.begin();
    ug_level::step(&mut w, &rules, &mut out);
    w.end();
    assert!(!w.state(Keeper(1)).plays);
    assert!(party::core_of(&w, Keeper(1)).is_none() && party::core_of(&w, Keeper(0)).is_some());
}
