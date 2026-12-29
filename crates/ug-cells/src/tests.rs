use super::*;
use ug_contract::testing::draw;

const ME: Keeper = Keeper(0);
const CELL: Tile = Tile { x: 2, y: 1 };

fn room(w: &mut World, kind: RoomKind, tiles: Vec<Tile>) -> RoomId {
    let id = w.rooms.add(Room { kind, owner: ME, tiles: tiles.clone(), worth: 1024, spots: tiles.clone(), fittings: Vec::new() });
    for t in tiles {
        w.map[t].room = Some(id);
    }
    id
}

/// Cells of two places on the left, a parlour of one on the right, the Ember below.
fn world() -> (World, Rules) {
    let mut w = draw(&["RRRRRRRRRRRR", "R,,,,,,,,,,R", "R,,,,,,,,,,R", "RRRRRRRRRRRR"]);
    room(&mut w, RoomKind::Cells, vec![Tile::new(1, 1), CELL]);
    w.keepers[0].core = Some(w.add_thing(ThingKind::Core { health: 100 }, Tile::new(5, 2).middle(), ME));
    (w, ug_rules::rules())
}

fn beaten(w: &mut World, rules: &Rules, kind: &str, level: u8, at: Tile) -> CreatureId {
    let id = w.add_creature(rules, Arrive { kind: rules.find(kind).unwrap(), level, keeper: HEROES, at });
    let c = w.creatures.get_mut(id).unwrap();
    c.give(Driver::Down);
    c.body.health = 0;
    id
}

/// Ticks of the cells alone; who has a goal is there at once, and healing works.
fn run(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        step(w, rules, &mut out);
        for h in std::mem::take(&mut w.asks.hurt) {
            if let Foe::Creature(id) = h.whom
                && let Some(c) = w.creatures.get_mut(id)
            {
                c.body.health = (c.body.health - h.harm).min(c.body.full);
            }
        }
        for (_, c) in w.creatures.iter_mut().filter(|(_, c)| c.driver == Driver::Captive) {
            if let Some(Goal::To(t)) = c.walk.goal {
                (c.walk.at, c.walk.state) = (t.middle(), Going::There);
            }
        }
        w.end();
    }
    out
}

#[test]
fn a_beaten_foe_is_locked_up_and_a_third_finds_no_place() {
    let (mut w, rules) = world();
    let (a, b, c) = (
        beaten(&mut w, &rules, "levyman", 1, CELL),
        beaten(&mut w, &rules, "levyman", 1, CELL),
        beaten(&mut w, &rules, "levyman", 1, CELL),
    );
    let porter = w.add_creature(&rules, Arrive { kind: rules.worker(), level: 1, keeper: ME, at: CELL });
    w.creatures.get_mut(porter).unwrap().work.drags = Some(a);
    let out = run(&mut w, &rules, 1);
    assert!(w.creatures.get(a).unwrap().captive.is_none(), "still carried");
    assert!(out.contains(&Event::Jailed(b, ME)) && out.contains(&Event::Jailed(c, ME)));
    w.creatures.get_mut(porter).unwrap().work.drags = None;
    let out = run(&mut w, &rules, 100);
    assert_eq!(out.iter().filter(|e| matches!(e, Event::Alarm(ME, _, News::CellsFull))).count(), 1);
    assert_eq!((w.keepers[0].jail.captives, w.keepers[0].jail.places_free), (2, 0));
    let (b, c) = (w.creatures.get(b).unwrap(), w.creatures.get(c).unwrap());
    assert_ne!(b.spot, c.spot);
    assert!(b.body.health > 0);
}

#[test]
fn withering_leaves_a_boneguard_of_half_the_level() {
    let (mut w, rules) = world();
    w.keepers[0].jail.rule = Fate::Wither;
    let id = beaten(&mut w, &rules, "levyman", 6, CELL);
    let out = run(&mut w, &rules, rules.base.wither * 2);
    assert!(out.iter().any(|e| matches!(e, Event::Withered { who, rises: true, .. } if *who == id)));
    assert!(w.creatures.get(id).is_none());
    assert_eq!(
        w.asks.arrive.iter().map(|a| (a.kind, a.level, a.keeper, a.at)).collect::<Vec<_>>(),
        [(rules.find("boneguard").unwrap(), 3, ME, CELL)]
    );
}

#[test]
fn persuading_needs_a_parlour_and_makes_a_friend() {
    let (mut w, rules) = world();
    let id = beaten(&mut w, &rules, "levyman", 1, CELL);
    run(&mut w, &rules, 1);
    let order = |w: &mut World, by| w.send(by, Order::Judge { captive: id, fate: Fate::Persuade });
    order(&mut w, ME);
    assert!(run(&mut w, &rules, 1).contains(&Event::Refused(ME, 0, Why::NotThere)));
    room(&mut w, RoomKind::Parlour, vec![Tile::new(9, 1)]);
    order(&mut w, Keeper(1));
    assert!(run(&mut w, &rules, 1).contains(&Event::Refused(Keeper(1), 0, Why::NotYours)));
    order(&mut w, ME);
    let out = run(&mut w, &rules, rules.base.persuade * 5 / 4 + 200);
    assert!(out.contains(&Event::Turned(id, ME)), "{:?}", w.creatures.get(id));
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.keeper, c.captive, c.driver, c.life.mood), (ME, None, Driver::Life, 500));
}

#[test]
fn an_unguarded_captive_breaks_out_and_a_guarded_one_stays() {
    let (mut w, rules) = world();
    let id = beaten(&mut w, &rules, "levyman", 1, CELL);
    let guard = w.add_creature(&rules, Arrive { kind: rules.find("goblin").unwrap(), level: 1, keeper: ME, at: Tile::new(4, 1) });
    let long = rules.base.break_out + secs(3);
    run(&mut w, &rules, long);
    assert_eq!(w.creatures.get(id).unwrap().captive.unwrap().nerve, 0);
    w.creatures.get_mut(guard).unwrap().gone = true;
    let out = run(&mut w, &rules, long);
    assert!(out.contains(&Event::BrokeOut(id, ME)) && out.contains(&Event::Alarm(ME, CELL, News::BreakOut)));
    let c = w.creatures.get(id).unwrap();
    assert!(c.captive.is_none() && c.driver == Driver::Raid && c.raid.going_home && c.body.share() >= 33);
}

#[test]
fn hollow_bones_cannot_starve() {
    let (mut w, rules) = world();
    w.keepers[0].jail.rule = Fate::Wither;
    let id = beaten(&mut w, &rules, "boneguard", 1, CELL);
    run(&mut w, &rules, 2);
    w.send(ME, Order::Judge { captive: id, fate: Fate::Wither });
    run(&mut w, &rules, 2);
    assert_eq!(w.creatures.get(id).unwrap().captive.unwrap().fate, Fate::Hold);
}

#[test]
fn the_hand_leads_to_the_parlour_and_sold_cells_hold_nobody() {
    let (mut w, rules) = world();
    room(&mut w, RoomKind::Parlour, vec![Tile::new(9, 1)]);
    let (a, b) = (beaten(&mut w, &rules, "levyman", 1, CELL), beaten(&mut w, &rules, "levyman", 1, CELL));
    run(&mut w, &rules, 2);
    w.creatures.get_mut(a).unwrap().give(Driver::Hand);
    run(&mut w, &rules, 2);
    let c = w.creatures.get_mut(a).unwrap();
    assert!(c.captive.is_some());
    c.walk.at = Tile::new(9, 1).middle();
    c.give(Driver::Captive);
    let cells: Vec<Tile> = w.rooms_of(ME, RoomKind::Cells).flat_map(|(_, r)| r.tiles.clone()).collect();
    for t in cells {
        w.map[t].room = None;
    }
    w.rooms.retain(|_, r| r.kind != RoomKind::Cells);
    let out = run(&mut w, &rules, 2);
    assert_eq!(w.creatures.get(a).unwrap().captive.unwrap().fate, Fate::Persuade);
    assert!(out.contains(&Event::BrokeOut(b, ME)) && w.creatures.get(b).unwrap().captive.is_none());
}

/// The whole game with all its neighbours.
#[test]
fn every_fate_happens_in_the_showcase() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("showcase", 5, &rules);
    let (mut jailed, mut turned, mut withered) = (0, 0, 0);
    for _ in 0..secs(240) {
        for e in ug_sim::step(&mut w, &rules) {
            match e {
                Event::Jailed(..) => jailed += 1,
                Event::Turned(..) => turned += 1,
                Event::Withered { .. } => withered += 1,
                _ => {}
            }
        }
    }
    assert!(jailed > 0 && turned > 0 && withered > 0, "{jailed} {turned} {withered}");
}
