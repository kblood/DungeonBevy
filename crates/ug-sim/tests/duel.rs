//! A shared game on the duel map, without pictures: it goes on after loading, the computer can sit in for somebody, and two
//! scripted people of the same grade fight it out.
//!
//! `cargo test -p ug-sim --test duel -- --ignored --nocapture` plays the long games and prints a line for each.

use ug_contract::*;
use ug_level::{Chair, Setup};
use ug_sim::{check, player::Player, print_of, step};

const ONE_SIDE: Keeper = Keeper(0);
const OTHER_SIDE: Keeper = Keeper(1);

fn duel(rules: &Rules, seed: u64, raids: bool) -> World {
    let chairs = [ONE_SIDE, OTHER_SIDE].map(|keeper| Chair { keeper, side: keeper.0, computer: None }).to_vec();
    ug_level::start_company(&Setup { land: "duel".into(), seed, difficulty: Difficulty::Normal, raids, goal: 0, chairs }, rules)
}
/// One tick with these people at the mouse.
fn turn(w: &mut World, rules: &Rules, players: &mut [(Keeper, Player)]) -> Vec<Event> {
    for (keeper, player) in players {
        for order in player.think(w, rules) {
            w.send(*keeper, order);
        }
    }
    step(w, rules)
}
fn both() -> Vec<(Keeper, Player)> {
    [ONE_SIDE, OTHER_SIDE].map(|k| (k, Player::new(k))).into()
}

#[test]
fn a_loaded_shared_game_goes_on_as_the_saved_one() {
    let rules = ug_rules::rules();
    let mut w = duel(&rules, 4, true);
    let mut players = both();
    while w.tick < secs(240) {
        turn(&mut w, &rules, &mut players);
    }
    assert!(w.company.tallies[0].dug > 0 && w.company.tallies[1].dug > 0);
    assert_eq!(w.company.tallies[0].dug, w.story.tally.dug);
    let mut again = ug_level::load(&ug_level::save(&w)).unwrap();
    assert_eq!(again.company, w.company);
    for _ in 0..secs(60) {
        step(&mut w, &rules);
        step(&mut again, &rules);
    }
    assert_eq!(print_of(&w), print_of(&again));
}

#[test]
fn the_computer_copes_with_a_dungeon_that_somebody_else_built() {
    let rules = ug_rules::rules();
    let mut w = duel(&rules, 3, true);
    let mut players = both();
    let mut watch = check::Watch::default();
    let mut sent = 0;
    while w.tick < secs(720) && w.over.is_none() {
        if w.tick == secs(360) {
            players.remove(0);
            w.send(ONE_SIDE, Order::Computer { on: true });
        }
        for (keeper, player) in &mut players {
            for order in player.think(&w, &rules) {
                w.send(*keeper, order);
            }
        }
        watch.before(&w);
        let news = step(&mut w, &rules);
        watch.hear(&w, &rules, &news);
        if players.len() == 1 {
            sent += w.queue.iter().filter(|c| c.by == ONE_SIDE && c.tick == w.tick + 1).count();
        }
        if w.tick.is_multiple_of(check::EVERY) {
            assert_eq!(watch.look(&w, &rules), Vec::<String>::new(), "tick {}", w.tick);
        }
    }
    let mind = w.state(ONE_SIDE).computer.as_ref().expect("the computer sits there");
    assert!(sent > 5 && mind.diary.len() > 3, "{sent} {:?}", mind.diary);
    w.send(ONE_SIDE, Order::Computer { on: false });
    step(&mut w, &rules);
    assert!(w.over.is_some() || w.state(ONE_SIDE).computer.is_none());
}

#[test]
fn a_game_goes_on_without_one_who_is_out() {
    let rules = ug_rules::rules();
    let mut w = duel(&rules, 5, true);
    w.company.sides[1] = w.company.sides[0];
    let mut players = both();
    while w.tick < secs(400) {
        if w.tick == secs(100) {
            w.send(OTHER_SIDE, Order::GiveUp);
        }
        turn(&mut w, &rules, &mut players);
    }
    assert!(w.company.is_out(OTHER_SIDE) && !w.state(OTHER_SIDE).plays);
}

#[test]
fn the_larger_wave_of_a_pair_changes_chairs() {
    let rules = ug_rules::rules();
    for (wave, keeper) in [(1, ONE_SIDE), (2, OTHER_SIDE), (3, OTHER_SIDE), (4, ONE_SIDE), (5, ONE_SIDE)] {
        let mut w = duel(&rules, 2, true);
        (w.town.wave, w.town.next_wave) = (wave, w.tick + 1);
        for _ in 0..3 {
            step(&mut w, &rules);
        }
        let party = w.town.parties.iter().find(|p| p.wave == wave).expect("the wave is there");
        assert_eq!(party.against, keeper, "wave {wave}");
        let entrance = w.town.entrance.expect("raids are on");
        assert_eq!(entrance.x > w.map.w / 2 - 1, keeper == OTHER_SIDE, "wave {wave}: {entrance:?}");
    }
}

#[test]
fn whoever_comes_back_finds_no_march_and_the_computer_no_locked_door() {
    let rules = ug_rules::rules();
    let mut w = duel(&rules, 2, false);
    let core = w.core(OTHER_SIDE).expect("he has an Ember");
    let door = Tile::new(core.x, core.y - 2);
    w.map[door].latch = Latch::Locked;
    w.add_thing(ThingKind::Door { kind: DoorKind::Wood, health: 100 }, door.middle(), OTHER_SIDE);
    w.send(OTHER_SIDE, Order::Computer { on: true });
    step(&mut w, &rules);
    step(&mut w, &rules);
    assert_eq!(w.map[door].latch, Latch::Shut);
    // As the computer orders it, one tick before the person is back.
    w.send(OTHER_SIDE, Order::Flag { at: Some(core) });
    w.send(OTHER_SIDE, Order::Computer { on: false });
    step(&mut w, &rules);
    assert!(w.state(OTHER_SIDE).computer.is_none() && w.state(OTHER_SIDE).magic.flag.is_none());
}

/// Who won and after how many seconds, and what is left of the two Embers.
fn fight(rules: &Rules, seed: u64, raids: bool) -> (Option<Keeper>, u32, [i32; 2]) {
    let mut w = duel(rules, seed, raids);
    let mut players = both();
    while w.tick < secs(2400) && w.over.is_none() {
        turn(&mut w, rules, &mut players);
    }
    let health = |k: Keeper| match w.state(k).core.and_then(|id| w.things.get(id)).map(|t| t.kind) {
        Some(ThingKind::Core { health }) => health.max(0),
        _ => 0,
    };
    (w.over, w.tick / HZ, [health(ONE_SIDE), health(OTHER_SIDE)])
}

#[test]
#[ignore = "twenty long games, for the numbers"]
fn equals_fight_it_out() {
    let rules = ug_rules::rules();
    for raids in [true, false] {
        let games: Vec<(u64, (Option<Keeper>, u32, [i32; 2]))> = std::thread::scope(|s| {
            let rules = &rules;
            let lanes: Vec<_> = (1..=10).map(|seed| s.spawn(move || (seed, fight(rules, seed, raids)))).collect();
            lanes.into_iter().map(|l| l.join().expect("a game panicked")).collect()
        });
        for (seed, (over, seconds, health)) in &games {
            println!("duel raids {raids} seed {seed}: over {over:?} after {seconds} s, embers {health:?}");
        }
    }
}
