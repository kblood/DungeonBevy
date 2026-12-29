use super::*;
use ug_contract::testing::draw;

const ME: Keeper = Keeper(0);
const FOE: Keeper = Keeper(1);

fn put(w: &mut World, rules: &Rules, kind: &str, keeper: Keeper, at: Tile) -> CreatureId {
    let id = w.add_creature(rules, Arrive { kind: rules.find(kind).unwrap(), level: 1, keeper, at });
    w.creatures.get_mut(id).unwrap().act = Act::Go;
    id
}
fn run(w: &mut World, rules: &Rules, ticks: u32) {
    let mut out = Vec::new();
    for _ in 0..ticks {
        w.begin();
        orders(w, rules, &mut out);
        walk(w, rules, &mut out);
        settle(w, rules, &mut out);
        for (id, c) in w.creatures.iter().filter(|(_, c)| c.about()) {
            assert!(w.map[c.tile()].ground.open(), "{id:?} stands in a wall at {:?}", c.walk.at);
            assert!(c.walk.was.dist(c.walk.at) <= ONE / 2, "{id:?} jumps");
        }
        w.end();
    }
}
fn state(w: &World, id: CreatureId) -> Going {
    w.creatures.get(id).unwrap().walk.state
}
fn go(w: &mut World, id: CreatureId, goal: Goal) {
    w.creatures.get_mut(id).unwrap().go(goal);
}

#[test]
fn walks_round_corners_and_answers_when_there_is_no_way() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRRR", "R......R", "R.####.R", "R.#,##.R", "R.####.R", "R......R", "RRRRRRRR"]);
    let id = put(&mut w, &rules, "gravelback", ME, Tile::new(1, 1));
    go(&mut w, id, Goal::To(Tile::new(6, 5)));
    run(&mut w, &rules, 400);
    assert_eq!((state(&w, id), w.creatures.get(id).unwrap().tile()), (Going::There, Tile::new(6, 5)));
    for goal in [Goal::To(Tile::new(3, 3)), Goal::To(Tile::new(200, 200)), Goal::Near(CreatureId(99), 10), Goal::Near(id, 10)] {
        go(&mut w, id, goal);
        run(&mut w, &rules, 2);
        assert_eq!(state(&w, id), Going::NoWay);
    }
}

#[test]
fn many_pass_each_other_in_a_corridor() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRRRRRRR", "R..######..R", "R..........R", "R..######..R", "RRRRRRRRRRRR"]);
    let mut all = Vec::new();
    for i in 0..12 {
        let (x, to) = if i % 2 == 0 { (1, 10) } else { (10, 1) };
        let y = 1 + (i / 2 % 3) as u8;
        let id = put(&mut w, &rules, ["gravelback", "goblin", "mirebelly"][i / 2 % 3], ME, Tile::new(x, y));
        go(&mut w, id, Goal::To(Tile::new(to, y)));
        all.push(id);
    }
    run(&mut w, &rules, 700);
    assert!(all.iter().all(|id| state(&w, *id) == Going::There));
}

#[test]
fn doors_stop_strangers_only() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRR", "R..D..R", "RRRRRRR"]);
    let (door, end) = (Tile::new(3, 1), Tile::new(5, 1));
    let mine = put(&mut w, &rules, "goblin", ME, Tile::new(1, 1));
    let foe = put(&mut w, &rules, "goblin", FOE, Tile::new(1, 1));
    let hero = put(&mut w, &rules, "levyman", HEROES, Tile::new(1, 1));
    for id in [mine, foe, hero] {
        go(&mut w, id, Goal::To(end));
    }
    run(&mut w, &rules, 200);
    assert_eq!([mine, foe, hero].map(|id| state(&w, id)), [Going::There, Going::NoWay, Going::Door(door)]);
    w.asks.land.push(LandAsk::Latch { at: door, latch: Latch::None });
    run(&mut w, &rules, 200);
    assert_eq!([foe, hero].map(|id| state(&w, id)), [Going::There; 2]);
}

#[test]
fn follows_drags_and_climbs_out_of_a_cave_in() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRRRRR", "R.......R", "R.......R", "RRRRRRRRR"]);
    let prey = put(&mut w, &rules, "goblin", ME, Tile::new(1, 1));
    let hunter = put(&mut w, &rules, "cinderhound", ME, Tile::new(1, 2));
    let worker = put(&mut w, &rules, "moldling", ME, Tile::new(2, 1));
    let body = put(&mut w, &rules, "levyman", HEROES, Tile::new(2, 2));
    w.creatures.get_mut(body).unwrap().give(Driver::Down);
    w.creatures.get_mut(worker).unwrap().work.drags = Some(body);
    go(&mut w, prey, Goal::To(Tile::new(7, 1)));
    go(&mut w, hunter, Goal::Near(prey, ONE));
    go(&mut w, worker, Goal::To(Tile::new(6, 2)));
    run(&mut w, &rules, 300);
    assert_eq!([prey, hunter, worker].map(|id| state(&w, id)), [Going::There; 3]);
    let at = |w: &World, id| w.creatures.get(id).unwrap().walk.at;
    assert!(at(&w, body).dist(at(&w, worker)) < ONE);
    w.asks.land.push(LandAsk::Turn { at: Tile::new(7, 1), ground: Ground::Earth, owner: NOBODY });
    settle(&mut w, &rules, &mut Vec::new());
    for _ in 0..40 {
        w.begin();
        walk(&mut w, &rules, &mut Vec::new());
        w.end();
    }
    assert!(w.map[at(&w, prey).tile()].ground.open());
}

#[test]
fn marks_digs_claims_and_makes_strong() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRR", "R,##.R", "R###.R", "RRRRRR"]);
    let (a, b) = (Tile::new(2, 1), Tile::new(3, 1));
    w.map[b].seen = Keepers::default();
    assert!(can_mark(&w, ME, a) && can_mark(&w, ME, b) && !can_mark(&w, ME, Tile::new(5, 1)) && !can_mark(&w, ME, Tile::new(250, 9)));
    w.queue.push(Command { tick: 1, by: ME, person: 0, order: Order::Mark { from: Tile::new(255, 1), to: Tile::new(0, 1), on: true } });
    run(&mut w, &rules, 1);
    assert!(w.map[a].marked.has(ME) && w.map[b].marked.has(ME) && !w.map[Tile::new(4, 1)].marked.has(ME));
    w.map[b].marked = Keepers::default();
    let mut out = Vec::new();
    w.asks.land.push(LandAsk::Claim { at: Tile::new(4, 1), by: ME, points: 9999 });
    w.asks.land.push(LandAsk::Dig { at: a, by: ME, points: 100 });
    settle(&mut w, &rules, &mut out);
    assert_eq!((w.map[a].ground, w.map[a].marked, w.map[Tile::new(4, 1)].owner), (Ground::Path, Keepers::default(), NOBODY));
    assert!(w.map[b].seen.has(ME) && out.contains(&Event::Dug(a, ME)) && w.changed.contains(&a));
    w.asks.land.push(LandAsk::Claim { at: a, by: ME, points: rules.base.claim });
    w.asks.land.push(LandAsk::Fortify { at: b, by: ME, points: rules.base.fortify });
    w.asks.land.push(LandAsk::Dig { at: b, by: FOE, points: 1000 });
    settle(&mut w, &rules, &mut out);
    assert_eq!((w.map[a].ground, w.map[a].owner), (Ground::Land, ME));
    assert_eq!((w.map[b].ground, w.map[b].hard), (Ground::Wall, rules.base.wall - 100));
    let traveller = Traveller { keeper: ME, fireproof: false, breaks: false };
    assert!(w.links.joined(&w.map, traveller, Tile::new(1, 1), a));
}

/// 150 creatures, all on their way, on a large open map. The time is printed, not judged: machines differ.
#[test]
fn a_crowd_gets_everywhere() {
    let rules = ug_rules::rules();
    let mut w = World::new(5, 48, 48);
    for t in w.map.tiles().filter(|t| t.x % 47 != 0 && t.y % 47 != 0 && (t.x % 6 < 4 || t.y % 6 == 2)) {
        w.map[t].ground = Ground::Path;
    }
    w.map[Tile::new(24, 24)].ground = Ground::Rock;
    w.links.refresh(&w.map);
    let open: Vec<Tile> = w.map.tiles().filter(|t| w.map[*t].ground.open()).collect();
    let mut dice = Dice::new(3);
    let ids: Vec<CreatureId> = (0..150)
        .map(|i| {
            let at = *dice.pick(&open).unwrap();
            put(&mut w, &rules, ["goblin", "slagmaw", "gloomwing"][i % 3], Keeper((i % 2) as u8), at)
        })
        .collect();
    let (mut arrived, mut lost) = (0, 0);
    let mut spent = std::time::Duration::ZERO;
    for _ in 0..300 {
        for id in &ids {
            let c = w.creatures.get_mut(*id).unwrap();
            if c.walk.goal.is_none() || c.walk.state != Going::Walking {
                arrived += u32::from(c.walk.state == Going::There);
                lost += u32::from(c.walk.state == Going::NoWay);
                c.go(Goal::To(*dice.pick(&open).unwrap()));
            }
        }
        w.begin();
        let began = std::time::Instant::now();
        walk(&mut w, &rules, &mut Vec::new());
        settle(&mut w, &rules, &mut Vec::new());
        spent += began.elapsed();
        w.end();
    }
    println!("{arrived} arrived, {lost} lost, {} us a tick", spent.as_micros() / 300);
    assert!(arrived > 25 && lost == 0, "{arrived} arrived, {lost} lost");
}

#[test]
fn what_one_friend_sees_the_other_sees_too() {
    let rules = ug_rules::rules();
    let mut w = draw(&["RRRRRR", "R,,,,R", "RRRRRR"]);
    w.map.mates = vec![Keepers(0b11), Keepers(0b11)];
    let far = Tile::new(4, 1);
    w.map[far].seen = Keepers::default();
    w.asks.land.push(LandAsk::See { at: Tile::new(3, 1), by: ME, radius: 1 });
    settle(&mut w, &rules, &mut Vec::new());
    assert!(w.map[far].seen.has(ME) && w.map[far].seen.has(FOE));
}
