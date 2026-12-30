use super::*;

const ME: Keeper = Keeper(0);

fn hall() -> (World, Rules) {
    let mut w = testing::draw(&["RRRRRRRR", "R,,,...R", "R,,,...R", "R,,,...R", "RRRRRRRR"]);
    w.keepers[0].stock.gold = 1000;
    w.keepers[0].magic.mana = 6000;
    w.keepers[0].craft.knows = SpellKind::ALL.into_iter().map(Goods::Spell).collect();
    (w, ug_rules::rules())
}
fn put(w: &mut World, rules: &Rules, worker: bool, keeper: Keeper, at: Tile) -> CreatureId {
    let nr = rules.kinds.iter().position(|k| k.worker == worker && k.hero == (keeper == HEROES)).unwrap();
    w.add_creature(rules, Arrive { kind: KindId(nr as u8), level: 1, keeper, at })
}
fn tick(w: &mut World, rules: &Rules, orders: &[Order]) -> Vec<Event> {
    let mut out = Vec::new();
    for o in orders {
        w.send(ME, *o);
    }
    w.begin();
    step(w, rules, &mut out);
    w.end();
    out
}

#[test]
fn picked_up_dropped_and_home_again() {
    let (mut w, rules) = hall();
    let id = put(&mut w, &rules, false, ME, Tile::new(1, 1));
    tick(&mut w, &rules, &[Order::PickUp { creature: id }]);
    assert_eq!((w.creatures.get(id).unwrap().driver, w.keepers[0].magic.hand.len()), (Driver::Hand, 1));
    let no = tick(&mut w, &rules, &[Order::Drop { at: Tile::new(6, 1), all: false }, Order::Drop { at: Tile::new(200, 200), all: true }]);
    assert_eq!(no, [Event::Refused(ME, 0, Why::NotThere); 2]);
    tick(&mut w, &rules, &[Order::Drop { at: Tile::new(4, 1), all: false }]);
    assert_eq!(w.creatures.get(id).unwrap().driver, Driver::Hand);
    for _ in 0..Falling::TIME {
        tick(&mut w, &rules, &[]);
    }
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.driver, c.tile()), (Driver::Life, Tile::new(4, 1)));
    assert!(w.keepers[0].magic.falling.is_empty() && w.keepers[0].magic.held.is_empty());
}

#[test]
fn the_hand_keeps_out_of_strange_affairs() {
    let (mut w, rules) = hall();
    let foe = put(&mut w, &rules, false, HEROES, Tile::new(5, 1));
    let mine: Vec<_> = (0..=rules.base.hand).map(|_| put(&mut w, &rules, false, ME, Tile::new(1, 1))).collect();
    let mut orders = vec![Order::PickUp { creature: foe }, Order::PickUp { creature: CreatureId(999) }];
    orders.extend(mine.iter().map(|id| Order::PickUp { creature: *id }));
    let out = tick(&mut w, &rules, &orders);
    let no: Vec<_> = out.iter().filter_map(|e| if let Event::Refused(_, _, why) = e { Some(*why) } else { None }).collect();
    assert_eq!(no, [Why::NotYours, Why::NotThere, Why::HandFull]);
}

#[test]
fn a_beaten_friend_stays_beaten_in_the_hand() {
    let (mut w, rules) = hall();
    let id = put(&mut w, &rules, false, ME, Tile::new(1, 1));
    let c = w.creatures.get_mut(id).unwrap();
    c.give(Driver::Down);
    (c.body.health, c.body.dies_at) = (0, 100);
    tick(&mut w, &rules, &[Order::PickUp { creature: id }]);
    for _ in 0..120 {
        tick(&mut w, &rules, &[]);
    }
    assert_eq!(w.creatures.get(id).unwrap().driver, Driver::Down);
}

#[test]
fn a_steered_creature_stops_at_walls_and_lets_go_when_beaten() {
    let (mut w, rules) = hall();
    let id = put(&mut w, &rules, false, ME, Tile::new(1, 2));
    let cast = Order::Cast { spell: SpellKind::Possess, at: Tile::new(1, 2), whom: Some(id) };
    let east = Steer { go: (1024, 700), look: (0, 0), strike: Some(Slot::A) };
    tick(&mut w, &rules, &[cast, Order::Steer(east), Order::Steer(Steer { strike: None, ..east })]);
    assert_eq!(w.keepers[0].magic.steer.strike, Some(Slot::A), "a tap is seen for one tick");
    for _ in 0..300 {
        tick(&mut w, &rules, &[]);
        assert!(w.map[w.creatures.get(id).unwrap().tile()].ground.open());
    }
    assert_eq!(w.creatures.get(id).unwrap().tile(), Tile::new(6, 3));
    assert_eq!(w.keepers[0].magic.steer.strike, None);
    w.creatures.get_mut(id).unwrap().give(Driver::Down);
    tick(&mut w, &rules, &[]);
    assert_eq!((w.keepers[0].magic.eyes, w.creatures.get(id).unwrap().driver), (None, Driver::Down));
}

#[test]
fn spells_cost_wait_and_stay_out_of_the_dark() {
    let (mut w, rules) = hall();
    let foe = put(&mut w, &rules, false, HEROES, Tile::new(5, 2));
    w.map[Tile::new(6, 1)].seen = Keepers::default();
    let at = Tile::new(5, 2);
    let spark = Order::Cast { spell: SpellKind::Spark, at, whom: None };
    let dark = Order::Cast { spell: SpellKind::Firestorm, at: Tile::new(6, 1), whom: None };
    let out = tick(&mut w, &rules, &[spark, spark, dark]);
    assert_eq!(out[1..], [Event::Refused(ME, 0, Why::TooSoon), Event::Refused(ME, 0, Why::NotThere)]);
    assert_eq!((w.asks.hurt.len(), w.asks.hurt[0].whom), (1, Foe::Creature(foe)));
    assert_eq!(w.keepers[0].magic.mana, 6000 - 10 * rules.spell(SpellKind::Spark).mana);
    let all = [SpellKind::Firestorm, SpellKind::Dread, SpellKind::Frost].map(|spell| Order::Cast { spell, at, whom: None });
    tick(&mut w, &rules, &all[..2]);
    assert_eq!((w.asks.hurt.len(), w.asks.afflict.len(), w.things.len()), (2, 1, 1));
}

#[test]
fn a_cave_in_buries_nobody() {
    let (mut w, rules) = hall();
    let id = put(&mut w, &rules, false, HEROES, Tile::new(5, 2));
    tick(&mut w, &rules, &[Order::Cast { spell: SpellKind::CaveIn, at: Tile::new(5, 2), whom: None }]);
    let here = w.creatures.get(id).unwrap().tile();
    assert_eq!(w.asks.land.len(), 8);
    assert!(!w.asks.land.iter().any(|a| matches!(a, LandAsk::Turn { at, .. } if *at == here)));
}

#[test]
fn workers_cost_more_and_more() {
    let (mut w, rules) = hall();
    let core = w.add_thing(ThingKind::Core { health: 100 }, Tile::new(2, 2).middle(), ME);
    w.keepers[0].core = Some(core);
    let first = worker_price(&w, &rules, ME);
    tick(&mut w, &rules, &[Order::Cast { spell: SpellKind::CallWorker, at: Tile::new(0, 0), whom: None }]);
    assert_eq!((w.asks.arrive.len(), w.keepers[0].stock.gold), (1, 1000 - first));
    for _ in 0..=rules.base.free_workers {
        put(&mut w, &rules, true, ME, Tile::new(1, 1));
    }
    assert!(worker_price(&w, &rules, ME) > first);
}

#[test]
fn a_creature_dropped_on_a_friends_floor_is_his_gift_and_so_is_gold() {
    let (mut w, rules) = hall();
    w.company.sides = vec![1, 1, 2, 3, 4, 105];
    w.map.mates = (0..OWNERS as u8).map(|k| w.company.mates(Keeper(k))).collect();
    w.map[Tile::new(6, 1)].owner = Keeper(1);
    w.map[Tile::new(6, 1)].ground = Ground::Land;
    w.keepers[1].stock.room_for_gold = 60;
    let id = put(&mut w, &rules, false, ME, Tile::new(1, 1));
    tick(&mut w, &rules, &[Order::PickUp { creature: id }]);
    tick(&mut w, &rules, &[Order::Drop { at: Tile::new(6, 1), all: false }]);
    for _ in 0..Falling::TIME {
        tick(&mut w, &rules, &[]);
    }
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.keeper, c.tile()), (Keeper(1), Tile::new(6, 1)));
    w.keepers[0].magic.hand_gold = 100;
    tick(&mut w, &rules, &[Order::Drop { at: Tile::new(6, 1), all: true }]);
    assert_eq!((w.keepers[1].stock.gold, w.keepers[0].magic.hand_gold), (60, 40));
}

#[test]
fn a_worker_dropped_on_my_floor_leaves_a_friends_gold_alone() {
    let (mut w, rules) = hall();
    w.company.sides = vec![1, 1, 2, 3, 4, 105];
    w.map.mates = (0..OWNERS as u8).map(|k| w.company.mates(Keeper(k))).collect();
    w.map[Tile::new(3, 1)].owner = Keeper(1);
    let gold = w.add_thing(ThingKind::Gold(50), Tile::new(3, 1).middle(), Keeper(1));
    let id = put(&mut w, &rules, true, ME, Tile::new(1, 1));
    tick(&mut w, &rules, &[Order::PickUp { creature: id }]);
    tick(&mut w, &rules, &[Order::Drop { at: Tile::new(2, 1), all: false }]);
    for _ in 0..Falling::TIME {
        tick(&mut w, &rules, &[]);
    }
    let c = w.creatures.get(id).unwrap();
    assert_eq!((c.keeper, c.work.asked), (ME, None), "gold {gold:?} of a friend is not fetched for me");
}

#[test]
fn a_friend_with_a_full_house_gets_no_gift() {
    let (mut w, rules) = hall();
    w.company.sides = vec![1, 1, 2, 3, 4, 105];
    w.map.mates = (0..OWNERS as u8).map(|k| w.company.mates(Keeper(k))).collect();
    w.map[Tile::new(6, 1)].owner = Keeper(1);
    w.map[Tile::new(6, 1)].ground = Ground::Land;
    for _ in 0..rules.base.most_creatures {
        put(&mut w, &rules, false, Keeper(1), Tile::new(4, 3));
    }
    let id = put(&mut w, &rules, false, ME, Tile::new(1, 1));
    tick(&mut w, &rules, &[Order::PickUp { creature: id }]);
    tick(&mut w, &rules, &[Order::Drop { at: Tile::new(6, 1), all: false }]);
    for _ in 0..Falling::TIME {
        tick(&mut w, &rules, &[]);
    }
    assert_eq!(w.creatures.get(id).unwrap().keeper, ME);
}

#[test]
fn two_people_in_a_dungeon_have_a_hand_and_eyes_each() {
    let (mut w, rules) = hall();
    let [a, b, c] = [1, 2, 3].map(|y| put(&mut w, &rules, false, ME, Tile::new(1, y)));
    let both = |w: &mut World, orders: &[(u8, Order)]| {
        w.queue.extend(orders.iter().map(|&(person, order)| Command { tick: w.tick + 1, by: ME, person, order }));
        tick(w, &rules, &[])
    };
    let look = Order::Cast { spell: SpellKind::Possess, at: Tile::new(1, 3), whom: Some(c) };
    both(&mut w, &[(0, Order::PickUp { creature: a }), (1, Order::PickUp { creature: b }), (1, look)]);
    let magic = &w.keepers[0].magic;
    assert_eq!((magic.hand_of(0), magic.hand_of(1)), (&[a][..], &[b][..]));
    assert_eq!((magic.eyes_of(0), magic.eyes_of(1), magic.looks(c)), (None, Some(c), Some(1)));
    // Nobody takes out of the other one's hand, and only who asked is told.
    assert_eq!(both(&mut w, &[(1, Order::PickUp { creature: a })]).len(), 1);
    assert_eq!(both(&mut w, &[(1, Order::Drop { at: Tile::new(200, 200), all: true })]), [Event::Refused(ME, 1, Why::NotThere)]);
    let east = Steer { go: (1024, 0), look: (0, 0), strike: None };
    both(&mut w, &[(1, Order::Steer(east))]);
    for _ in 0..40 {
        both(&mut w, &[]);
    }
    assert!(w.creatures.get(c).unwrap().tile().x > 1);
    // Whoever is picked up is no more looked through, whoever did it.
    let out = both(&mut w, &[(0, Order::PickUp { creature: c }), (1, Order::Drop { at: Tile::new(4, 2), all: true })]);
    assert!(!out.iter().any(|e| matches!(e, Event::Refused(..))), "{out:?}");
    for _ in 0..=Falling::TIME {
        both(&mut w, &[]);
    }
    let magic = &w.keepers[0].magic;
    assert_eq!((magic.hand_of(0), magic.hand_of(1), magic.eyes_of(1)), (&[a, c][..], &[][..], None));
    assert_eq!(w.creatures.get(b).unwrap().driver, Driver::Life);
}

// ---- the whole tick: a dungeon of two people that falls, and one that the computer takes over --------------------------

const YOU: Keeper = Keeper(1);

/// The land "duel" with two chairs of the given sides; the second keeper may cast every spell.
fn duel(sides: [u8; 2]) -> (World, Rules) {
    let rules = ug_rules::rules();
    let chairs = [ME, YOU].map(|keeper| ug_level::Chair { keeper, side: sides[usize::from(keeper.0)], computer: None });
    let setup = ug_level::Setup { land: "duel".into(), seed: 1, difficulty: Difficulty::Normal, raids: true, goal: 0, chairs: chairs.to_vec() };
    let mut w = ug_level::start_company(&setup, &rules);
    w.keeper(YOU).magic.mana = 60_000;
    w.keeper(YOU).craft.knows = SpellKind::ALL.into_iter().map(Goods::Spell).collect();
    (w, rules)
}

/// Orders of several people of one dungeon for the next tick of the whole simulation.
fn play_as(w: &mut World, rules: &Rules, by: Keeper, orders: &[(u8, Order)]) -> Vec<Event> {
    w.queue.extend(orders.iter().map(|&(person, order)| Command { tick: w.tick + 1, by, person, order }));
    ug_sim::step(w, rules)
}

/// Both persons of one dungeon hold a creature and look through another: the first holds `a` and looks through `d`, the
/// second holds `b` and looks through `c`.
fn two_hold_and_look(w: &mut World, rules: &Rules) -> [CreatureId; 4] {
    let at = w.core(YOU).unwrap();
    let a = put(w, rules, false, YOU, at);
    let b = put(w, rules, false, YOU, at);
    let c = put(w, rules, false, YOU, at);
    let d = put(w, rules, false, YOU, at);
    let look = |w: &World, id: CreatureId| {
        let at = w.creatures.get(id).unwrap().tile();
        Order::Cast { spell: SpellKind::Possess, at, whom: Some(id) }
    };
    let first = [(0, Order::PickUp { creature: a }), (0, look(&*w, d)), (1, Order::PickUp { creature: b })];
    let events = play_as(w, rules, YOU, &first);
    assert!(events.iter().all(|e| !matches!(e, Event::Refused(..))), "{events:?}");
    // The spells of a dungeon cool down for both of its persons alike: the second one casts when they are ready.
    while w.state(YOU).magic.ready.get(&SpellKind::Possess).is_some_and(|t| *t > w.tick) {
        play_as(w, rules, YOU, &[]);
    }
    let second = look(&*w, c);
    let events = play_as(w, rules, YOU, &[(1, second)]);
    assert!(events.iter().all(|e| !matches!(e, Event::Refused(..))), "{events:?}");
    let magic = &w.keepers[1].magic;
    let got = (magic.hand_of(0), magic.hand_of(1), magic.eyes_of(0), magic.eyes_of(1));
    assert_eq!(got, (&[a][..], &[b][..], Some(d), Some(c)));
    [a, b, c, d]
}

#[test]
fn a_dungeon_that_falls_lets_go_of_the_hands_and_the_looks_of_both_persons() {
    let (mut w, rules) = duel([0, 0]);
    let ids = two_hold_and_look(&mut w, &rules);
    w.send(YOU, Order::GiveUp);
    let events = ug_sim::step(&mut w, &rules);
    assert!(w.company.is_out(YOU) && w.over.is_none(), "{events:?}");
    let magic = &w.keepers[1].magic;
    assert!((0..magic.persons()).all(|p| magic.hand_of(p).is_empty() && magic.eyes_of(p).is_none()));
    for id in ids {
        assert!(!matches!(w.creatures.get(id).unwrap().driver, Driver::Hand | Driver::Player), "{id:?}");
    }
}

#[test]
fn the_computer_takes_a_dungeon_over_and_lets_go_of_the_looks_of_both_persons() {
    let (mut w, rules) = duel([0, 1]);
    let [_, _, c, d] = two_hold_and_look(&mut w, &rules);
    w.send(YOU, Order::Computer { on: true });
    ug_sim::step(&mut w, &rules);
    assert!(w.state(YOU).computer.is_some());
    let magic = &w.keepers[1].magic;
    assert!(magic.looks(c).is_none() && magic.looks(d).is_none(), "the looks are let go");
    assert!([c, d].iter().all(|id| w.creatures.get(*id).unwrap().driver != Driver::Player));
}
