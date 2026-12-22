//! One tick of everything, in a fixed order. The game and the match program both call this and nothing else.
//!
//! Owner: lane `match`; the order of the systems is the coordinator's.

#![forbid(unsafe_code)]

pub mod check;
pub mod fuzz;
pub mod player;

use ug_contract::*;

pub fn step(w: &mut World, rules: &Rules) -> Vec<Event> {
    step_with(w, rules, |_| {})
}

/// The same, and tells after each system that it is done: the match program holds a watch to it.
pub fn step_with(w: &mut World, rules: &Rules, mut after: impl FnMut(&'static str)) -> Vec<Event> {
    let mut out = Vec::new();
    if w.over.is_some() {
        return out;
    }
    let o = &mut out;
    w.begin();
    after("begin");
    ug_level::step(w, rules, o);
    after("level");
    ug_invade::step(w, rules, o);
    after("invade");
    ug_rival::step(w, rules, o);
    after("rival");
    ug_land::orders(w, rules, o);
    after("land orders");
    ug_rooms::orders(w, rules, o);
    after("rooms orders");
    ug_craft::step(w, rules, o);
    after("craft");
    ug_magic::step(w, rules, o);
    after("magic");
    ug_life::step(w, rules, o);
    after("life");
    ug_cells::step(w, rules, o);
    after("cells");
    ug_work::step(w, rules, o);
    after("work");
    ug_fight::step(w, rules, o);
    after("fight");
    ug_land::walk(w, rules, o);
    after("walk");
    ug_land::settle(w, rules, o);
    after("land settle");
    ug_rooms::settle(w, rules, o);
    after("rooms settle");
    tally(&mut w.story.tally, o);
    w.end();
    after("end");
    out
}

fn tally(t: &mut Tally, events: &[Event]) {
    const ME: Keeper = Keeper(0);
    for e in events {
        match *e {
            Event::Dug(_, ME) => t.dug += 1,
            Event::GoldBanked(ME, gold, _) => t.gold += u32::from(gold),
            Event::Came(_, ME) => t.came += 1,
            Event::Died { keeper: ME, .. } => t.lost += 1,
            Event::Died { keeper, .. } if keeper != ME => t.slain += 1,
            _ => {}
        }
    }
}

/// A number that differs as soon as anything in the world differs. FNV-1a over the save.
pub fn print_of(w: &World) -> u64 {
    ug_level::save(w).iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// So many ticks with recorded commands, without any drawing.
pub fn play(w: &mut World, rules: &Rules, commands: &[Command], ticks: u32) {
    w.queue.extend(commands.iter().copied().filter(|c| c.tick > w.tick));
    for _ in 0..ticks {
        step(w, rules);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_game_twice_is_the_same() {
        let rules = ug_rules::rules();
        let run = || {
            let mut w = ug_level::start("neighbours", 7, &rules);
            play(
                &mut w,
                &rules,
                &[Command { tick: 5, by: Keeper(0), order: Order::Mark { from: Tile::new(12, 28), to: Tile::new(12, 31), on: true } }],
                1200,
            );
            print_of(&w)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn a_loaded_game_goes_on_as_the_saved_one() {
        let rules = ug_rules::rules();
        let mut w = ug_level::start("neighbours", 3, &rules);
        play(&mut w, &rules, &[], 600);
        let mut again = ug_level::load(&ug_level::save(&w)).unwrap();
        play(&mut w, &rules, &[], 600);
        play(&mut again, &rules, &[], 600);
        assert_eq!(print_of(&w), print_of(&again));
    }

    #[test]
    fn a_sensible_player_has_a_household_and_breaks_no_rule() {
        let rules = ug_rules::rules();
        let mut w = ug_level::start("meadow", 5, &rules);
        let (mut player, mut watch) = (player::Player::new(Keeper(0)), check::Watch::default());
        while w.tick < secs(390) {
            for order in player.think(&w, &rules) {
                w.send(Keeper(0), order);
            }
            watch.before(&w);
            let news = step(&mut w, &rules);
            watch.hear(&w, &rules, &news);
            if w.tick.is_multiple_of(check::EVERY) {
                assert_eq!(watch.look(&w, &rules), Vec::<String>::new(), "tick {}", w.tick);
            }
        }
        let guests = w.creatures.iter().filter(|(_, c)| c.keeper == Keeper(0) && !rules.kind(c.kind).worker).count();
        assert!(guests >= 5 && w.rooms.len() >= 7 && w.town.wave > 1, "{guests} guests, {} rooms", w.rooms.len());
    }
}
