use super::*;
use ug_contract::testing::draw;

const ME: Keeper = Keeper(0);

/// A hall of keeper 0, 8 by 5 tiles, with some gold; every room is known.
fn hall(rules: &Rules) -> World {
    let mut w = draw(&["RRRRRRRRRR", "R,,,,,,,,R", "R,,,,,,,,R", "R,,,,,,,,R", "R,,,,,,,,R", "R,,,,,,,,R", "RRRRRRRRRR"]);
    w.tick = 10;
    let me = w.keeper(ME);
    me.craft.knows = RoomKind::BUILT.map(Goods::Room).into();
    (me.stock.gold, me.stock.room_for_gold, me.stock.next_payday) = (2000, 5000, rules.base.payday);
    w
}
fn tell(w: &mut World, rules: &Rules, order: Order) -> Vec<Event> {
    let mut out = Vec::new();
    w.queue = vec![Command { tick: w.tick, by: ME, person: 0, order }];
    orders(w, rules, &mut out);
    out
}
fn build(w: &mut World, rules: &Rules, room: RoomKind, from: (u8, u8), to: (u8, u8)) -> Vec<Event> {
    tell(w, rules, Order::Build { room, from: Tile::new(from.0, from.1), to: Tile::new(to.0, to.1) })
}
fn run(w: &mut World, rules: &Rules, ticks: u32) -> Vec<Event> {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        settle(w, rules, &mut out);
        w.end();
        w.changed.clear();
    }
    out
}

#[test]
fn what_can_be_paid_is_built_from_the_first_corner_on() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    w.keeper(ME).stock.gold = 130;
    let out = build(&mut w, &rules, RoomKind::Den, (3, 2), (1, 1));
    assert!(out.contains(&Event::Refused(ME, 0, Why::NoGold)));
    assert_eq!(w.rooms.iter().next().unwrap().1.tiles, [Tile::new(2, 2), Tile::new(3, 2)]);
    assert_eq!(w.state(ME).stock.gold, 10);
    assert_eq!(build(&mut w, &rules, RoomKind::Core, (1, 1), (1, 1)), [Event::Refused(ME, 0, Why::NotKnown)]);
    assert_eq!(build(&mut w, &rules, RoomKind::Den, (0, 0), (255, 0)), [Event::Refused(ME, 0, Why::NotYours)]);
}

#[test]
fn rooms_grow_together_and_fall_apart() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    build(&mut w, &rules, RoomKind::Den, (1, 1), (2, 2));
    build(&mut w, &rules, RoomKind::Den, (4, 1), (8, 1));
    assert_eq!(w.rooms.len(), 2);
    let first = w.map[Tile::new(1, 1)].room;
    let second = w.map[Tile::new(8, 1)].room;
    build(&mut w, &rules, RoomKind::Den, (3, 1), (3, 1));
    assert_eq!((w.rooms.len(), w.map[Tile::new(1, 1)].room), (1, second));
    // An enemy claims the tile between.
    w.map[Tile::new(3, 1)].owner = Keeper(1);
    w.changed = vec![Tile::new(3, 1)];
    settle(&mut w, &rules, &mut Vec::new());
    assert_eq!((w.rooms.len(), w.map[Tile::new(8, 1)].room, w.map[Tile::new(3, 1)].room), (2, second, None));
    assert_ne!(w.map[Tile::new(1, 1)].room, first);
    for (id, r) in w.rooms.iter() {
        assert!((256..=1024).contains(&r.worth) && r.tiles.iter().all(|t| w.map[*t].room == Some(id)));
    }
}

#[test]
fn a_lost_vault_tile_spills_gold_and_a_sold_one_pays_half() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    build(&mut w, &rules, RoomKind::Vault, (1, 1), (3, 3));
    let holds = w.state(ME).stock.room_for_gold;
    w.keeper(ME).stock.gold = holds;
    w.map[Tile::new(3, 3)].owner = Keeper(1);
    w.changed = vec![Tile::new(3, 3)];
    settle(&mut w, &rules, &mut Vec::new());
    let fallen: u32 = w.things.iter().map(|(_, t)| if let ThingKind::Gold(n) = t.kind { u32::from(n) } else { 0 }).sum();
    assert!(fallen > 0);
    assert_eq!(w.state(ME).stock.gold + fallen, holds);
    w.keeper(ME).stock.gold = 0;
    tell(&mut w, &rules, Order::Sell { from: Tile::new(1, 1), to: Tile::new(1, 1) });
    assert_eq!((w.state(ME).stock.gold, w.map[Tile::new(1, 1)].room), (rules.room(RoomKind::Vault).cost / 2, None));
}

#[test]
fn a_yard_has_places_beside_dummies() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    build(&mut w, &rules, RoomKind::DrillYard, (1, 1), (3, 3));
    let (_, yard) = w.rooms.iter().next().unwrap();
    assert_eq!((yard.fittings.as_slice(), yard.spots.len()), ([Tile::new(2, 2)].as_slice(), 2));
    assert!(yard.spots.iter().all(|s| s.touches(Tile::new(2, 2))));
}

#[test]
fn payday_is_warned_of_owed_and_paid_in_the_vault() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    build(&mut w, &rules, RoomKind::Vault, (1, 1), (3, 3));
    let kind = rules.find("slagmaw").unwrap();
    let id = w.add_creature(&rules, Arrive { kind, level: 1, keeper: ME, at: Tile::new(2, 2) });
    w.tick = rules.base.payday - secs(62);
    let out = run(&mut w, &rules, secs(63));
    assert!(out.iter().any(|e| matches!(e, Event::Alarm(ME, _, News::PaydaySoon))));
    let owed = w.creatures.get(id).unwrap().life.owed;
    assert_eq!(owed, wage(&rules, kind, 1));
    let gold = w.state(ME).stock.gold;
    w.creatures.get_mut(id).unwrap().life.plan = Plan::FetchPay;
    run(&mut w, &rules, 1);
    assert_eq!((w.creatures.get(id).unwrap().life.owed, w.state(ME).stock.gold), (0, gold - owed));
    assert_eq!(w.asks.mood, [(id, Mood::Paid)]);
}

#[test]
fn guests_come_for_what_they_want_to_see() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    let tiles: Vec<Tile> = (6..=8).flat_map(|x| (3..=5).map(move |y| Tile::new(x, y))).collect();
    let gate =
        w.rooms.add(Room { kind: RoomKind::Gate, owner: NOBODY, tiles: tiles.clone(), worth: 1024, spots: vec![], fittings: vec![] });
    tiles.iter().for_each(|t| w.map[*t].room = Some(gate));
    let out = run(&mut w, &rules, secs(10));
    assert!(w.asks.arrive.is_empty() && out.iter().any(|e| matches!(e, Event::Alarm(ME, _, News::NoBeds))));
    // Three beds draw only the one that wants no more than that, unless it is refused.
    build(&mut w, &rules, RoomKind::Den, (1, 1), (3, 1));
    let only = rules.find("gloomwing").unwrap();
    run(&mut w, &rules, secs(20));
    assert!(!w.asks.arrive.is_empty() && w.asks.arrive.iter().all(|a| a.kind == only && a.at == Tile::new(7, 4)));
    w.asks.arrive.clear();
    tell(&mut w, &rules, Order::Refuse { kind: only, on: true });
    run(&mut w, &rules, secs(30));
    assert!(w.asks.arrive.is_empty());
}

#[test]
fn meals_grow_and_the_dead_rise() {
    let rules = ug_rules::rules();
    let mut w = hall(&rules);
    build(&mut w, &rules, RoomKind::Larder, (1, 1), (3, 3));
    w.keeper(ME).stock.gold = 2000;
    build(&mut w, &rules, RoomKind::Crypt, (5, 1), (6, 3));
    let of = rules.find("levyman").unwrap();
    w.add_thing(ThingKind::Corpse { of, level: 4 }, Tile::new(8, 5).middle(), HEROES);
    run(&mut w, &rules, secs(120));
    assert!((4..=9).contains(&w.state(ME).stock.meals));
    let guard = rules.find("boneguard").unwrap();
    assert_eq!(w.asks.arrive.iter().map(|a| (a.kind, a.level)).collect::<Vec<_>>(), [(guard, 2)]);
    assert!(!w.things.iter().any(|(_, t)| matches!(t.kind, ThingKind::Corpse { .. })));
}
