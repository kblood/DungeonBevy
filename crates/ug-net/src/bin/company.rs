//! Whole shared games in one program, without pictures and faster than the clock:
//! `company --land duel --seed 1 --games 1 --minutes 10 --people 2 [--computers n] [--delay ms] [--jitter ms] [--loss percent]
//! [--grade slow|fair|good] [--drop minute] [--late minute] [--spoil minute] [--pause minute] [--assets dir]`
//!
//! Every person is a table with a world and a scripted player of its own; the links have the weather that is asked for. The host draws
//! 60 frames a second, the others 30 and now and then stand still for a moment. `--drop` cuts a guest off and lets it come back, with
//! `--late` one leaves and another takes the seat, `--spoil` hurts a creature in one guest's world only, `--pause` stops time for a while.
//! Prints one JSON line a game and fails when the worlds differ, a rule of `ug_sim::check` was broken or the trial did not work out.
//!
//! Owner: lane `line`.

use std::{
    collections::{BTreeMap, VecDeque},
    hint::black_box,
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};
use ug_contract::*;
use ug_net::{Hub, Notice, Phase, Room, Table, Weather, Who, Wish};
use ug_sim::{
    check,
    player::{Grade, Player},
};

const PROGRAM: &str = "company";
const MINUTE: u32 = 60 * HZ;

struct Trial {
    land: String,
    minutes: u32,
    people: u32,
    computers: u32,
    weather: Weather,
    grade: Grade,
    drop: Option<u32>,
    late: Option<u32>,
    spoil: Option<u32>,
    pause: Option<u32>,
}

/// One machine with somebody before it.
struct Person {
    table: Table,
    world: World,
    player: Option<Player>,
    /// Time of its next frame.
    due: Duration,
    /// Its way through the hub; 0 for the host.
    way: u32,
    /// When it gave the orders that are still on their way.
    asked: VecDeque<Duration>,
    joined: Duration,
    /// Cut off or gone.
    off: bool,
}
impl Person {
    fn new(table: Table, way: u32, now: Duration) -> Person {
        Person { table, world: World::default(), player: None, due: now, way, asked: VecDeque::new(), joined: now, off: false }
    }
    /// A guest who knocks now.
    fn guest(hub: &Hub, weather: Weather, nr: u32, pass: u64, now: Duration) -> Person {
        let link = hub.join(weather);
        Person::new(Table::join(link, PROGRAM, &format!("p{nr}"), pass), hub.joined(), now)
    }
    fn playing(&self) -> bool {
        self.table.phase() == Phase::Playing
    }
}

/// What the watch of the host's world has found: how often, first when, and what.
#[derive(Default)]
struct Faults {
    watch: check::Watch,
    found: BTreeMap<String, (u32, u32, String)>,
}
impl Faults {
    fn see(&mut self, w: &World, rules: &Rules, news: Option<&[Event]>) {
        let Some(news) = news else { return self.watch.before(w) };
        self.watch.hear(w, rules, news);
        if w.tick.is_multiple_of(check::EVERY) {
            for fault in self.watch.look(w, rules) {
                let sort = fault.split(':').next().unwrap_or_default().to_owned();
                self.found.entry(sort).or_insert((0, w.tick, fault)).0 += 1;
            }
        }
    }
}

/// How the trials that were asked for have gone so far.
#[derive(Default)]
struct Course {
    /// When the link was cut, and whose dungeon was left.
    cut: Option<(Duration, Option<Keeper>)>,
    left: bool,
    back: bool,
    took_over: bool,
    spoiled: bool,
    paused: Option<Duration>,
    stopped_at: Option<u32>,
    stood: Option<bool>,
    resumed: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: u32| value(name).and_then(|v| v.parse().ok()).unwrap_or(otherwise);
    let minute = |name: &str| value(name).and_then(|v| v.parse().ok());
    let (rules, _) = ug_rules::load(Path::new(value("--assets").map_or("assets", String::as_str)));
    let millis = |name: &str| Duration::from_millis(number(name, 0).into());
    let trial = Trial {
        land: value("--land").cloned().unwrap_or_else(|| "duel".into()),
        minutes: number("--minutes", 10),
        people: number("--people", 2).max(1),
        computers: number("--computers", 0),
        weather: Weather { delay: millis("--delay"), jitter: millis("--jitter"), loss: number("--loss", 0) as f32 / 100.0 },
        grade: value("--grade").and_then(|name| Grade::named(name)).unwrap_or_default(),
        drop: minute("--drop"),
        late: minute("--late"),
        spoil: minute("--spoil"),
        pause: minute("--pause"),
    };
    let mut good = true;
    for seed in (u64::from(number("--seed", 1))..).take(number("--games", 1) as usize) {
        good &= game(&trial, seed, &rules);
    }
    if good { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn game(trial: &Trial, seed: u64, rules: &Rules) -> bool {
    let began = Instant::now();
    let (hub, link) = Hub::open(seed);
    let host = Table::host(link, PROGRAM, Room::new(&trial.land, seed, "p0"), None);
    let mut all = vec![Person::new(host, 0, Duration::ZERO)];
    for nr in 1..trial.people {
        all.push(Person::guest(&hub, trial.weather, nr, 1000 + u64::from(nr), Duration::ZERO));
    }
    let mut faults = Faults::default();
    let mut course = Course::default();
    let mut waits: Vec<u64> = Vec::new();
    let mut ending = None;
    let mut chance = seed;
    let limit = Duration::from_secs(u64::from(trial.minutes) * 180 + 180);
    let mut failed: Vec<String> = Vec::new();
    let now = loop {
        let i = (0..all.len()).min_by_key(|i| all[*i].due).unwrap_or(0);
        let now = all[i].due;
        if now > limit {
            failed.push("the game does not get to its end".into());
            break now;
        }
        if i == 0 {
            lobby(trial, &mut all[0].table);
            if ending.is_none() {
                events(trial, &hub, &mut all, &mut course, now);
            }
        }
        let person = &mut all[i];
        if person.table.phase() == Phase::Waiting
            && let (Some(room), Some(seat)) = (person.table.room(), person.table.seat())
            && matches!(room.seats.get(usize::from(seat)).map(|s| &s.who), Some(Who::Person { ready: false, .. }))
        {
            person.table.wish(Wish::Ready(true));
        }
        step(person, i == 0, now, rules, trial.grade, ending.is_some(), &mut faults, &mut waits);
        chance = chance.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let frame = match () {
            _ if i == 0 => 16,
            _ if (chance >> 40).is_multiple_of(150) => 400,
            _ => 33,
        };
        person.due = now + Duration::from_millis(frame);
        let host = &all[0];
        if ending.is_none() && host.table.room().is_some_and(|r| r.playing) {
            if host.world.tick >= trial.minutes * MINUTE || host.world.over.is_some() {
                ending = Some(now);
                all[0].table.wish(Wish::Pause(true));
            }
        } else if let Some(since) = ending
            && i == 0
        {
            // Everybody to the same tick.
            let there = |p: &Person| p.off || p.playing() && p.world.tick == host.world.tick;
            if now > since + Duration::from_secs(2) && all.iter().all(there) || now > since + Duration::from_secs(30) {
                break now;
            }
        }
    };

    let host = &all[0];
    let print = ug_sim::print_of(&host.world);
    let live: Vec<&Person> = all.iter().skip(1).filter(|p| !p.off).collect();
    let agree = live.iter().all(|p| p.playing() && p.world.tick == host.world.tick && ug_sim::print_of(&p.world) == print);
    let stats = host.table.stats();
    if trial.drop.is_some() && !(course.back && all.get(1).is_some_and(|p| p.playing())) {
        failed.push("the one who was cut off did not come back".into());
    }
    if trial.late.is_some() && !(course.back && all.get(1).is_some_and(|p| p.playing())) {
        failed.push("nobody came late into the empty seat".into());
    }
    if trial.spoil.is_some() && !(course.spoiled && stats.mended > 0) {
        failed.push("the spoiled world was not found".into());
    }
    if trial.pause.is_some() && course.stood != Some(true) {
        failed.push("time did not stand still".into());
    }
    for (count, tick, fault) in faults.found.values() {
        eprintln!("BROKEN seed {seed}, {count} times, first at tick {tick}: {fault}");
    }
    for what in &failed {
        eprintln!("BROKEN seed {seed}: {what}");
    }
    if !agree {
        for p in &live {
            let what = ug_net::first_difference(&host.world, &p.world).unwrap_or_default();
            eprintln!("BROKEN seed {seed}: differs, ticks {} and {}, {:?}: {what}", host.world.tick, p.world.tick, p.table.phase());
        }
    }
    waits.sort_unstable();
    let rates: Vec<(u64, u64)> = all
        .iter()
        .skip(1)
        .map(|p| {
            let (t, secs) = (p.table.traffic(), now.saturating_sub(p.joined).as_secs().max(1));
            (t.sent / secs, t.received / secs)
        })
        .collect();
    let stall = live.iter().map(|p| p.table.stats().stall.as_millis() as u64).max().unwrap_or(0);
    let save = ug_level::save(&host.world);
    let packed = miniz_oxide::deflate::compress_to_vec(&save, 6).len();
    let us = |times: u32, f: &dyn Fn()| {
        let began = Instant::now();
        (0..times).for_each(|_| f());
        (began.elapsed() / times).as_micros() as u64
    };
    let costs = [
        us(100, &|| {
            black_box(ug_net::brief(&host.world));
        }),
        us(10, &|| {
            black_box(ug_sim::print_of(&host.world));
        }),
        us(10, &|| {
            black_box(ug_level::save(&host.world));
        }),
    ];
    let good = agree && faults.found.is_empty() && failed.is_empty();
    println!(
        "{}",
        serde_json::json!({
            "seed": seed, "tick": host.world.tick, "over": host.world.over.map(|k| k.0), "print": format!("{print:016x}"), "agree": agree,
            "worlds_sent": stats.worlds, "mended": stats.mended, "bytes_up_down": rates,
            "order_ms_median_most": [waits.get(waits.len() / 2), waits.last()], "orders": waits.len(), "stall_ms": stall,
            "save_packed": [save.len(), packed], "us_brief_print_save": costs, "took_over": course.took_over,
            "broken": faults.found.len(), "failed": failed.len(), "s": began.elapsed().as_secs(),
        })
    );
    good
}

/// The host fills the chairs for the computer and begins when everybody is ready.
fn lobby(trial: &Trial, table: &mut Table) {
    let Some(room) = table.room().filter(|r| !r.playing) else { return };
    let seated = room.seats.iter().filter(|s| matches!(s.who, Who::Person { ready: true, here: true, .. })).count();
    if seated < trial.people as usize {
        return;
    }
    let free = room.seats.iter().enumerate().filter(|s| s.1.who == Who::Open);
    let chairs: Vec<u8> = free.take(trial.computers as usize).map(|s| s.0 as u8).collect();
    for seat in chairs {
        table.wish(Wish::Chair { seat, who: Who::Computer(300), side: seat });
    }
    table.wish(Wish::Begin);
}

/// What was asked for happens when the host's game has come so far.
fn events(trial: &Trial, hub: &Hub, all: &mut [Person], course: &mut Course, now: Duration) {
    if all.len() < 2 || !all[0].table.room().is_some_and(|r| r.playing) {
        return;
    }
    let tick = all[0].world.tick;
    let reached = |minute: Option<u32>, share: u32| minute.is_some_and(|m| tick >= m * MINUTE / share);
    if reached(trial.drop, 1) && course.cut.is_none() {
        course.cut = Some((now, all[1].table.me()));
        hub.cut(all[1].way);
        all[1].off = true;
    }
    if let Some((at, keeper)) = course.cut {
        let machine = keeper.and_then(|k| all[0].world.keepers.get(usize::from(k.0))).is_some_and(|k| k.computer.is_some());
        course.took_over |= all[1].off && machine;
        if !course.back && now >= at + Duration::from_secs(40) {
            course.back = true;
            comes(hub, trial, &mut all[1], 1001, now);
        }
    }
    if reached(trial.late, 2) && !course.left {
        course.left = true;
        all[1].table.leave();
        all[1].off = true;
    }
    if reached(trial.late, 1) && course.left && !course.back {
        course.back = true;
        comes(hub, trial, &mut all[1], 2001, now);
    }
    if reached(trial.spoil, 1) && !course.spoiled && all[1].playing() {
        let w = &mut all[1].world;
        let healthiest = w.creatures.iter().max_by_key(|(id, c)| (c.body.health, *id)).map(|c| c.0);
        if let Some(c) = healthiest.and_then(|id| w.creatures.get_mut(id)) {
            c.body.health = (c.body.health / 2).max(1);
            course.spoiled = true;
        }
    }
    if reached(trial.pause, 1) && course.paused.is_none() && all[1].playing() {
        course.paused = Some(now);
        all[1].table.wish(Wish::Pause(true));
    }
    if let Some(at) = course.paused {
        let since = now.saturating_sub(at).as_secs();
        if since >= 2 && course.stopped_at.is_none() {
            course.stopped_at = Some(tick);
        }
        if since >= 19 && course.stood.is_none() {
            course.stood = Some(course.stopped_at == Some(tick));
        }
        if since >= 20 && !course.resumed {
            course.resumed = true;
            all[0].table.wish(Wish::Pause(false));
        }
    }
}

/// The second person, anew: the same name, with its old world still in memory.
fn comes(hub: &Hub, trial: &Trial, person: &mut Person, pass: u64, now: Duration) {
    let world = std::mem::take(&mut person.world);
    *person = Person::guest(hub, trial.weather, 1, pass, now);
    person.world = world;
}

fn step(p: &mut Person, hosts: bool, now: Duration, rules: &Rules, grade: Grade, ending: bool, faults: &mut Faults, waits: &mut Vec<u64>) {
    let before = p.table.under_way().len();
    let frame = if hosts {
        p.table.frame_with(now, &mut p.world, rules, &mut |w, news| faults.see(w, rules, news))
    } else {
        p.table.frame(now, &mut p.world, rules)
    };
    for _ in p.table.under_way().len()..before {
        if let Some(at) = p.asked.pop_front() {
            waits.push(now.saturating_sub(at).as_millis() as u64);
        }
    }
    let paused = p.table.room().is_some_and(|r| r.paused.is_some());
    if paused || frame.fresh {
        p.asked.clear();
    }
    if frame.fresh {
        p.player = None;
    }
    for notice in &frame.notices {
        if let Notice::Mended(what) = notice {
            eprintln!("mended at tick {}: {what}", p.world.tick);
        }
    }
    let Some(me) = p.table.me() else { return };
    if ending || p.off || !p.playing() || p.world.over.is_some() {
        return;
    }
    let player = p.player.get_or_insert_with(|| Player::of(me, grade));
    for order in player.think(&p.world, rules) {
        let had = p.table.under_way().len();
        p.table.order(order);
        if !paused && p.table.under_way().len() > had {
            p.asked.push_back(now);
        }
    }
}
