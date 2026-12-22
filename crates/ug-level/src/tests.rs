use crate::*;

const ME: Keeper = Keeper(0);
const YOU: Keeper = Keeper(1);

/// Steps of digging from the core's floor to the nearest tile like this, without crossing lava or rock.
fn dig_to(w: &World, from: Tile, like: impl Fn(Tile, &Cell) -> bool) -> Option<u32> {
    let mut far = vec![u32::MAX; w.map.cells.len()];
    far[w.map.nr(from)] = 0;
    let mut row = std::collections::VecDeque::from([from]);
    while let Some(t) = row.pop_front() {
        let d = far[w.map.nr(t)];
        for to in w.map.sides(t) {
            let (nr, cell) = (w.map.nr(to), &w.map[to]);
            if far[nr] != u32::MAX || cell.ground == Ground::Rock || cell.ground == Ground::Lava {
                continue;
            }
            // Only solid tiles cost.
            far[nr] = d + u32::from(!cell.ground.open());
            if like(to, cell) {
                return Some(far[nr]);
            }
            if cell.ground.open() { row.push_front(to) } else { row.push_back(to) }
        }
    }
    None
}

#[test]
fn every_level_starts_and_has_what_is_needed_within_reach() {
    let rules = ug_rules::rules();
    for level in levels() {
        for seed in 0..12 {
            let w = start(level.key, seed, &rules);
            for k in [ME, YOU].into_iter().filter(|k| w.state(*k).plays) {
                let core = w.core(k).unwrap();
                if level.key == "arena" {
                    continue;
                }
                let gold = dig_to(&w, core, |_, c| c.ground == Ground::Gold).unwrap();
                let gate = dig_to(&w, core, |t, _| w.room_at(t).is_some_and(|(_, r)| r.kind == RoomKind::Gate)).unwrap();
                let heroes = dig_to(&w, core, |t, _| Some(t) == w.town.entrance).unwrap();
                assert!((1..=6).contains(&gold) && gate <= 10 && heroes <= 9, "{} {seed} {k:?}: {gold} {gate} {heroes}", level.key);
                if level.key != "showcase" {
                    assert!(heroes >= 5 && gate >= 4, "{} {seed}: {gate} {heroes}", level.key);
                }
            }
            assert_eq!(w.state(YOU).plays, level.rival);
        }
        if std::env::var("SHOW").is_ok() {
            println!("{}\n{}", level.key, testing::show(&start(level.key, 5, &rules), &rules));
        }
    }
}

#[test]
fn the_showcase_and_the_arena_have_everything() {
    let rules = ug_rules::rules();
    let w = start("showcase", 1, &rules);
    assert!(RoomKind::BUILT.iter().all(|k| w.rooms_of(ME, *k).next().is_some()));
    let things = |f: fn(&ThingKind) -> bool| w.things.iter().filter(|(_, t)| f(&t.kind)).count();
    assert_eq!((things(|t| matches!(t, ThingKind::Door { .. })), things(|t| matches!(t, ThingKind::Trap { .. }))), (7, 6));
    let mine: Vec<&Creature> = w.creatures.iter().map(|c| c.1).filter(|c| c.keeper == ME).collect();
    assert_eq!(mine.iter().filter(|c| c.kind == rules.worker()).count(), 6);
    assert_eq!(mine.len(), 30);
    assert_eq!(w.creatures.iter().filter(|(_, c)| c.captive.is_some()).count(), 4);
    // Everybody stands on open ground, and the dungeon hangs together.
    let who = Traveller { keeper: ME, fireproof: false, breaks: false };
    for (_, c) in w.creatures.iter() {
        assert!(w.links.joined(&w.map, who, w.core(ME).unwrap(), c.tile()), "{}", rules.kind(c.kind).id);
    }
    let w = start("arena", 1, &rules);
    assert_eq!(w.creatures.len(), 34);
    for (_, c) in w.creatures.iter() {
        assert!(w.links.joined(&w.map, who, focus(&w), c.tile()), "{}", rules.kind(c.kind).id);
    }
    assert!(!w.links.joined(&w.map, Traveller { breaks: true, ..who }, focus(&w), w.core(ME).unwrap()));
}

#[test]
fn a_saved_world_comes_back_the_same() {
    let rules = ug_rules::rules();
    for level in levels() {
        let bytes = save(&start(level.key, 3, &rules));
        assert!(save(&load(&bytes).unwrap()) == bytes, "{}", level.key);
    }
    assert!(load(b"[1,{}]").is_err() && load(b"rubbish").is_err() && load(&[]).is_err());
}

/// The clock of the world and this crate alone.
fn tick(w: &mut World, rules: &Rules) -> Vec<Event> {
    let mut out = Vec::new();
    w.begin();
    step(w, rules, &mut out);
    w.end();
    out
}

#[test]
fn eight_beaten_waves_win_and_a_lost_core_loses() {
    let rules = ug_rules::rules();
    let mut w = start("meadow", 1, &rules);
    let hero = rules.find("levyman").unwrap();
    w.tick = 1000;
    for wave in 1..=8 {
        w.town.wave = wave;
        let id = w.add_creature(&rules, Arrive { kind: hero, level: 1, keeper: HEROES, at: Tile::new(44, 44) });
        for _ in 0..20 {
            tick(&mut w, &rules);
        }
        assert_eq!((w.story.waves.len(), w.over), (usize::from(wave), None));
        w.creatures.get_mut(id).unwrap().driver = Driver::Down;
        let mut events = Vec::new();
        for _ in 0..20 {
            events.extend(tick(&mut w, &rules));
        }
        assert_eq!(events.contains(&Event::Over { winner: ME }), wave == 8);
    }
    let mut w = start("neighbours", 1, &rules);
    let core = w.state(YOU).core.unwrap();
    w.things.get_mut(core).unwrap().gone = true;
    assert_eq!(tick(&mut w, &rules), [Event::Over { winner: ME }]);
    let mut w = start("meadow", 1, &rules);
    w.keeper(ME).core = None;
    assert_eq!(tick(&mut w, &rules), [Event::Over { winner: HEROES }]);
}

#[test]
fn a_find_is_taken_by_who_walks_there_and_told_once() {
    let rules = ug_rules::rules();
    let mut w = start("meadow", 1, &rules);
    let at = w.things.iter().find(|(_, t)| t.kind == ThingKind::Find(FindKind::Worker)).unwrap().1.at.tile();
    w.add_creature(&rules, Arrive { kind: rules.worker(), level: 1, keeper: ME, at });
    let said = |e: &Event, w: &World| matches!(e, Event::Say(row) if matches!(&w.story.rows[usize::from(*row)].then[0], Then::Say(k) if k == "hint.find.worker"));
    let mut told = 0;
    for _ in 0..100 {
        told += tick(&mut w, &rules).iter().filter(|e| said(e, &w)).count();
    }
    assert_eq!((told, w.asks.arrive.len()), (1, 1));
}
