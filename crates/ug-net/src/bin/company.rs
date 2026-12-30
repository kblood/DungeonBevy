//! Whole shared games in one program, without pictures and faster than the clock:
//! `company --land duel --seed 1 --games 1 --minutes 10 --people 2 [--computers n] [--delay ms] [--jitter ms] [--loss percent]
//! [--grade slow|fair|good] [--drop minute] [--late minute] [--spoil minute] [--pause minute] [--assets dir]
//! [--sides 0,0,1,1] [--goal waves] [--helpers n]`
//!
//! `--helpers n`: the last n of the people sit as helpers, one beside each of the first n chairs, once the chair has a person. A
//! helper's `--drop` cuts the first helper off, and the dungeon stays with its person.
//!
//! Every person is a table with a world and a scripted player of its own; the links have the weather that is asked for. The host draws
//! 60 frames a second, the others 30 and now and then stand still for a moment. `--drop` cuts a guest off and lets it come back, with
//! `--late` one leaves and another takes the seat, `--spoil` hurts a creature in one guest's world only, `--pause` stops time for a while.
//! Prints one JSON line a game and fails when the worlds differ, a rule of `ug_sim::check` was broken or the trial did not work out.
//!
//! `--wire` plays the same over real UDP on loopback, in real time; with weather the packets go through a relay that loses and delays
//! them. `--port` is the host's port there. `--drop` and `--late` need the hub.
//! `--host <port> --people <n>` opens a game in this program and plays one person in it; `--join <address>` goes to one. Each program
//! prints `print <tick> <hex>` for every 400 ticks at the end and fails when it was mended. `--fast <n>` runs the clock n times faster.
//!
//! Owner: lane `proof`.

use std::{
    collections::{BTreeMap, VecDeque},
    hint::black_box,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    path::Path,
    process::ExitCode,
    sync::Arc,
    time::{Duration, Instant},
};
use ug_contract::*;
use ug_net::{Hub, Notice, Phase, Room, Table, Weather, Who, Wish, udp};
use ug_sim::{
    check,
    player::{Grade, Player},
};

const PROGRAM: &str = "company";
const MINUTE: u32 = 60 * HZ;
/// The tick every print of a game is taken at, from the host and the guests alike.
const PRINTS: u32 = 400;

/// How the people of a trial reach each other.
#[derive(Clone, Debug, PartialEq)]
enum Net {
    /// Inside the program, with the hub's weather.
    Hub,
    /// Real UDP on loopback, all people in this program.
    Wire,
    /// This program opens a game on the port and plays its host.
    Host(u16),
    /// This program goes to a game at the address and plays one guest.
    Join(String),
}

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
    net: Net,
    port: u16,
    name: String,
    /// The clock of the tables against the real one.
    fast: f64,
    /// The side of each seat; seats without one are sides of their own.
    sides: Option<Vec<u8>>,
    /// Beaten waves for a side that has all the chairs.
    goal: Option<u16>,
    /// How many of the people sit as helpers, beside the first chairs.
    helpers: u32,
}
impl Trial {
    /// The seat that `--drop` cuts off: the first helper's when there are helpers, else the second person's.
    fn cut_target(&self) -> usize {
        if self.helpers > 0 { (self.people - self.helpers) as usize } else { 1 }
    }
    /// The table as the host opens it: the land, the seed, and the sides and goal that were asked for.
    fn room(&self, seed: u64) -> Room {
        let mut room = Room::new(&self.land, seed, &self.name);
        if let Some(goal) = self.goal {
            room.goal = goal;
        }
        for (seat, side) in room.seats.iter_mut().zip(self.sides.iter().flatten()) {
            seat.side = *side;
        }
        room
    }
    /// The side a computer gets on a seat: the one asked for, else the seat's own.
    fn side_of(&self, seat: u8) -> u8 {
        self.sides.as_ref().and_then(|sides| sides.get(usize::from(seat))).copied().unwrap_or(seat)
    }
}

/// The way the people of a trial are joined; the host is the first person of it, the guests come after.
enum Ways {
    Hub(Hub),
    /// Guests knock at `knock`: the host, or the relay in front of it.
    Wire { knock: SocketAddr },
    /// Only this program's person; nobody else is made here.
    Alone,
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
    /// Print of the world at every [`PRINTS`] tick.
    prints: BTreeMap<u32, u64>,
    /// Orders a helper has given.
    helped: u32,
    /// Refusals of a helper's orders, as the host's world said them (kept by the host only).
    refused: u32,
}
impl Person {
    fn new(table: Table, way: u32, now: Duration) -> Person {
        Person {
            table,
            world: World::default(),
            player: None,
            due: now,
            way,
            asked: VecDeque::new(),
            joined: now,
            off: false,
            prints: BTreeMap::new(),
            helped: 0,
            refused: 0,
        }
    }
    fn playing(&self) -> bool {
        self.table.phase() == Phase::Playing
    }
}

impl Ways {
    /// The first person of the trial: the host, or this program's own guest.
    fn open(trial: &Trial, seed: u64) -> Option<(Ways, Person)> {
        let room = || trial.room(seed);
        match &trial.net {
            Net::Hub => {
                let (hub, link) = Hub::open(seed);
                let host = Table::host(link, PROGRAM, room(), None);
                Some((Ways::Hub(hub), Person::new(host, 0, Duration::ZERO)))
            }
            Net::Wire => {
                let link = udp::open(trial.port).map_err(|why| eprintln!("BROKEN: port {} is not free: {why:?}", trial.port)).ok()?;
                let host = SocketAddr::from((Ipv4Addr::LOCALHOST, trial.port));
                let knock = if trial.weather == Weather::default() { host } else { relay(host, trial.weather, seed).ok()? };
                let table = Table::host(link, PROGRAM, room(), None);
                Some((Ways::Wire { knock }, Person::new(table, 0, Duration::ZERO)))
            }
            Net::Host(port) => {
                let link = udp::open(*port).map_err(|why| eprintln!("BROKEN: port {port} is not free: {why:?}")).ok()?;
                Some((Ways::Alone, Person::new(Table::host(link, PROGRAM, room(), None), 0, Duration::ZERO)))
            }
            Net::Join(address) => {
                let link = udp::join(address).map_err(|why| eprintln!("BROKEN: {address} is no address: {why:?}")).ok()?;
                let table = Table::join(link, PROGRAM, &trial.name, u64::from(std::process::id()));
                Some((Ways::Alone, Person::new(table, 0, Duration::ZERO)))
            }
        }
    }
    /// A guest who knocks now.
    fn knock(&self, weather: Weather, nr: u32, now: Duration) -> Option<Person> {
        let (link, way) = match self {
            Ways::Hub(hub) => (hub.join(weather), hub.joined()),
            Ways::Wire { knock } => (udp::join(&knock.to_string()).ok()?, 0),
            Ways::Alone => return None,
        };
        Some(Person::new(Table::join(link, PROGRAM, &format!("p{nr}"), 1000 + u64::from(nr)), way, now))
    }
}

/// The time of the tables: the real one, as fast as asked.
struct Clock {
    began: Instant,
    fast: f64,
}
impl Clock {
    fn now(&self) -> Duration {
        self.began.elapsed().mul_f64(self.fast)
    }
    /// Sleeps until `due` and gives the time then; never less than `due`.
    fn until(&self, due: Duration) -> Duration {
        let now = self.now();
        if due > now {
            std::thread::sleep((due - now).div_f64(self.fast));
        }
        self.now().max(due)
    }
}

/// Chance for one way through the relay: what is lost and how late the rest comes.
struct Lane {
    weather: Weather,
    chance: u64,
}
impl Lane {
    /// None when the packet is lost; else how late it comes.
    fn pass(&mut self) -> Option<Duration> {
        self.chance = self.chance.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let roll = ((self.chance >> 11) % 1_000_000) as f32 / 1_000_000.0;
        if roll < self.weather.loss {
            return None;
        }
        let spread = self.weather.jitter.as_micros() as u64 + 1;
        Some(self.weather.delay + Duration::from_micros((self.chance >> 20) % spread))
    }
}

/// Guests talk to the host through here, and the host to them: packets may be lost or come late as the weather says. Returns where
/// the guests knock.
fn relay(host: SocketAddr, weather: Weather, seed: u64) -> std::io::Result<SocketAddr> {
    let front = Arc::new(UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?);
    let knock = front.local_addr()?;
    std::thread::spawn(move || {
        let mut ways: BTreeMap<SocketAddr, Arc<UdpSocket>> = BTreeMap::new();
        let mut out = Lane { weather, chance: seed };
        let mut buf = vec![0u8; 65_536];
        loop {
            let Ok((n, from)) = front.recv_from(&mut buf) else { continue };
            let up = match ways.get(&from).cloned() {
                Some(up) => up,
                None => {
                    let Some(up) = dial(host) else { continue };
                    ways.insert(from, up.clone());
                    let back = Lane { weather, chance: seed ^ u64::from(from.port()) };
                    let (front, up_back) = (front.clone(), up.clone());
                    std::thread::spawn(move || carry_back(front, up_back, from, back));
                    up
                }
            };
            if let Some(late) = out.pass() {
                let data = buf[..n].to_vec();
                std::thread::spawn(move || {
                    std::thread::sleep(late);
                    let _ = up.send(&data);
                });
            }
        }
    });
    Ok(knock)
}

/// A socket of the relay that talks to the host alone.
fn dial(host: SocketAddr) -> Option<Arc<UdpSocket>> {
    let up = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    up.connect(host).ok()?;
    Some(Arc::new(up))
}

/// The packets of the host for one guest, on their way back through the relay.
fn carry_back(front: Arc<UdpSocket>, up: Arc<UdpSocket>, to: SocketAddr, mut lane: Lane) {
    let mut buf = vec![0u8; 65_536];
    loop {
        let Ok(n) = up.recv(&mut buf) else { continue };
        if let Some(late) = lane.pass() {
            let data = buf[..n].to_vec();
            let front = front.clone();
            std::thread::spawn(move || {
                std::thread::sleep(late);
                let _ = front.send_to(&data, to);
            });
        }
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
    let net = if args.iter().any(|a| a == "--wire") {
        Net::Wire
    } else if let Some(address) = value("--join") {
        Net::Join(address.clone())
    } else if args.iter().any(|a| a == "--host") {
        Net::Host(value("--host").and_then(|v| v.parse().ok()).unwrap_or(ug_net::PORT))
    } else {
        Net::Hub
    };
    let joining = matches!(net, Net::Join(_));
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
        net,
        port: value("--port").and_then(|v| v.parse().ok()).unwrap_or(ug_net::PORT),
        name: value("--name").cloned().unwrap_or_else(|| if joining { "p1".into() } else { "p0".into() }),
        fast: value("--fast").and_then(|v| v.parse::<f64>().ok()).filter(|f| f.is_finite() && *f > 0.0 && *f <= 1000.0).unwrap_or(1.0),
        sides: value("--sides").map(|v| v.split(',').filter_map(|side| side.trim().parse().ok()).collect()),
        goal: value("--goal").and_then(|v| v.parse().ok()),
        helpers: number("--helpers", 0),
    };
    let mut good = true;
    for seed in (u64::from(number("--seed", 1))..).take(number("--games", 1) as usize) {
        good &= game(&trial, seed, &rules);
    }
    if good { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn game(trial: &Trial, seed: u64, rules: &Rules) -> bool {
    let clock = Clock { began: Instant::now(), fast: trial.fast };
    let real = trial.net != Net::Hub;
    let alone = matches!(trial.net, Net::Host(_) | Net::Join(_));
    if real && (trial.drop.is_some() || trial.late.is_some()) {
        eprintln!("BROKEN: --drop and --late need the hub, not the wire or two programs");
        return false;
    }
    if trial.helpers >= trial.people || (alone && trial.helpers > 0) {
        eprintln!("BROKEN: --helpers needs fewer helpers than people, and a game of several machines");
        return false;
    }
    let Some((ways, first)) = Ways::open(trial, seed) else { return false };
    let mut all = vec![first];
    if !alone {
        // The chairs first: the helpers knock later, when their seat stands open.
        for nr in 1..trial.people - trial.helpers {
            let Some(guest) = ways.knock(trial.weather, nr, Duration::ZERO) else { return false };
            all.push(guest);
        }
    }
    let mut opened = vec![false; trial.helpers as usize];
    let mut knocked = 0u32;
    let mut faults = Faults::default();
    let mut course = Course::default();
    let mut waits: Vec<u64> = Vec::new();
    let mut ending = None;
    let mut chance = seed;
    let limit = Duration::from_secs(u64::from(trial.minutes) * 180 + 180);
    let mut failed: Vec<String> = Vec::new();
    let mut begun: u32 = 0;
    let now = loop {
        let i = (0..all.len()).min_by_key(|i| all[*i].due).unwrap_or(0);
        let now = if real { clock.until(all[i].due) } else { all[i].due };
        if now > limit {
            failed.push("the game does not get to its end".into());
            break now;
        }
        let hosts = all[i].table.hosts();
        if i == 0 && hosts {
            begun += u32::from(lobby(trial, &mut all[0].table));
            seat_helpers(&mut all[0].table, &mut opened);
            if knock_helpers(trial, &ways, &mut all, &mut knocked, now).is_none() {
                failed.push("a helper could not knock".into());
            }
            if ending.is_none() {
                events(trial, &ways, &mut all, &mut course, now);
            }
        }
        let person = &mut all[i];
        if person.table.phase() == Phase::Waiting
            && let (Some(room), Some(seat)) = (person.table.room(), person.table.seat())
            && matches!(room.seats.get(usize::from(seat)).map(|s| &s.who), Some(Who::Person { ready: false, .. }))
        {
            person.table.wish(Wish::Ready(true));
        }
        step(person, now, rules, trial.grade, ending.is_some(), &mut faults, &mut waits);
        chance = chance.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let frame = match () {
            _ if hosts => 16,
            _ if (chance >> 40).is_multiple_of(150) => 400,
            _ => 33,
        };
        person.due = now + Duration::from_millis(frame);
        if i == 0 && hosts {
            if ending.is_none() && all[0].table.room().is_some_and(|r| r.playing) {
                if all[0].world.tick >= trial.minutes * MINUTE || all[0].world.over.is_some() {
                    ending = Some(now);
                    all[0].table.wish(Wish::Pause(true));
                }
            } else if let Some(since) = ending {
                // Everybody to the same tick.
                let tick = all[0].world.tick;
                let there = |p: &Person| p.off || p.playing() && p.world.tick == tick;
                if now > since + Duration::from_secs(2) && all.iter().all(there) || now > since + Duration::from_secs(30) {
                    break now;
                }
            }
        } else if i == 0 {
            // A guest of this program alone: it is done when its game is over or its own tick has come far enough.
            let done = matches!(all[0].table.phase(), Phase::Ended(_)) || all[0].world.tick >= trial.minutes * MINUTE;
            match ending {
                None if done => {
                    ending = Some(now);
                    all[0].table.leave();
                }
                Some(since) if now > since + Duration::from_secs(1) => break now,
                _ => {}
            }
        }
    };

    let host = &all[0];
    let print = ug_sim::print_of(&host.world);
    let live: Vec<&Person> = all.iter().skip(1).filter(|p| !p.off).collect();
    // Alone there is nobody here to compare with: the consumer compares the prints, so the answer is unknown (null).
    let agree = (!alone).then(|| {
        live.iter().all(|p| p.playing() && p.world.tick == host.world.tick && ug_sim::print_of(&p.world) == print)
    });
    let stats = host.table.stats();
    if host.world.tick == 0 {
        failed.push(format!("the game never began after {begun} lobby begins: {:?}, room {:?}", host.table.phase(), host.table.room()));
    }
    let goal = trial.minutes * MINUTE;
    if alone && host.world.tick < goal && host.world.over.is_none() {
        failed.push(format!("the game ended at tick {} before its goal {goal}: {:?}", host.world.tick, host.table.phase()));
    }
    if knocked < trial.helpers {
        failed.push(format!("only {knocked} of {} helpers came in", trial.helpers));
    }
    // A helper that does nothing would still agree with the host: so some of its orders must have been taken.
    let helped: u32 = all.iter().map(|p| p.helped).sum();
    let refused = all[0].refused;
    if trial.helpers > 0 && (helped == 0 || helped <= refused) {
        failed.push(format!("the helpers did nothing that the world took: {helped} orders, {refused} refused"));
    }
    if trial.helpers > 0 && course.took_over {
        let computers: Vec<bool> = all[0].world.keepers.iter().map(|k| k.computer.is_some()).collect();
        let seats = all[0].table.room().map(|r| format!("{:?}", r.seats)).unwrap_or_default();
        failed.push(format!("a dungeon went to the computer while its host was there: cut {:?}, computers {computers:?}, seats {seats}", course.cut.map(|c| c.1)));
    }
    if trial.drop.is_some() && !(course.back && all.get(trial.cut_target()).is_some_and(|p| p.playing())) {
        failed.push("the one who was cut off did not come back".into());
    }
    if trial.late.is_some() && !(course.back && all.get(1).is_some_and(|p| p.playing())) {
        failed.push("nobody came late into the empty seat".into());
    }
    if trial.spoil.is_some() && !(course.spoiled && stats.mended > 0) {
        failed.push("the spoiled world was not found".into());
    }
    if trial.spoil.is_none() && stats.mended > 0 {
        failed.push(format!("{} worlds were mended, two machines did not agree", stats.mended));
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
    if agree == Some(false) {
        for p in &live {
            let what = ug_net::first_difference(&host.world, &p.world).unwrap_or_default();
            eprintln!("BROKEN seed {seed}: differs, ticks {} and {}, {:?}: {what}", host.world.tick, p.world.tick, p.table.phase());
        }
    }
    if alone {
        for (tick, print) in &host.prints {
            println!("print {tick} {print:016x}");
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
    let good = agree != Some(false) && faults.found.is_empty() && failed.is_empty();
    let mut line = serde_json::json!({
            "seed": seed, "tick": host.world.tick, "over": host.world.over.map(|k| k.0), "print": format!("{print:016x}"), "agree": agree,
            "worlds_sent": stats.worlds, "mended": stats.mended, "bytes_up_down": rates,
            "order_ms_median_most": [waits.get(waits.len() / 2), waits.last()], "orders": waits.len(), "stall_ms": stall,
            "helped": helped, "refused": refused,
            "save_packed": [save.len(), packed], "us_brief_print_save": costs, "took_over": course.took_over,
            "broken": faults.found.len(), "failed": failed.len(), "s": clock.began.elapsed().as_secs(),
        });
    if trial.land != "duel" || trial.sides.is_some() || trial.goal.is_some() {
        // Who won, how many waves came and were beaten, and when each dungeon fell (null: it stood).
        let world = &host.world;
        let winners: Vec<u8> = (0..OWNERS as u8).filter(|k| world.won(Keeper(*k))).collect();
        let seats = host.table.room().map_or(0, |r| r.seats.len());
        let fell: Vec<Option<u32>> = (0..seats as u8).map(|k| world.company.out.iter().find(|o| o.0 == Keeper(k)).map(|o| o.1)).collect();
        let beaten = world.story.waves.iter().filter(|n| n.beaten).count();
        line["winners"] = serde_json::json!(winners);
        line["waves"] = serde_json::json!([world.story.waves.len(), beaten]);
        line["fell"] = serde_json::json!(fell);
    }
    println!("{line}");
    good
}

/// The host fills the chairs for the computer and begins when everybody is ready.
fn lobby(trial: &Trial, table: &mut Table) -> bool {
    let Some(room) = table.room().filter(|r| !r.playing) else { return false };
    let seated = room.seats.iter().filter(|s| matches!(s.who, Who::Person { ready: true, here: true, .. })).count();
    if seated < trial.people as usize {
        return false;
    }
    let free = room.seats.iter().enumerate().filter(|s| s.1.who == Who::Open && s.1.person == 0);
    let chairs: Vec<u8> = free.take(trial.computers as usize).map(|s| s.0 as u8).collect();
    for seat in chairs {
        table.wish(Wish::Chair { seat, who: Who::Computer(300), side: trial.side_of(seat) });
    }
    table.wish(Wish::Begin);
    true
}

/// The host opens a seat for a helper beside each chair that has a person in it, once.
fn seat_helpers(table: &mut Table, opened: &mut [bool]) {
    let Some(room) = table.room().filter(|r| !r.playing) else { return };
    let ready: Vec<usize> = (0..opened.len()).filter(|h| !opened[*h] && room.takes_second(Keeper(*h as u8))).collect();
    for h in ready {
        opened[h] = true;
        table.wish(Wish::Second { keeper: Keeper(h as u8), on: true });
    }
}

/// A helper knocks once its seat stands open, so that nobody takes a chair that is still for a person.
fn knock_helpers(trial: &Trial, ways: &Ways, all: &mut Vec<Person>, knocked: &mut u32, now: Duration) -> Option<()> {
    while *knocked < trial.helpers {
        let keeper = Keeper(*knocked as u8);
        // Every chair must have its person first, else a helper could take an open chair.
        let open = all[0].table.room().is_some_and(|r| {
            r.chairs().iter().all(|s| s.who != Who::Open) && r.seats.iter().any(|s| s.keeper == keeper && s.person > 0 && s.who == Who::Open)
        });
        if !open {
            break;
        }
        all.push(ways.knock(trial.weather, trial.people - trial.helpers + *knocked, now)?);
        *knocked += 1;
    }
    Some(())
}

/// What was asked for happens when the host's game has come so far.
fn events(trial: &Trial, ways: &Ways, all: &mut [Person], course: &mut Course, now: Duration) {
    let target = trial.cut_target();
    if all.len() <= target.max(1) || !all[0].table.room().is_some_and(|r| r.playing) {
        return;
    }
    let tick = all[0].world.tick;
    let reached = |minute: Option<u32>, share: u32| minute.is_some_and(|m| tick >= m * MINUTE / share);
    if reached(trial.drop, 1) && course.cut.is_none() {
        course.cut = Some((now, all[target].table.me()));
        if let Ways::Hub(hub) = ways {
            hub.cut(all[target].way);
        }
        all[target].off = true;
    }
    if let Some((at, keeper)) = course.cut {
        let machine = keeper.and_then(|k| all[0].world.keepers.get(usize::from(k.0))).is_some_and(|k| k.computer.is_some());
        course.took_over |= all[target].off && machine;
        if !course.back && now >= at + Duration::from_secs(40) {
            course.back = true;
            comes(ways, trial, &mut all[target], 1000 + target as u64, now);
        }
    }
    if reached(trial.late, 2) && !course.left {
        course.left = true;
        all[1].table.leave();
        all[1].off = true;
    }
    if reached(trial.late, 1) && course.left && !course.back {
        course.back = true;
        comes(ways, trial, &mut all[1], 2001, now);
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

/// The second person, anew: the same name, with its old world still in memory. Only the hub can cut a way and let it come back.
fn comes(ways: &Ways, trial: &Trial, person: &mut Person, pass: u64, now: Duration) {
    let Ways::Hub(hub) = ways else { return };
    let (world, prints) = (std::mem::take(&mut person.world), std::mem::take(&mut person.prints));
    let (helped, refused) = (person.helped, person.refused);
    let link = hub.join(trial.weather);
    *person = Person::new(Table::join(link, PROGRAM, "p1", pass), hub.joined(), now);
    (person.world, person.prints, person.helped, person.refused) = (world, prints, helped, refused);
}

fn step(p: &mut Person, now: Duration, rules: &Rules, grade: Grade, ending: bool, faults: &mut Faults, waits: &mut Vec<u64>) {
    let before = p.table.under_way().len();
    let hosts = p.table.hosts();
    let prints = &mut p.prints;
    let refused = &mut p.refused;
    let frame = p.table.frame_with(now, &mut p.world, rules, &mut |w, news| {
        if news.is_some() && w.tick.is_multiple_of(PRINTS) {
            prints.insert(w.tick, ug_sim::print_of(w));
        }
        if hosts {
            faults.see(w, rules, news);
            // Orders of helpers that the world refused: the host's world says so to the whole dungeon.
            if let Some(news) = news {
                *refused += news.iter().filter(|e| matches!(e, Event::Refused(_, 1, _))).count() as u32;
            }
        }
    });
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
    // Whose dungeon is out does nothing more: its orders would do nothing.
    if ending || p.off || !p.playing() || p.world.over.is_some() || !p.world.keepers.get(usize::from(me.0)).is_some_and(|k| k.plays) {
        return;
    }
    // The seat decides the role, also after a helper has moved into a chair: such a seat gets the other kind of player.
    let helper = p.table.person() == Some(1);
    if p.player.as_ref().is_some_and(|player| player.helps() != helper) {
        p.player = None;
    }
    let player = p.player.get_or_insert_with(|| if helper { Player::helper(me) } else { Player::of(me, grade) });
    for order in player.think(&p.world, rules) {
        p.helped += u32::from(helper);
        let had = p.table.under_way().len();
        p.table.order(order);
        if !paused && p.table.under_way().len() > had {
            p.asked.push_back(now);
        }
    }
}
