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
    assert!(w.creatures.len() > 40);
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

#[test]
fn a_sleeper_joins_whoever_reaches_him_and_a_captain_is_followed_to_his_end() {
    let rules = ug_rules::rules();
    let mut w = start("cellar", 1, &rules);
    let (id, at) = w.creatures.iter().find(|(_, c)| c.keeper == NOBODY).map(|(id, c)| (id, c.tile())).unwrap();
    for _ in 0..40 {
        tick(&mut w, &rules);
    }
    assert_eq!(w.creatures.get(id).unwrap().keeper, NOBODY);
    w.add_creature(&rules, Arrive { kind: rules.worker(), level: 1, keeper: ME, at });
    let mut came = 0;
    for _ in 0..100 {
        came += tick(&mut w, &rules).iter().filter(|e| matches!(e, Event::Came(who, _) if *who == id)).count();
    }
    assert_eq!((w.creatures.get(id).unwrap().keeper, came), (ME, 1));

    // The last level is won over the marshal, wherever he falls, and not before.
    let mut w = start("siege", 1, &rules);
    let wave = w.story.raids[0].wave;
    w.tick = 1000;
    for earlier in 1..wave {
        w.town.wave = earlier;
        for _ in 0..20 {
            tick(&mut w, &rules);
        }
    }
    w.town.wave = wave;
    let captain = w.story.raids[0].captain;
    let who = w.add_creature(&rules, Arrive { kind: captain, level: 3, keeper: HEROES, at: Tile::new(30, 8) });
    for _ in 0..40 {
        tick(&mut w, &rules);
    }
    assert_eq!((w.story.raids[0].who, w.over), (Some(who), None));
    w.creatures.get_mut(who).unwrap().driver = Driver::Down;
    let won = (0..40).any(|_| tick(&mut w, &rules).contains(&Event::Over { winner: ME }));
    assert!(won);
}

#[test]
fn the_difficulty_stands_behind_the_key() {
    let rules = ug_rules::rules();
    let [easy, fair, hard] = ["meadow:easy", "meadow", "meadow:hard"].map(|key| {
        let w = start(key, 1, &rules);
        assert_eq!((key_of(&w).as_str(), w.story.level.as_str()), (key, "meadow"));
        (w.town.next_wave, w.state(ME).stock.gold)
    });
    assert!(easy.0 > fair.0 && fair.0 > hard.0 && easy.1 > fair.1 && fair.1 > hard.1);
    assert_eq!((next_chapter("cellar"), next_chapter("siege"), next_chapter("arena")), (Some("meadow"), None, None));
}

// ---- several people ------------------------------------------------------------------------------------------------------------

fn duel(seed: u64, sides: [u8; 2]) -> World {
    let chairs = [ME, YOU].map(|keeper| Chair { keeper, side: sides[usize::from(keeper.0)], computer: None });
    let setup = Setup { land: "duel".into(), seed, difficulty: Difficulty::Normal, raids: true, goal: 0, chairs: chairs.to_vec() };
    start_company(&setup, &ug_rules::rules())
}

#[test]
fn the_duel_is_the_same_from_both_corners() {
    for seed in 0..12 {
        let w = duel(seed, [0, 1]);
        let turn = |t: Tile| Tile::new(w.map.w - 1 - t.x, w.map.h - 1 - t.y);
        let swap = |k: Keeper| match k {
            ME => YOU,
            YOU => ME,
            other => other,
        };
        for t in w.map.tiles() {
            let (a, b) = (&w.map[t], &w.map[turn(t)]);
            assert_eq!((a.ground, a.hard, a.left, a.latch, swap(a.owner)), (b.ground, b.hard, b.left, b.latch, b.owner), "{t:?}");
            assert_eq!((a.seen.has(ME), a.seen.has(YOU)), (b.seen.has(YOU), b.seen.has(ME)), "{t:?}");
            assert_eq!(w.room_at(t).map(|r| r.1.kind), w.room_at(turn(t)).map(|r| r.1.kind), "{t:?}");
        }
        let things: Vec<(String, Tile, Keeper)> =
            w.things.iter().map(|(_, t)| (format!("{:?}", t.kind), t.at.tile(), t.owner)).collect();
        for (kind, at, owner) in &things {
            assert!(things.contains(&(kind.clone(), turn(*at), swap(*owner))), "{seed}: {kind} at {at:?}");
        }
        let beings: Vec<(KindId, u8, Tile, Keeper)> =
            w.creatures.iter().map(|(_, c)| (c.kind, c.level, c.tile(), c.keeper)).collect();
        for (kind, level, at, keeper) in &beings {
            assert!(beings.contains(&(*kind, *level, turn(*at), swap(*keeper))), "{seed}: {kind:?} at {at:?}");
        }
        assert!(w.state(ME).computer.is_none() && w.state(YOU).computer.is_none() && w.story.tasks.is_empty());
        assert_eq!((focus_of(&w, ME), turn(focus_of(&w, YOU))), (focus(&w), focus(&w)));
    }
}

#[test]
fn whoever_gives_up_leaves_the_land_to_the_other_side() {
    let rules = ug_rules::rules();
    for (quits, wins) in [(YOU, ME), (ME, YOU)] {
        let mut w = duel(1, [0, 1]);
        w.send(quits, Order::GiveUp);
        assert_eq!(tick(&mut w, &rules), [Event::CoreLost(quits), Event::Over { winner: wins }]);
        assert!(w.won(wins) && !w.won(quits) && w.company.is_out(quits));
    }
    // Both in the same tick: nobody.
    let mut w = duel(1, [0, 1]);
    w.send(ME, Order::GiveUp);
    w.send(YOU, Order::GiveUp);
    assert!(tick(&mut w, &rules).contains(&Event::Over { winner: HEROES }));
    // Friends: the game goes on without the one, until the other falls too.
    let mut w = duel(1, [0, 0]);
    w.send(YOU, Order::GiveUp);
    tick(&mut w, &rules);
    assert!(w.over.is_none() && !w.state(YOU).plays && w.company.is_out(YOU));
    w.send(ME, Order::GiveUp);
    tick(&mut w, &rules);
    assert_eq!(w.over, Some(HEROES));
}

#[test]
fn the_computer_takes_a_dungeon_over_and_gives_it_back() {
    let rules = ug_rules::rules();
    let mut w = duel(1, [0, 1]);
    w.send(YOU, Order::Computer { on: true });
    tick(&mut w, &rules);
    assert!(w.state(YOU).computer.is_some() && w.state(ME).computer.is_none());
    w.send(YOU, Order::Computer { on: false });
    tick(&mut w, &rules);
    assert!(w.state(YOU).computer.is_none());
}

#[test]
fn alone_the_company_is_not_in_the_save() {
    let rules = ug_rules::rules();
    let saved = |w: &World| String::from_utf8(save(w)).unwrap().contains("\"company\"");
    assert!(!saved(&start("neighbours", 1, &rules)));
    assert!(saved(&duel(1, [0, 1])));
}

// ---- the land of four ----------------------------------------------------------------------------------------------------------

fn four(seed: u64, goal: u16) -> World {
    let chairs = (0..4).map(|k| Chair { keeper: Keeper(k), side: k, computer: None }).collect();
    let setup = Setup { land: "corners".into(), seed, difficulty: Difficulty::Normal, raids: true, goal, chairs };
    start_company(&setup, &ug_rules::rules())
}

#[test]
fn the_land_of_four_is_the_same_quarter_turned() {
    let quarter = |k: Keeper| if k < HEROES { Keeper((k.0 + 1) % 4) } else { k };
    let turn = |t: Tile| Tile::new(crate::corners::SIDE - 1 - t.y, t.x);
    for seed in [0, 1, 6, 11] {
        let w = four(seed, 0);
        for t in w.map.tiles() {
            let (a, b) = (&w.map[t], &w.map[turn(t)]);
            let same = (a.ground, a.hard, a.left, a.latch, quarter(a.owner)) == (b.ground, b.hard, b.left, b.latch, b.owner);
            assert!(same, "{seed}: {t:?}");
            assert_eq!(w.room_at(t).map(|r| r.1.kind), w.room_at(turn(t)).map(|r| r.1.kind), "{seed}: {t:?}");
        }
        let things: Vec<(String, Tile, Keeper)> = w.things.iter().map(|(_, t)| (format!("{:?}", t.kind), t.at.tile(), t.owner)).collect();
        for (kind, at, owner) in &things {
            assert!(things.contains(&(kind.clone(), turn(*at), quarter(*owner))), "{seed}: {kind} at {at:?}");
        }
        let beings: Vec<(KindId, u8, Tile, Keeper)> = w.creatures.iter().map(|(_, c)| (c.kind, c.level, c.tile(), c.keeper)).collect();
        for (kind, level, at, keeper) in &beings {
            assert!(beings.contains(&(*kind, *level, turn(*at), quarter(*keeper))), "{seed}: {kind:?} at {at:?}");
        }
    }
}

#[test]
fn everybody_gets_as_many_and_as_strong_waves_for_two_three_and_four() {
    for (standing, seed) in (2..=4u8).flat_map(|n| (1..=4).map(move |s| (n, s))) {
        let mut w = four(seed, 0);
        for k in standing..4 {
            w.keeper(Keeper(k)).plays = false;
        }
        let (mut count, mut sum) = ([0u32; 4], [0u32; 4]);
        for wave in 1..=12u16 {
            let k = usize::from(crate::fall::whom(&w, wave).unwrap_or_default().0);
            count[k] += 1;
            sum[k] += u32::from(wave);
        }
        let (got, rest) = (&count[..usize::from(standing)], &count[usize::from(standing)..]);
        assert!(got.iter().all(|c| *c == 12 / u32::from(standing)) && rest.iter().all(|c| *c == 0), "{standing}: {count:?}");
        let used = &sum[..usize::from(standing)];
        assert!(used.iter().max().unwrap() - used.iter().min().unwrap() <= 1, "{standing}: {sum:?}");
    }
}

#[test]
fn a_side_wins_once_its_goal_of_beaten_waves_is_reached() {
    let rules = ug_rules::rules();
    let mut w = start_company(
        &Setup {
            land: "duel".into(),
            seed: 1,
            difficulty: Difficulty::Normal,
            raids: true,
            goal: 2,
            chairs: [ME, YOU].map(|keeper| Chair { keeper, side: 0, computer: None }).to_vec(),
        },
        &rules,
    );
    assert_eq!(w.company.goal, 2);
    w.story.waves.push(WaveNote { came: 0, beaten: true, ..WaveNote::default() });
    assert!(!tick(&mut w, &rules).contains(&Event::Over { winner: ME }));
    // A wave that is still up does not count yet.
    w.story.waves.push(WaveNote { came: 0, ..WaveNote::default() });
    assert!(!tick(&mut w, &rules).contains(&Event::Over { winner: ME }));
    w.story.waves.last_mut().unwrap().beaten = true;
    assert!(tick(&mut w, &rules).contains(&Event::Over { winner: ME }));
    assert!(w.won(ME) && w.won(YOU));
}

#[test]
fn a_side_that_has_lost_one_still_wins_under_its_lowest_number() {
    let rules = ug_rules::rules();
    let chairs = (0..4).map(|k| Chair { keeper: Keeper(k), side: 0, computer: None }).collect();
    let setup = Setup { land: "corners".into(), seed: 3, difficulty: Difficulty::Normal, raids: true, goal: 1, chairs };
    let mut w = start_company(&setup, &rules);
    w.send(ME, Order::GiveUp);
    tick(&mut w, &rules);
    assert!(!w.state(ME).plays && w.over.is_none());
    w.story.waves.push(WaveNote { came: 0, beaten: true, ..WaveNote::default() });
    assert!(tick(&mut w, &rules).contains(&Event::Over { winner: ME }));
    assert!(w.won(Keeper(2)));
}

#[test]
fn a_fallen_ones_creatures_wake_for_whoever_finds_them_and_his_orders_do_nothing() {
    let rules = ug_rules::rules();
    let mut w = four(2, 0);
    let spot = crate::corners::ember(1);
    let id = w.add_creature(&rules, Arrive { kind: rules.find("gloop").unwrap(), level: 2, keeper: Keeper(1), at: spot });
    w.send(Keeper(1), Order::GiveUp);
    tick(&mut w, &rules);
    assert!(!w.state(Keeper(1)).plays);
    assert_eq!(w.creatures.get(id).unwrap().keeper, NOBODY);
    assert!(!w.creatures.iter().any(|(_, c)| c.keeper == Keeper(1)));
    w.send(Keeper(1), Order::Flag { at: Some(spot) });
    tick(&mut w, &rules);
    assert!(w.state(Keeper(1)).magic.flag.is_none() && w.queue.iter().all(|c| c.by != Keeper(1)));
    w.send(Keeper(1), Order::Drop { at: spot, all: true });
    w.send(Keeper(1), Order::Build { room: RoomKind::Gate, from: spot, to: spot });
    tick(&mut w, &rules);
    assert!(w.queue.iter().all(|c| c.by != Keeper(1)));
    w.add_creature(&rules, Arrive { kind: rules.worker(), level: 1, keeper: ME, at: spot });
    let mut came = false;
    for _ in 0..60 {
        came |= tick(&mut w, &rules).contains(&Event::Came(id, ME));
    }
    assert!(came && w.creatures.get(id).unwrap().keeper == ME);
}

#[test]
fn the_prisoners_of_a_fallen_one_go_free_and_his_own_stay_where_they_sit() {
    let rules = ug_rules::rules();
    let mut w = four(2, 0);
    let mut add = |keeper: Keeper, of: Keeper| {
        let id = w.add_creature(&rules, Arrive { kind: rules.find("gloop").unwrap(), level: 2, keeper, at: crate::corners::ember(usize::from(of.0)) });
        let c = w.creatures.get_mut(id).unwrap();
        c.captive = Some(Captive { of, fate: Fate::Hold, since: 0, done: 0, ticks: 0, nerve: 0 });
        c.give(Driver::Captive);
        id
    };
    let (guest, own) = (add(Keeper(2), Keeper(1)), add(Keeper(1), Keeper(3)));
    let sleeper = w.add_creature(&rules, Arrive { kind: rules.find("gloop").unwrap(), level: 2, keeper: Keeper(1), at: crate::corners::ember(1) });
    let foe = w.add_creature(&rules, Arrive { kind: rules.find("levyman").unwrap(), level: 2, keeper: HEROES, at: crate::corners::ember(1) });
    w.creatures.get_mut(foe).unwrap().fight.foe = Some(Foe::Creature(sleeper));
    w.creatures.get_mut(sleeper).unwrap().fight.foe = Some(Foe::Creature(foe));
    w.send(Keeper(1), Order::GiveUp);
    tick(&mut w, &rules);
    let c = w.creatures.get(guest).unwrap();
    assert!(c.captive.is_none() && c.keeper == Keeper(2) && c.driver == Driver::Life);
    let c = w.creatures.get(own).unwrap();
    assert!(c.captive.is_some_and(|p| p.of == Keeper(3)) && c.keeper == HEROES);
    assert_eq!(w.creatures.get(sleeper).unwrap().keeper, NOBODY);
    assert!([foe, sleeper].iter().all(|id| w.creatures.get(*id).unwrap().fight.foe.is_none()), "nobody fights a sleeper");
}
