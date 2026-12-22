//! A whole game without a picture: `cargo match --level neighbours --seed 1 --games 10 --minutes 40 [--two] [--show] [--assets <dir>]`.
//! `--two` lets the computer play the player's side as well. Prints one JSON line for each game.
//!
//! Owner: lane `match`.

use std::{collections::BTreeMap, path::Path, time::Instant};
use ug_contract::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: u64| value(name).and_then(|v| v.parse().ok()).unwrap_or(otherwise);
    let flag = |name: &str| args.iter().any(|a| a == name);
    let (rules, _) = ug_rules::load(Path::new(value("--assets").map_or("assets", String::as_str)));
    let level = value("--level").map_or("neighbours", String::as_str);
    let ticks = number("--minutes", 40) as u32 * 60 * HZ;
    for seed in (number("--seed", 1)..).take(number("--games", 1) as usize) {
        let began = Instant::now();
        let mut w = ug_level::start(level, seed, &rules);
        if flag("--two") {
            w.keeper(Keeper(0)).computer = Some(Rival { skill: 500, ..Rival::default() });
        }
        let mut events: BTreeMap<String, u32> = BTreeMap::new();
        while w.over.is_none() && w.tick < ticks {
            for e in ug_sim::step(&mut w, &rules) {
                let name = format!("{e:?}");
                *events.entry(name.split(['(', ' ', '{']).next().unwrap_or_default().to_owned()).or_default() += 1;
            }
        }
        let side = |k: u8| {
            let mine = w.creatures.iter().filter(|(_, c)| c.keeper == Keeper(k));
            let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
            mine.for_each(|(_, c)| *kinds.entry(&rules.kind(c.kind).id).or_default() += 1);
            let state = w.state(Keeper(k));
            serde_json::json!({ "gold": state.stock.gold, "tiles": state.stock.territory, "creatures": kinds, "knows": state.craft.knows.len() })
        };
        let stuck = w.creatures.iter().filter(|(_, c)| c.walk.state == Going::NoWay).count();
        println!(
            "{}",
            serde_json::json!({
                "level": level, "seed": seed, "winner": w.over.map(|k| k.0), "minutes": w.tick / 60 / HZ, "keeper0": side(0), "keeper1": side(1),
                "wave": w.town.wave, "knowledge": w.town.knowledge, "escaped": w.town.escaped, "tally": w.story.tally, "stuck": stuck, "events": events,
                "print": format!("{:016x}", ug_sim::print_of(&w)), "ms": began.elapsed().as_millis() as u64,
            })
        );
        if flag("--show") {
            println!("{}", testing::show(&w, &rules));
        }
    }
}
