use crate::step;
use ug_contract::{testing::draw, *};

const ME: Keeper = Keeper(0);

fn room(w: &mut World, kind: RoomKind, tiles: &[(u8, u8)]) {
    let mut tiles: Vec<Tile> = tiles.iter().map(|t| Tile::new(t.0, t.1)).collect();
    tiles.sort();
    let id = w.rooms.add(Room { kind, owner: ME, tiles: tiles.clone(), worth: 1024, spots: tiles.clone(), fittings: Vec::new() });
    tiles.into_iter().for_each(|t| w.map[t].room = Some(id));
}
fn hall() -> (World, Rules) {
    let mut w = draw(&["RRRRRRRRRR", "R,,,,,,,,R", "R,,,,,,,,R", "R,,,,,,,,R", "RRRRRRRRRR"]);
    w.keeper(ME).stock.gold = 1000;
    room(&mut w, RoomKind::Den, &[(1, 1), (2, 1)]);
    room(&mut w, RoomKind::Larder, &[(8, 1)]);
    (w, ug_rules::rules())
}
fn add(w: &mut World, rules: &Rules, id: &str, x: u8, y: u8) -> CreatureId {
    w.add_creature(rules, Arrive { kind: rules.find(id).unwrap(), level: 1, keeper: ME, at: Tile::new(x, y) })
}
/// Life with the simplest of all walkers in place of `ug-land`: a tile every eight ticks.
fn live(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        step(w, rules, &mut out);
        w.asks.hurt.clear();
        for id in w.creatures.ids() {
            let c = w.creatures.get(id).unwrap();
            let (from, who) = (c.tile(), c.traveller(rules));
            let Some(Goal::To(to)) = c.walk.goal else { continue };
            let way = if w.turn_of(id.0, 8) { way_to(&w.map, &w.links, who, from, to) } else { continue };
            let c = w.creatures.get_mut(id).unwrap();
            match way {
                None => c.walk.state = Going::NoWay,
                Some(way) => {
                    c.walk.at = way.tiles.get(1).unwrap_or(&to).middle();
                    c.walk.state = if c.tile() == to { Going::There } else { Going::Walking };
                }
            }
        }
        w.end();
    }
    out
}

#[test]
fn a_guest_comes_takes_a_bed_and_sleeps_in_it_when_tired() {
    let (mut w, rules) = hall();
    w.asks.arrive.push(Arrive { kind: rules.find("rotcap").unwrap(), level: 2, keeper: ME, at: Tile::new(5, 3) });
    let out = live(&mut w, &rules, secs(20));
    let (id, c) = w.creatures.iter().next().unwrap();
    assert!(out.contains(&Event::Came(id, ME)));
    assert_eq!(c.level, 2);
    let bed = c.life.bed.expect("a bed");
    w.creatures.get_mut(id).unwrap().life.tired = 960;
    live(&mut w, &rules, secs(20));
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.act, c.tile(), c.spot), (Act::Sleep, bed, Some(bed)));
    live(&mut w, &rules, secs(40));
    assert!(w.creatures.get(id).unwrap().life.tired < 100);
}

#[test]
fn two_hungry_ones_and_one_meal() {
    let (mut w, rules) = hall();
    let ids = [add(&mut w, &rules, "rotcap", 3, 2), add(&mut w, &rules, "gravelback", 4, 2)];
    ids.iter().for_each(|id| w.creatures.get_mut(*id).unwrap().life.hunger = 900);
    w.add_thing(ThingKind::Food, Tile::new(8, 1).middle(), ME);
    live(&mut w, &rules, secs(30));
    let sated = ids.iter().filter(|id| w.creatures.get(**id).unwrap().life.hunger < 200).count();
    assert_eq!((sated, w.things.len()), (1, 0));
}

#[test]
fn the_yard_makes_stronger_up_to_a_level_and_costs_gold() {
    let (mut w, mut rules) = hall();
    room(&mut w, RoomKind::DrillYard, &[(6, 3), (7, 3)]);
    (rules.base.xp, rules.base.train_cap) = (20, 3);
    let id = add(&mut w, &rules, "gravelback", 5, 3);
    let full = w.creatures.get(id).unwrap().body.full;
    let out = live(&mut w, &rules, secs(200));
    let c = w.creatures.get(id).unwrap();
    assert_eq!(c.level, 3);
    assert!(c.body.full > full && c.body.health == c.body.full);
    assert_eq!(out.iter().filter(|e| **e == Event::LevelUp(id)).count(), 2);
    assert!(w.state(ME).stock.gold < 1000);
}

#[test]
fn dropped_in_the_study_it_studies_and_the_flag_calls_it_away() {
    let (mut w, rules) = hall();
    room(&mut w, RoomKind::Study, &[(5, 1), (6, 1)]);
    let id = add(&mut w, &rules, "boneclerk", 5, 1);
    w.asks.mood.push((id, Mood::Dropped));
    live(&mut w, &rules, secs(5));
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.act, c.life.plan), (Act::Study, Plan::Study));
    assert!(c.spot.is_some());
    w.keeper(ME).magic.flag = Some(Tile::new(2, 3));
    live(&mut w, &rules, secs(12));
    let c = w.creatures.get(id).unwrap();
    assert!(c.life.plan == Plan::Rally && c.life.there && c.tile().far(Tile::new(2, 3)) < 40);
}

#[test]
fn unpaid_three_times_it_warns_and_then_walks_out_of_the_gate() {
    let (mut w, rules) = hall();
    room(&mut w, RoomKind::Gate, &[(8, 3)]);
    w.keeper(ME).stock.gold = 0;
    let id = add(&mut w, &rules, "rotcap", 3, 2);
    let life = &mut w.creatures.get_mut(id).unwrap().life;
    (life.owed, life.missed) = (90, 3);
    let out = live(&mut w, &rules, secs(30));
    assert!(out.contains(&Event::Whim { who: id, what: Whim::Warn, whom: None }) && !w.creatures.is_empty(), "it warns first");
    let out = live(&mut w, &rules, secs(50));
    assert!(out.contains(&Event::Left(id, ME)));
    assert!(w.creatures.is_empty());
}

#[test]
fn furious_behind_walls_it_still_does_something() {
    let mut w = draw(&["RRRRRR", "R,,,,R", "RRRRRR"]);
    let rules = ug_rules::rules();
    let id = add(&mut w, &rules, "goblin", 2, 1);
    let life = &mut w.creatures.get_mut(id).unwrap().life;
    (life.hunger, life.tired, life.mood, life.angry_since) = (1000, 300, 0, 1);
    let mut acts = Vec::new();
    for _ in 0..60 {
        live(&mut w, &rules, secs(2));
        let c = w.creatures.get(id).unwrap();
        assert!(c.life.think_at <= w.tick + secs(3) || c.life.until > w.tick);
        acts.push(c.act);
    }
    acts.sort_by_key(|a| format!("{a:?}"));
    acts.dedup();
    assert!(acts.len() >= 2, "{acts:?}");
}

#[test]
fn a_full_house_is_quick_and_nobody_shares_a_place() {
    let row = |i: u8| if i == 0 || i == 47 { "R".repeat(48) } else { format!("R{}R", ",".repeat(46)) };
    let rows: Vec<String> = (0..48).map(row).collect();
    let mut w = draw(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    let rules = ug_rules::rules();
    w.keeper(ME).stock.gold = 100_000;
    for (i, kind) in RoomKind::BUILT.into_iter().enumerate() {
        let (x, y) = (3 + 10 * (i as u8 % 4), 3 + 10 * (i as u8 / 4));
        let tiles: Vec<(u8, u8)> = (0..36).map(|n| (x + n % 6, y + n / 6)).collect();
        room(&mut w, kind, &tiles);
    }
    let kinds: Vec<&str> = rules.kinds.iter().filter(|k| !k.worker).map(|k| k.id.as_str()).collect();
    for i in 0..150_u8 {
        add(&mut w, &rules, kinds[usize::from(i) % kinds.len()], 2 + i % 40, 40 + i / 40);
    }
    let (mut spent, mut out) = (std::time::Duration::ZERO, Vec::new());
    for _ in 0..secs(60) {
        w.begin();
        let start = std::time::Instant::now();
        step(&mut w, &rules, &mut out);
        spent += start.elapsed();
        w.asks.hurt.clear();
        // Everybody arrives at once: more thinking than in a real game.
        for (_, c) in w.creatures.iter_mut() {
            if let Some(Goal::To(t)) = c.walk.goal {
                (c.walk.at, c.walk.state) = (t.middle(), Going::There);
            }
        }
        w.end();
    }
    println!("{} microseconds a tick", spent.as_micros() / u128::from(secs(60)));
    let spots: Vec<Tile> = w.creatures.iter().filter_map(|(_, c)| c.spot).collect();
    assert!(spots.len() > 50);
    assert_eq!(spots.len(), w.taken().len());
    let beds: std::collections::BTreeSet<Tile> = w.creatures.iter().filter_map(|(_, c)| c.life.bed).collect();
    assert_eq!(beds.len(), 36);
}

/// The hand lets go of it there.
fn drop_at(w: &mut World, id: CreatureId, x: u8, y: u8) {
    w.creatures.get_mut(id).unwrap().walk.at = Tile::new(x, y).middle();
    w.asks.mood.push((id, Mood::Dropped));
}

#[test]
fn dropped_in_the_yard_a_good_one_learns_one_level_more_for_much_gold() {
    let (mut w, mut rules) = hall();
    room(&mut w, RoomKind::DrillYard, &[(6, 3), (7, 3)]);
    rules.base.xp = 20;
    let id = add(&mut w, &rules, "gravelback", 5, 3);
    let cap = rules.base.train_cap;
    w.creatures.get_mut(id).unwrap().level = cap;
    live(&mut w, &rules, secs(60));
    assert_eq!((w.creatures.get(id).unwrap().level, w.state(ME).stock.gold), (cap, 1000), "nobody asked for lessons");
    drop_at(&mut w, id, 6, 3);
    let out = live(&mut w, &rules, secs(120));
    assert!(out.iter().any(|e| matches!(e, Event::Alarm(ME, _, News::Lessons))));
    assert_eq!(w.creatures.get(id).unwrap().level, cap + 1);
    assert!(w.state(ME).stock.gold <= 950);
}

#[test]
fn only_a_full_dungeon_sends_away_and_only_who_is_dropped_at_the_gate_twice() {
    let (mut w, mut rules) = hall();
    room(&mut w, RoomKind::Gate, &[(8, 3)]);
    let id = add(&mut w, &rules, "gravelback", 5, 3);
    let mut twice = |most: u16| {
        rules.base.most_creatures = most;
        [(); 2].map(|()| {
            drop_at(&mut w, id, 8, 3);
            live(&mut w, &rules, secs(4)).contains(&Event::Left(id, ME))
        })
    };
    assert_eq!(twice(2), [false, false]);
    assert_eq!(twice(1), [false, true]);
}
