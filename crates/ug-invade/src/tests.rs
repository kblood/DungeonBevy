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

/// The whole game with nobody at the lantern: a wave finds or digs its way in, and nobody stands about for ever.
#[test]
fn a_whole_raid_comes_to_an_end() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("meadow", 5, &rules);
    w.town.next_wave = 40;
    let mut events = Vec::new();
    while w.tick < secs(600) && w.over.is_none() && (w.town.wave < 2 || !w.town.parties.is_empty()) {
        if w.tick == 60 {
            w.town.next_wave = u32::MAX;
        }
        events.extend(ug_sim::step(&mut w, &rules));
        if w.tick.is_multiple_of(secs(15)) {
            for p in &w.town.parties {
                println!("{}s {:?} aim {:?} dig {:?} failed {}", w.tick / HZ, p.mood, p.aim, p.dig, p.failed);
                for c in p.members.iter().filter_map(|id| w.creatures.get(*id)) {
                    let id = &rules.kind(c.kind).id;
                    println!("   {id} {:?} {:?} {:?} {:?} {:?} {}%", c.tile(), c.driver, c.act, c.walk.goal, c.walk.state, c.body.share());
                }
            }
        }
    }
    println!("end {}s over {:?} town {} {} {} {}", w.tick / HZ, w.over, w.town.knowledge, w.town.bounty, w.town.escaped, w.town.slain);
    assert!(w.over.is_some() || w.town.parties.is_empty());
    assert!(events.iter().any(|e| matches!(e, Event::Escaped(..) | Event::Downed(..) | Event::CoreHit(_))));
}
