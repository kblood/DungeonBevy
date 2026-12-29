//! A whole game without a picture:
//! `cargo match --level neighbours --seed 1 --games 10 --minutes 40 [--two] [--play] [--brief] [--times] [--show] [--wits] [--assets <dir>]`.
//! `--grade slow|fair|good` is how well that person plays, `--skill <0 to 1000>` how well the computer does.
//! `--two` lets the computer play the player's side as well, `--play` the scripted person of `ug_sim::player`. Prints one JSON line for
//! each game; `--brief` a line for each minute and what is broken instead; `--times` what each system costs.
//! `--most <n>` is how many creatures a keeper can have.
//! `--fuzz` sends random orders in heaps, sensible and not; `--twin` plays the same game twice side by side, saves and loads the second one
//! each minute, and tells when they are no longer the same; `--worst <n>` tells of the n longest ticks what took so long.
//! `--wits` counts what creatures and heroes do on their own account.
//! `--lie` lets the way to the Ember fall in when a wave comes, if the town knows it: do they walk to where it was?
//! `--map <minute>` draws the dungeon every so many minutes. The program fails when a rule of `ug_sim::check` was broken.
//!
//! Owner: lane `match`.

use std::{collections::BTreeMap, path::Path, process::ExitCode, time::Instant};
use ug_contract::*;
use ug_sim::{
    check,
    fuzz::Fuzz,
    player::{Grade, Player},
};

const ME: Keeper = Keeper(0);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: u64| value(name).and_then(|v| v.parse().ok()).unwrap_or(otherwise);
    let flag = |name: &str| args.iter().any(|a| a == name);
    let (mut rules, _) = ug_rules::load(Path::new(value("--assets").map_or("assets", String::as_str)));
    rules.base.most_creatures = number("--most", rules.base.most_creatures.into()) as u16;
    let level = value("--level").map_or("neighbours", String::as_str);
    let ticks = number("--minutes", 40) as u32 * 60 * HZ;
    let brief = flag("--brief");
    let map_every = number("--map", 0) as u32 * 60 * HZ;
    let most_worst = number("--worst", 0) as usize;
    let grade = value("--grade").and_then(|name| Grade::named(name)).unwrap_or_default();
    let (mut faults, mut won) = (0, 0);
    for seed in (number("--seed", 1)..).take(number("--games", 1) as usize) {
        let began = Instant::now();
        let mut w = ug_level::start(level, seed, &rules);
        if flag("--two") {
            w.keeper(ME).computer = Some(Rival { skill: 500, ..Rival::default() });
        }
        for mind in w.keepers.iter_mut().filter_map(|k| k.computer.as_mut()) {
            mind.skill = number("--skill", mind.skill.into()) as u16;
        }
        let mut player = (flag("--play") && level != "arena").then(|| Player::of(ME, grade));
        let mut watch = check::Watch::default();
        let mut events: BTreeMap<String, u32> = BTreeMap::new();
        let mut broken: BTreeMap<String, (u32, u32, String)> = BTreeMap::new();
        let mut times: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
        let mut wits: BTreeMap<Whim, Vec<u32>> = BTreeMap::new();
        let mut slowest = (0u64, 0u32);
        let mut gates = 0;
        let fuzz = flag("--fuzz").then(|| Fuzz::new(ME));
        if let Some(f) = fuzz.as_ref().filter(|_| seed % 2 == 0) {
            f.spoil(&mut w);
        }
        let mut twin = flag("--twin").then(|| again(&w));
        let mut worst: Vec<(u64, u32, String)> = Vec::new();
        let mut raids: Vec<Raid> = Vec::new();
        let mut diary = 0;
        while w.over.is_none() && w.tick < ticks {
            if let Some(p) = &mut player {
                for order in p.think(&w, &rules) {
                    w.send(ME, order);
                }
            }
            if let Some(f) = &fuzz {
                for (by, order) in f.think(&w, &rules) {
                    w.send(by, order);
                }
            }
            watch.before(&w);
            // With a twin each tick is timed twice and the shorter one counts: the machine has other things to do as well.
            let mut second: Vec<u64> = Vec::new();
            if let Some(t) = &mut twin {
                t.queue.clone_from(&w.queue);
                let mut last = Instant::now();
                ug_sim::step_with(t, &rules, |_| {
                    second.push(last.elapsed().as_nanos() as u64);
                    last = Instant::now();
                });
            }
            let mut parts: Vec<(u64, &str)> = Vec::new();
            let (mut last, mut all) = (Instant::now(), 0);
            let mut second = second.into_iter();
            let news = ug_sim::step_with(&mut w, &rules, |system| {
                let ns = (last.elapsed().as_nanos() as u64).min(second.next().unwrap_or(u64::MAX));
                let row = times.entry(system).or_default();
                (row.0, row.1) = (row.0 + ns, row.1.max(ns));
                all += ns;
                if ns > 100_000 && most_worst > 0 {
                    parts.push((ns / 1000, system));
                }
                last = Instant::now();
            });
            slowest = slowest.max((all, w.tick));
            if most_worst > 0 && all > 200_000 {
                worst.push((all / 1000, w.tick, format!("{parts:?} {}", busy(&news))));
                worst.sort_unstable_by_key(|x| std::cmp::Reverse(x.0));
                worst.truncate(most_worst);
            }
            if let Some(t) = twin.as_mut().filter(|_| w.tick.is_multiple_of(60 * HZ) || w.over.is_some()) {
                let (a, b) = (ug_level::save(&w), ug_level::save(t));
                if let Some(at) = a.iter().zip(&b).position(|(a, b)| a != b).or((a.len() != b.len()).then(|| a.len().min(b.len()))) {
                    let show = |s: &[u8]| String::from_utf8_lossy(&s[at.saturating_sub(160)..(at + 60).min(s.len())]).into_owned();
                    let row = broken.entry("twin".into()).or_insert_with(|| (0, w.tick, format!("twin: {}\n  or {}", show(&a), show(&b))));
                    row.0 += 1;
                }
                *t = again(&w);
            }
            watch.hear(&w, &rules, &news);
            chronicle(&w, &rules, &news, &mut raids);
            if brief {
                for (nr, mind) in w.keepers.iter().enumerate().filter_map(|(nr, k)| Some((nr, k.computer.as_ref()?))) {
                    for (tick, text) in mind.diary.iter().filter(|d| d.0 > diary) {
                        println!("  {:2}:{:02} keeper {nr} thinks: {text}", tick / HZ / 60, tick / HZ % 60);
                    }
                }
                diary = w.tick;
            }
            for e in &news {
                if brief {
                    tell(&w, &rules, e);
                }
                if let Event::Whim { what, .. } = e {
                    wits.entry(*what).or_default().push(w.tick / HZ);
                }
                let name = format!("{e:?}");
                if flag("--lie") && matches!(e, Event::WaveComes { .. }) {
                    lie(&mut w, &rules);
                }
                *events.entry(name.split(['(', ' ', '{']).next().unwrap_or_default().to_owned()).or_default() += 1;
            }
            if w.tick.is_multiple_of(check::EVERY) {
                for fault in watch.look(&w, &rules) {
                    let sort = fault.split(':').next().unwrap_or_default().to_owned();
                    let row = broken.entry(sort).or_insert((0, w.tick, fault));
                    row.0 += 1;
                }
            }
            let mine = w.rooms_of(ME, RoomKind::Gate).count();
            if brief && mine != gates {
                println!("  {:2}:{:02} keeper 0 has {mine} gates", w.tick / HZ / 60, w.tick / HZ % 60);
            }
            gates = mine;
            if brief && w.tick.is_multiple_of(60 * HZ) {
                minute(&w, &rules);
            }
            if map_every > 0 && w.tick.is_multiple_of(map_every) {
                println!("{}", testing::show(&w, &rules));
            }
        }
        faults += broken.len();
        won += u32::from(w.over == Some(ME));
        for (count, tick, fault) in broken.values() {
            eprintln!("BROKEN {level} seed {seed}, {count} times, first at tick {tick}: {fault}");
        }
        for (us, tick, what) in &worst {
            println!("  tick {tick}: {us} us, {what}");
        }
        let sum: u64 = times.values().map(|t| t.0).sum();
        let ran = u64::from(w.tick.max(1));
        if flag("--wits") {
            // How often a player can see each of them.
            println!("wits of seed {seed} in {} minutes:", w.tick / HZ / 60);
            for (what, when) in &wits {
                let times: Vec<String> = when.iter().take(12).map(|s| format!("{}:{:02}", s / 60, s % 60)).collect();
                println!("  {what:?} {} times: {}", when.len(), times.join(" "));
            }
        }
        if flag("--times") {
            let mut rows: Vec<_> = times.iter().collect();
            rows.sort_by_key(|r| std::cmp::Reverse(r.1.0));
            for (system, (all, most)) in rows {
                println!("{system:>13} {:7.2} us a tick, at most {:8.1} us", *all as f64 / ran as f64 / 1000.0, *most as f64 / 1000.0);
            }
        }
        if brief {
            println!(
                "seed {seed}: winner {:?} after {}:{:02}, tick {:.1} us on average, {:.0} us at most (tick {}), {} rules broken\n  {events:?}",
                w.over.map(|k| k.0),
                w.tick / HZ / 60,
                w.tick / HZ % 60,
                sum as f64 / ran as f64 / 1000.0,
                slowest.0 as f64 / 1000.0,
                slowest.1,
                broken.len()
            );
        } else {
            let faults: Vec<_> =
                broken.values().map(|(n, tick, what)| serde_json::json!({ "times": n, "tick": tick, "what": what })).collect();
            println!(
                "{}",
                serde_json::json!({
                    "level": level, "seed": seed, "winner": w.over.map(|k| k.0), "minutes": w.tick / 60 / HZ, "keeper0": side(&w, &rules, 0),
                    "keeper1": side(&w, &rules, 1), "wave": w.town.wave, "knowledge": w.town.knowledge, "escaped": w.town.escaped,
                    "tally": w.story.tally, "raids": raids, "broken": faults, "events": events, "print": format!("{:016x}", ug_sim::print_of(&w)),
                    "ms": began.elapsed().as_millis() as u64, "us_a_tick": sum / ran / 1000, "us_at_most": slowest.0 / 1000,
                })
            );
        }
        if flag("--show") {
            println!("{}", testing::show(&w, &rules));
        }
    }
    println!("seeds of {level}: keeper 0 won {won} of {}", number("--games", 1));
    if faults == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

/// The same world, out of its own save.
fn again(w: &World) -> World {
    ug_level::load(&ug_level::save(w)).expect("a save can be loaded")
}

/// How many events of each sort a tick had.
fn busy(events: &[Event]) -> String {
    let mut count: BTreeMap<String, u32> = BTreeMap::new();
    for e in events {
        let name = format!("{e:?}");
        *count.entry(name.split(['(', ' ', '{']).next().unwrap_or_default().to_owned()).or_default() += 1;
    }
    format!("{count:?}")
}

/// What became of a wave: heroes, their level, how many got home; what it cost keeper 0 and how low his Ember fell, in hundredths.
#[derive(Default, serde::Serialize)]
struct Raid {
    size: u8,
    level: u8,
    home: u32,
    beaten: u32,
    lost: u32,
    ember: i32,
    /// Seconds from the first hero to the last one beaten or gone.
    lasts: u32,
}
fn chronicle(w: &World, rules: &Rules, news: &[Event], raids: &mut Vec<Raid>) {
    let ember = match w.things.get(w.state(ME).core.unwrap_or_default()).map(|t| t.kind) {
        Some(ThingKind::Core { health }) => health.max(0) * 100 / rules.base.core.max(1),
        _ => 0,
    };
    if raids.is_empty() {
        raids.push(Raid { ember, ..Raid::default() });
    }
    for e in news {
        if let Event::WaveComes { size, .. } = *e {
            raids.push(Raid { size, ember, ..Raid::default() });
        }
        let since = w.story.waves.last().map_or(0, |n| w.tick.saturating_sub(n.came) / HZ);
        let Some(raid) = raids.last_mut() else { return };
        match *e {
            Event::Came(..) | Event::WaveComes { .. } => {}
            Event::Escaped(..) => (raid.home, raid.lasts) = (raid.home + 1, since),
            Event::Downed(id, _) => {
                if let Some(c) = w.creatures.get(id).filter(|c| c.keeper == HEROES) {
                    (raid.level, raid.beaten, raid.lasts) = (raid.level.max(c.level), raid.beaten + 1, since);
                }
            }
            Event::Died { keeper: ME, kind, .. } if !rules.kind(kind).worker => raid.lost += 1,
            _ => {}
        }
    }
    if let Some(raid) = raids.last_mut() {
        raid.ember = raid.ember.min(ember);
    }
}

/// The player's best trick: what the town has on its map is no longer true.
fn lie(w: &mut World, rules: &Rules) {
    let (Some(from), Some(core)) = (w.town.entrance, w.core(ME)) else { return };
    let heard = w.town.known.iter().filter(|r| !matches!(r, Rumour::Unknown | Rumour::Solid)).count();
    let ember = w.town.known.get(w.map.nr(core)) == Some(&Rumour::Room(RoomKind::Core));
    println!("  {:2}:{:02} the town knows {heard} tiles, the Ember: {ember}", w.tick / HZ / 60, w.tick / HZ % 60);
    let who = Traveller { keeper: HEROES, fireproof: false, breaks: true };
    let Some(way) = way_to(&w.map, &w.links, who, from, core) else { return };
    let good = |t: &&Tile| {
        w.map[**t].owner == ME && w.map[**t].room.is_none() && w.town.known[w.map.nr(**t)] == Rumour::Floor && t.far(core) > 60
    };
    let Some(at) = way.tiles.iter().rev().find(good).copied() else { return };
    let spell = SpellKind::CaveIn;
    w.keeper(ME).craft.knows.insert(Goods::Spell(spell));
    w.keeper(ME).magic.mana = w.keeper(ME).magic.mana.max(rules.spell(spell).mana * 10 + 10);
    w.send(ME, Order::Cast { spell, at, whom: None });
    println!("  {:2}:{:02} the way falls in at {},{}", w.tick / HZ / 60, w.tick / HZ % 60, at.x, at.y);
}

fn side(w: &World, rules: &Rules, k: u8) -> serde_json::Value {
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for (_, c) in w.creatures.iter().filter(|(_, c)| c.keeper == Keeper(k)) {
        *kinds.entry(&rules.kind(c.kind).id).or_default() += 1;
    }
    let state = w.state(Keeper(k));
    serde_json::json!({ "gold": state.stock.gold, "tiles": state.stock.territory, "creatures": kinds, "knows": state.craft.knows.len() })
}

/// The rare things, as they happen.
fn tell(w: &World, rules: &Rules, e: &Event) {
    let time = format!("  {:2}:{:02}", w.tick / HZ / 60, w.tick / HZ % 60);
    let kind = |id: CreatureId| w.creatures.get(id).map_or("?", |c| rules.kind(c.kind).id.as_str());
    match *e {
        Event::Came(id, k) => println!("{time} {} {} comes to keeper {}", kind(id), id.0, k.0),
        Event::Left(id, k) => println!("{time} {} {} leaves keeper {}", kind(id), id.0, k.0),
        Event::Built(room, k) => {
            println!("{time} keeper {} builds {:?}", k.0, w.rooms.get(room).map(|r| (r.kind, r.tiles.len(), r.worth)));
        }
        Event::WaveComes { wave, at, size } => println!("{time} WAVE {wave}, {size} strong, at {},{}", at.x, at.y),
        Event::Downed(id, at) => println!("{time} {} {} is down at {},{}", kind(id), id.0, at.tile().x, at.tile().y),
        Event::Died { who, kind, keeper, .. } => println!("{time} {} {} of {} is gone", rules.kind(kind).id, who.0, keeper.0),
        Event::Jailed(id, k) => println!("{time} {} {} jailed by {}", kind(id), id.0, k.0),
        Event::Turned(id, k) => println!("{time} {} {} changes to {}", kind(id), id.0, k.0),
        Event::Withered { who, rises, .. } => println!("{time} captive {} withers, rises: {rises}", who.0),
        Event::BrokeOut(id, k) => println!("{time} {} {} breaks out of {}", kind(id), id.0, k.0),
        Event::Escaped(id, tiles) => println!("{time} hero {} gets home with {tiles} tiles", id.0),
        Event::Learned(k, what) => println!("{time} keeper {} learns {what:?}", k.0),
        Event::Refused(k, _, why) => println!("{time} keeper {} refused: {why:?}", k.0),
        Event::Payday(k, paid, owed) => println!("{time} payday of {}: {paid} paid, {owed} owed", k.0),
        Event::DoorBroken(t) => println!("{time} door broken at {},{}", t.x, t.y),
        Event::TrapSprung(_, trap, _) => println!("{time} trap {trap:?}"),
        Event::Alarm(k, _, news) => println!("{time} keeper {} hears {news:?}", k.0),
        Event::Whim { who, what, whom } if !matches!(what, Whim::Answer | Whim::Applaud) => {
            println!("{time} {} {} {what:?} {}", kind(who), who.0, whom.map_or("", kind));
        }
        Event::CoreLost(_) | Event::Over { .. } => println!("{time} {e:?}"),
        _ => {}
    }
}

fn minute(w: &World, rules: &Rules) {
    print!("{:3} min", w.tick / HZ / 60);
    for (nr, k) in w.keepers.iter().enumerate().filter(|(_, k)| k.plays) {
        let me = Keeper(nr as u8);
        let (mut workers, mut lazy, mut captives, mut downed, mut fights, mut mood, mut many) = (0, 0, 0, 0, 0, 0u32, 0u32);
        let mut plans: BTreeMap<String, u32> = BTreeMap::new();
        for (_, c) in w.creatures.iter() {
            captives += u32::from(c.captive.is_some_and(|j| j.of == me));
            if c.keeper != me || c.captive.is_some() {
                continue;
            }
            downed += u32::from(c.driver == Driver::Down);
            if rules.kind(c.kind).worker {
                workers += 1;
                lazy += u32::from(c.work.task.is_none());
                continue;
            }
            (mood, many) = (mood + u32::from(c.life.mood), many + 1);
            match c.driver {
                Driver::Life => *plans.entry(format!("{:?}", c.life.plan)).or_default() += 1,
                Driver::Fight => fights += 1,
                _ => {}
            }
        }
        let (mut drafts, mut doors, mut traps) = (0, 0, 0);
        for (_, t) in w.things.iter().filter(|(_, t)| t.owner == me) {
            drafts += u32::from(matches!(t.kind, ThingKind::Blueprint { .. }));
            doors += u32::from(matches!(t.kind, ThingKind::Door { .. }));
            traps += u32::from(matches!(t.kind, ThingKind::Trap { .. }));
        }
        let rooms = w.rooms.iter().filter(|(_, r)| r.owner == me).count();
        let core = k.core.and_then(|c| w.things.get(c)).map_or(0, |t| if let ThingKind::Core { health } = t.kind { health } else { 0 });
        print!(
            " | k{nr}: gold {}/{} tiles {} rooms {rooms} doors {doors} traps {traps} drafts {drafts} mana {} workers {workers} ({lazy} idle) others {many} mood {} plans {plans:?} fighting {fights} captives {captives} down {downed} meals {} beds free {} core {core}",
            k.stock.gold,
            k.stock.room_for_gold,
            k.stock.territory,
            k.magic.mana / 10,
            mood / many.max(1),
            k.stock.meals,
            k.stock.beds_free
        );
    }
    let heroes = w.creatures.iter().filter(|(_, c)| c.keeper == HEROES && c.about()).count();
    println!(
        " | heroes {heroes} wave {} known {} bounty {} escaped {} slain {}",
        w.town.wave, w.town.knowledge, w.town.bounty, w.town.escaped, w.town.slain
    );
}
