//! Keepers of one side are friends: in a game without pictures nobody of the team hits, downs or jails another, neither between two
//! scripted people nor with the computer in the team. Owner: lane `friends`.

use ug_contract::*;
use ug_level::{Chair, Setup};
use ug_sim::{player::Player, step};

const ONE_TEAM: [Keeper; 2] = [Keeper(0), Keeper(1)];

fn team(rules: &Rules, seed: u64, computer: Option<u16>) -> World {
    let chairs = vec![Chair { keeper: ONE_TEAM[0], side: 1, computer: None }, Chair { keeper: ONE_TEAM[1], side: 1, computer }];
    ug_level::start_company(&Setup { land: "duel".into(), seed, difficulty: Difficulty::Normal, raids: false, goal: 0, chairs }, rules)
}

/// Whether the event hurts or takes one of the team: a creature hit or downed or jailed, a door or trap of the team hit.
fn hurts_a_friend(w: &World, e: &Event) -> bool {
    let mine = |k: &Keeper| ONE_TEAM.contains(k);
    match e {
        Event::Hit { whom: Foe::Creature(id), .. } | Event::Downed(id, _) => w.creatures.get(*id).is_some_and(|c| mine(&c.keeper)),
        Event::Hit { whom: Foe::Thing(id), .. } => w.things.get(*id).is_some_and(|t| mine(&t.owner)),
        Event::Jailed(id, _) => w.creatures.get(*id).is_some_and(|c| mine(&c.keeper)),
        _ => false,
    }
}

/// Plays `minutes` with the given people at the mouse and counts what hurts a friend.
fn play(w: &mut World, rules: &Rules, players: &mut [(Keeper, Player)], minutes: u32) -> usize {
    let mut hurt = 0;
    while w.tick < secs(60 * minutes) && w.over.is_none() {
        for (keeper, player) in players.iter_mut() {
            for order in player.think(w, rules) {
                w.send(*keeper, order);
            }
        }
        for e in step(w, rules) {
            if hurts_a_friend(w, &e) {
                hurt += 1;
            }
        }
    }
    hurt
}

#[test]
fn two_people_on_one_side_hurt_nobody_of_it() {
    let rules = ug_rules::rules();
    let mut w = team(&rules, 2, None);
    let mut players: Vec<(Keeper, Player)> = ONE_TEAM.iter().map(|k| (*k, Player::new(*k))).collect();
    assert_eq!(play(&mut w, &rules, &mut players, 10), 0);
    assert!(w.company.tallies[0].dug > 0 && w.company.tallies[1].dug > 0);
}

#[test]
fn a_person_and_the_computer_on_one_side_hurt_nobody_of_it() {
    let rules = ug_rules::rules();
    let mut w = team(&rules, 3, Some(600));
    let mut players = vec![(ONE_TEAM[0], Player::new(ONE_TEAM[0]))];
    assert_eq!(play(&mut w, &rules, &mut players, 10), 0);
    assert!(w.tick >= secs(600) || w.over.is_some());
    assert!(w.company.tallies[1].dug > 0, "the computer of the team dug nothing");
}
