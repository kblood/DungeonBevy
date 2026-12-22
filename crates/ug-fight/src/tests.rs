use super::*;
use testing::draw;

const ME: Keeper = Keeper(0);
const FOE: Keeper = Keeper(1);

fn put(w: &mut World, rules: &Rules, kind: &str, level: u8, keeper: Keeper, x: u8, y: u8) -> CreatureId {
    let kind = rules.find(kind).unwrap();
    w.add_creature(rules, Arrive { kind, level, keeper, at: Tile::new(x, y) })
}
/// Only fighting and walking.
fn run(w: &mut World, rules: &Rules, ticks: u32, mut each: impl FnMut(&World, &[Event])) {
    for _ in 0..ticks {
        let mut out = Vec::new();
        w.begin();
        step(w, rules, &mut out);
        ug_land::walk(w, rules, &mut out);
        ug_land::settle(w, rules, &mut out);
        each(w, &out);
        w.end();
    }
}
fn hall() -> World {
    let mut rows = vec!["R".repeat(24)];
    rows.extend(vec![format!("R{}R", ".".repeat(22)); 14]);
    rows.push("R".repeat(24));
    draw(&rows.iter().map(String::as_str).collect::<Vec<_>>())
}

#[test]
fn a_duel_ends_with_one_down_who_is_gone_later() {
    let rules = ug_rules::rules();
    let mut w = hall();
    put(&mut w, &rules, "ironhusk", 3, ME, 5, 7);
    let weak = put(&mut w, &rules, "goblin", 1, FOE, 9, 7);
    let (mut downed, mut died) = (0, 0);
    run(&mut w, &rules, secs(60), |w, out| {
        downed += out.iter().filter(|e| matches!(e, Event::Downed(id, _) if *id == weak)).count();
        for e in out {
            if matches!(e, Event::Died { .. }) {
                died = w.tick;
            }
        }
    });
    assert_eq!(downed, 1);
    assert!(died > rules.base.down, "died at {died}");
    assert!(w.creatures.get(weak).is_none());
    assert!(w.things.iter().any(|(_, t)| matches!(t.kind, ThingKind::Corpse { .. })));
}

#[test]
fn walls_and_doors_hide_and_a_captive_is_nobodys_foe() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRR", "R,,D,,R", "RRRRRRR"]);
    let a = put(&mut w, &rules, "goblin", 1, ME, 1, 1);
    put(&mut w, &rules, "goblin", 1, FOE, 5, 1);
    run(&mut w, &rules, 60, |_, _| {});
    assert_eq!(w.creatures.get(a).unwrap().driver, Driver::Life);
    let mut w = hall();
    let a = put(&mut w, &rules, "goblin", 1, ME, 5, 5);
    let b = put(&mut w, &rules, "goblin", 1, FOE, 7, 5);
    w.creatures.get_mut(b).unwrap().give(Driver::Captive);
    w.asks.hurt.push(Hurt { whom: Foe::Creature(b), harm: 999, element: Element::Magic, by: Some(a), from: None, keeper: ME });
    run(&mut w, &rules, 60, |_, _| {});
    assert_eq!(w.creatures.get(a).unwrap().driver, Driver::Life);
    let b = w.creatures.get(b).unwrap();
    assert_eq!((b.driver, b.body.health), (Driver::Captive, b.body.full));
}

#[test]
fn heroes_break_the_core() {
    let rules = ug_rules::rules();
    let mut w = hall();
    let core = w.add_thing(ThingKind::Core { health: 300 }, Tile::new(12, 7).middle(), ME);
    w.keeper(ME).core = Some(core);
    for y in 4..8 {
        put(&mut w, &rules, "oathguard", 2, HEROES, 7, y);
    }
    let (mut hits, mut lost) = (0, 0);
    run(&mut w, &rules, secs(40), |_, out| {
        hits += out.iter().filter(|e| matches!(e, Event::CoreHit(ME))).count();
        lost += out.iter().filter(|e| matches!(e, Event::CoreLost(ME))).count();
    });
    assert!(hits > 5 && lost == 1 && w.core(ME).is_none(), "{hits} {lost}");
    assert!(w.creatures.iter().all(|(_, c)| c.driver == Driver::Raid));
}

#[test]
fn a_melee_crowd_stands_round_its_foe() {
    let rules = ug_rules::rules();
    let mut w = hall();
    let big = put(&mut w, &rules, "lionmarshal", 10, HEROES, 14, 7);
    for y in 5..10 {
        put(&mut w, &rules, "ironhusk", 1, ME, 8, y);
    }
    run(&mut w, &rules, secs(9), |_, _| {});
    let at = w.creatures.get(big).unwrap().tile();
    let mut places: Vec<Tile> = w.creatures.iter().filter(|(_, c)| c.keeper == ME && c.driver == Driver::Fight).map(|(_, c)| c.tile()).collect();
    let all = places.len();
    places.sort();
    places.dedup();
    assert!(all >= 3 && places.len() + 1 >= all, "{places:?} round {at:?}");
}

#[test]
fn a_friend_in_a_den_gets_up_and_one_who_is_dragged_does_not_die() {
    let rules = ug_rules::rules();
    let mut w = hall();
    let worker = put(&mut w, &rules, "moldling", 1, ME, 3, 3);
    let hurt = put(&mut w, &rules, "goblin", 1, ME, 5, 5);
    let blow = Hurt { whom: Foe::Creature(hurt), harm: 999, element: Element::Magic, by: None, from: None, keeper: NOBODY };
    w.asks.hurt.push(blow);
    w.creatures.get_mut(worker).unwrap().work.drags = Some(hurt);
    run(&mut w, &rules, rules.base.down + 100, |_, _| {});
    assert_eq!(w.creatures.get(hurt).unwrap().driver, Driver::Down);
    w.creatures.get_mut(worker).unwrap().work.drags = None;
    let c = w.creatures.get_mut(hurt).unwrap();
    c.life.bed = Some(c.tile());
    run(&mut w, &rules, secs(9), |_, _| {});
    let c = w.creatures.get(hurt).unwrap();
    assert!(c.driver == Driver::Life && c.body.health > 0);
}

#[test]
fn a_door_in_the_way_is_broken_and_a_player_strikes_where_he_looks() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRR", "R,,D,,R", "RRRRRRR"]);
    w.add_thing(ThingKind::Door { kind: DoorKind::Wood, health: 60 }, Tile::new(3, 1).middle(), ME);
    let hero = put(&mut w, &rules, "stormreaver", 2, HEROES, 1, 1);
    let mut broken = 0;
    run(&mut w, &rules, 30, |_, _| {});
    w.creatures.get_mut(hero).unwrap().go(Goal::To(Tile::new(5, 1)));
    run(&mut w, &rules, secs(15), |_, out| broken += out.iter().filter(|e| matches!(e, Event::DoorBroken(_))).count());
    assert_eq!((broken, w.map[Tile::new(3, 1)].latch), (1, Latch::None));

    let mut w = hall();
    let me = put(&mut w, &rules, "ironhusk", 1, ME, 5, 5);
    let foe = put(&mut w, &rules, "mirebelly", 1, HEROES, 6, 5);
    let c = w.creatures.get_mut(me).unwrap();
    c.give(Driver::Player);
    c.walk.look = Pos { x: ONE, y: 0 };
    w.creatures.get_mut(foe).unwrap().give(Driver::Hand);
    w.begin();
    w.creatures.get_mut(foe).unwrap().give(Driver::Raid);
    w.begin();
    let mut out = Vec::new();
    assert!(strike(&mut w, &rules, me, Slot::A, &mut out) && !strike(&mut w, &rules, me, Slot::A, &mut out));
    let mut hits = 0;
    run(&mut w, &rules, 30, |_, out| hits += out.iter().filter(|e| matches!(e, Event::Hit { whom: Foe::Creature(f), .. } if *f == foe)).count());
    assert!(hits >= 1);
}

/// The whole game without pictures: is the arena a battle? Prints what happened, for `--nocapture`.
#[test]
fn the_arena_is_a_battle() {
    let rules = ug_rules::rules();
    let mut w = ug_level::start("arena", 1, &rules);
    let (mut first, mut last, mut swings, mut downs) = (0, 0, std::collections::BTreeMap::new(), 0);
    let mut idle = std::collections::BTreeMap::new();
    let mut struck = std::collections::BTreeMap::new();
    let mut spent = std::time::Duration::ZERO;
    for i in 0..secs(120) {
        let clock = std::time::Instant::now();
        let out = ug_sim::step(&mut w, &rules);
        spent += clock.elapsed();
        for e in &out {
            match e {
                Event::Swing { who, slot } => {
                    first = if first == 0 { w.tick } else { first };
                    struck.insert(*who, w.tick);
                    if let Some(c) = w.creatures.get(*who) {
                        *swings.entry(format!("{:?}", rules.kind(c.kind).attack(*slot).kind)).or_insert(0) += 1;
                    }
                }
                Event::Hit { .. } => last = w.tick,
                Event::Downed(..) => downs += 1,
                _ => {}
            }
        }
        for (id, c) in w.creatures.iter().filter(|(_, c)| c.driver == Driver::Fight && c.fight.foe.is_some()) {
            if struck.get(&id).copied().unwrap_or(0).max(c.fight.foe_since) + secs(7) < w.tick {
                *idle.entry(rules.kind(c.kind).id.clone()).or_insert(0) += 1;
            }
        }
        if i == secs(8) || i == secs(20) {
            println!("{}", testing::show(&w, &rules));
        }
        if i % secs(10) == 0 {
            println!("{:>3} s: {} against {}", i / HZ, down::standing(&w, &rules, ME), down::standing(&w, &rules, HEROES));
        }
    }
    println!("first {first} last {last} downs {downs} {swings:?} {} us a tick", spent.as_micros() / u128::from(secs(120)));
    println!("ticks with a foe and no blow for 7 s: {idle:?}");
    assert!(downs >= 8 && swings.len() >= 6);
}
