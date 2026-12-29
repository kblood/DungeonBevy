use crate::*;
use ug_contract::testing::draw;

const ME: Keeper = Keeper(0);

fn tick(w: &mut World, rules: &Rules) -> Vec<Event> {
    let mut out = Vec::new();
    w.begin();
    step(w, rules, &mut out);
    // What ug-land would do.
    for ask in std::mem::take(&mut w.asks.land) {
        if let LandAsk::Latch { at, latch } = ask {
            w.map[at].latch = latch;
            w.links.closed();
        }
    }
    w.end();
    out
}

fn ready(rows: &[&str]) -> (World, Rules) {
    let rules = ug_rules::rules();
    let mut w = draw(rows);
    let k = w.keeper(ME);
    k.craft.knows = menu().collect();
    (k.stock.gold, k.stock.room_for_gold) = (1000, 1000);
    (w, rules)
}

#[test]
fn a_door_is_forged_set_up_and_blocks_a_foe() {
    let (mut w, rules) = ready(&["RRRRR", "R#,#R", "R,,,R", "R###R", "RRRRR"]);
    let (a, door) = (Tile::new(2, 2), Tile::new(2, 1));
    let wood = Device::Door(DoorKind::Wood);
    assert_eq!(can_place(&w, &rules, ME, wood, a), Err(Why::NotThere));
    w.send(ME, Order::Place { what: wood, at: door });
    tick(&mut w, &rules);
    assert_eq!(w.state(ME).stock.gold, 1000 - rules.device(wood).cost);
    let id = w.things.ids()[0];
    let room = Room { kind: RoomKind::Forge, owner: ME, tiles: vec![a], worth: 1024, spots: vec![a], fittings: vec![] };
    w.map[a].room = Some(w.rooms.add(room));
    let smith = Arrive { kind: rules.find("kobold").unwrap(), level: 1, keeper: ME, at: a };
    let smith = w.add_creature(&rules, smith);
    w.creatures.get_mut(smith).unwrap().act = Act::Craft;
    for _ in 0..secs(25) {
        tick(&mut w, &rules);
    }
    let Some(ThingKind::Blueprint { left: 0, built, .. }) = w.things.get_mut(id).map(|t| &mut t.kind) else { panic!("not forged") };
    *built = 1000;
    tick(&mut w, &rules);
    tick(&mut w, &rules);
    let who = |keeper| Traveller { keeper, fireproof: false, breaks: false };
    assert!(w.links.joined(&w.map, who(ME), a, door));
    assert!(!w.links.joined(&w.map, who(HEROES), a, door));
    // Taken away again for half the price.
    w.send(ME, Order::Remove { at: door });
    tick(&mut w, &rules);
    assert_eq!((w.map[door].latch, w.state(ME).stock.gold), (Latch::None, 1000 - rules.device(wood).cost / 2));
}

#[test]
fn a_trap_fires_once_per_wait_and_only_at_foes() {
    let (mut w, rules) = ready(&["RRRRR", "R,,,R", "RRRRR"]);
    let row = rules.device(Device::Trap(TrapKind::Snap));
    let at = Tile::new(2, 1);
    w.add_thing(ThingKind::Trap { kind: TrapKind::Snap, health: 80, shots: row.shots, ready_at: 0 }, at.middle(), ME);
    let kind = rules.find("levyman").unwrap();
    let friend = w.add_creature(&rules, Arrive { kind, level: 1, keeper: ME, at });
    let sprung = |w: &mut World, ticks| {
        let all: Vec<_> = (0..ticks).flat_map(|_| tick(w, &rules)).collect();
        all.iter().filter(|e| matches!(e, Event::TrapSprung(..))).count()
    };
    assert_eq!(sprung(&mut w, row.wait), 0);
    w.creatures.get_mut(friend).unwrap().keeper = HEROES;
    assert_eq!(sprung(&mut w, row.wait), 1);
    assert_eq!(w.asks.hurt.len(), 1);
    assert_eq!(sprung(&mut w, row.wait), 1);
}

#[test]
fn the_boulder_is_let_go_down_the_lane_of_the_enemy() {
    let (mut w, rules) = ready(&["RRRRRRRR", "R,,,,,,R", "RRRRRRRR"]);
    w.add_thing(ThingKind::Trap { kind: TrapKind::Boulder, health: 80, shots: 1, ready_at: 0 }, Tile::new(3, 1).middle(), ME);
    let kind = rules.find("levyman").unwrap();
    w.add_creature(&rules, Arrive { kind, level: 1, keeper: HEROES, at: Tile::new(5, 1) });
    for _ in 0..secs(4) {
        tick(&mut w, &rules);
    }
    let shots: Vec<_> = w.things.iter().filter_map(|(_, t)| if let ThingKind::Shot { to, .. } = t.kind { Some(to) } else { None }).collect();
    assert_eq!(shots, [Tile::new(6, 1).middle()]);
}

#[test]
fn study_goes_on_by_itself_and_ends() {
    let (mut w, rules) = ready(&["RRR", "R,R", "RRR"]);
    w.keeper(ME).craft.knows.clear();
    let mut out = Vec::new();
    for _ in 0..200 {
        study::step(&mut w, &rules, &[u32::MAX / 1000; OWNERS], &mut out);
    }
    out.retain(|e| matches!(e, Event::Learned(ME, _)));
    assert_eq!(out.len(), menu().filter(|g| rules.study(*g) > 0).count());
    assert_eq!(w.state(ME).craft.topic, None);
}

#[test]
fn a_friends_trap_does_not_go_off_for_me() {
    let (mut w, rules) = ready(&["RRRRR", "R,,,R", "RRRRR"]);
    w.company.sides = vec![1, 1, 2, 3, 4, 105];
    let row = rules.device(Device::Trap(TrapKind::Snap));
    let at = Tile::new(2, 1);
    w.add_thing(ThingKind::Trap { kind: TrapKind::Snap, health: 80, shots: row.shots, ready_at: 0 }, at.middle(), Keeper(1));
    let kind = rules.find("levyman").unwrap();
    w.add_creature(&rules, Arrive { kind, level: 1, keeper: ME, at });
    let sprung = |w: &mut World, ticks| {
        let all: Vec<_> = (0..ticks).flat_map(|_| tick(w, &rules)).collect();
        all.iter().filter(|e| matches!(e, Event::TrapSprung(..))).count()
    };
    assert_eq!(sprung(&mut w, row.wait), 0);
    // The same trap springs once the two are foes.
    w.company.sides.clear();
    assert_eq!(sprung(&mut w, row.wait), 1);
}
