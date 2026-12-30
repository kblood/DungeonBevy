//! Shared games in one process: short ones, with links that lose and delay what they are told to.

use std::time::Duration;
use ug_contract::*;
use ug_net::{How, Hub, LOOSE, Notice, Peer, Phase, Room, Seat, Table, Weather, Who, Why, Wish, first_difference, of_rules, words::Word};
use ug_sim::{player::Player, print_of};

const PROGRAM: &str = "test";
const FRAME: u64 = 33;

struct Machine {
    table: Table,
    world: World,
    player: Option<Player>,
    notices: Vec<Notice>,
    /// Who was handed to the computer or got back from it, as the orders went into this world.
    handed: Vec<(Keeper, bool)>,
}
impl Machine {
    fn new(table: Table) -> Machine {
        Machine { table, world: World::default(), player: None, notices: Vec::new(), handed: Vec::new() }
    }
    fn frame(&mut self, now: Duration, rules: &Rules) {
        let handed = &mut self.handed;
        let frame = self.table.frame_with(now, &mut self.world, rules, &mut |w, news| {
            for c in w.queue.iter().filter(|c| news.is_none() && c.tick == w.tick + 1) {
                if let Order::Computer { on } = c.order {
                    handed.push((c.by, on));
                }
            }
        });
        assert!((0.0..=1.0).contains(&frame.part));
        if frame.fresh {
            self.player = None;
        }
        self.notices.extend(frame.notices);
        if self.table.phase() == Phase::Playing
            && let Some(me) = self.table.me()
        {
            let helper = self.table.person() == Some(1);
            if self.player.as_ref().is_some_and(|player| player.helps() != helper) {
                self.player = None;
            }
            let player = self.player.get_or_insert_with(|| if helper { Player::helper(me) } else { Player::new(me) });
            for order in player.think(&self.world, rules) {
                self.table.order(order);
            }
        }
    }
}
struct Company {
    hub: Hub,
    rules: Rules,
    host: Machine,
    guests: Vec<Machine>,
    weather: Weather,
    now: Duration,
}
fn weather(delay: u64, jitter: u64, loss: f32) -> Weather {
    Weather { delay: Duration::from_millis(delay), jitter: Duration::from_millis(jitter), loss }
}
impl Company {
    fn open(weather: Weather) -> Company {
        Company::seeded(7, weather)
    }
    fn seeded(seed: u64, weather: Weather) -> Company {
        let (hub, link) = Hub::open(seed);
        let host = Machine::new(Table::host(link, PROGRAM, Room::new("duel", 5, "host"), None));
        Company { hub, rules: ug_rules::rules(), host, guests: Vec::new(), weather, now: Duration::ZERO }
    }
    fn guest(&self, name: &str, pass: u64) -> Machine {
        Machine::new(Table::join(self.hub.join(self.weather), PROGRAM, name, pass))
    }
    fn run(&mut self, millis: u64) {
        for _ in 0..millis.div_ceil(FRAME) {
            self.now += Duration::from_millis(FRAME);
            self.host.frame(self.now, &self.rules);
            for g in &mut self.guests {
                g.frame(self.now, &self.rules);
            }
        }
    }
    fn until(&mut self, what: &str, done: impl Fn(&Company) -> bool) {
        for _ in 0..200 {
            if done(self) {
                return;
            }
            self.run(100);
        }
        panic!("never came: {what}");
    }
    /// The same, looking after every frame.
    fn at_once(&mut self, what: &str, done: impl Fn(&Company) -> bool) {
        for _ in 0..600 {
            if done(self) {
                return;
            }
            self.run(FRAME);
        }
        panic!("never came: {what}");
    }
    /// One guest, ready, and the game under way.
    fn begun(weather: Weather) -> Company {
        Company::open(weather).with_guest()
    }
    fn with_guest(self) -> Company {
        self.with_guest_in(1)
    }
    fn with_guest_in(self, seat: usize) -> Company {
        let mut c = self;
        let guest = c.guest("guest", 1);
        c.guests.push(guest);
        c.until("a seat", |c| c.guests[0].table.seat().is_some());
        c.guests[0].table.wish(Wish::Ready(true));
        c.until("ready", |c| matches!(c.host.table.room().unwrap().seats[seat].who, Who::Person { ready: true, .. }));
        c.host.table.wish(Wish::Begin);
        c.until("the game", |c| c.guests[0].table.phase() == Phase::Playing);
        c
    }
    /// Stops time, waits for everybody, compares, and lets it go on.
    fn agree(&mut self) {
        self.host.table.wish(Wish::Pause(true));
        self.run(1000);
        self.until("the same tick", |c| c.guests.iter().all(|g| g.world.tick == c.host.world.tick && g.table.phase() == Phase::Playing));
        for g in &self.guests {
            assert_eq!(first_difference(&self.host.world, &g.world), None);
            assert_eq!(print_of(&self.host.world), print_of(&g.world));
        }
        self.host.table.wish(Wish::Pause(false));
    }
    fn here(&self, seat: usize) -> bool {
        matches!(self.host.table.room().unwrap().seats[seat].who, Who::Person { here: true, .. })
    }
}

#[test]
fn bad_weather_and_everybody_has_the_same_game() {
    let mut c = Company::begun(weather(150, 80, 0.1));
    c.host.table.wish(Wish::Speed(200));
    c.run(45_000);
    c.agree();
    assert!(c.host.world.tick > 1500, "{}", c.host.world.tick);
    assert_eq!((c.host.table.stats().worlds, c.host.table.stats().mended), (1, 0));
    assert!(c.hub.largest_loose() <= LOOSE);
}

#[test]
fn somebody_is_cut_off_and_comes_back() {
    let mut c = Company::begun(weather(20, 5, 0.0));
    c.run(3000);
    c.hub.cut(1);
    c.run(8000);
    assert!(!c.here(1));
    c.run(25_000);
    assert_eq!(c.guests[0].table.phase(), Phase::Ended(Why::Silent));
    assert!(c.host.notices.iter().any(|n| matches!(n, Notice::Left(_))));
    assert_eq!(c.host.handed, [(Keeper(1), true)]);
    c.guests[0] = c.guest("guest", 1);
    c.until("the game again", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(3000);
    assert!(c.here(1));
    assert!(c.host.notices.iter().any(|n| matches!(n, Notice::Back(_))));
    assert_eq!(c.host.handed, [(Keeper(1), true), (Keeper(1), false)]);
    c.agree();
}

#[test]
fn whoever_falls_behind_is_waited_for_and_not_for_ever() {
    let mut c = Company::begun(weather(20, 0, 0.0));
    c.run(2000);
    // A machine that talks and runs nothing: its game takes itself to be over.
    c.guests[0].world.over = Some(Keeper(4));
    c.run(8000);
    assert_eq!(c.host.table.room().unwrap().waits_for, Some(1));
    let stood = c.host.world.tick;
    c.run(5000);
    assert_eq!(c.host.world.tick, stood);
    c.run(14_000);
    assert_eq!(c.host.table.room().unwrap().waits_for, None);
    assert!(!c.here(1) && c.host.world.tick > stood);
    // Catching up counts also while time stands.
    c.host.table.wish(Wish::Pause(true));
    c.guests[0].world.over = None;
    c.until("caught up", |c| c.here(1));
    c.host.table.wish(Wish::Pause(false));
    c.run(3000);
    c.agree();
}

#[test]
fn a_spoiled_world_is_found_and_mended() {
    let mut c = Company::begun(weather(30, 10, 0.02));
    c.run(3000);
    let w = &mut c.guests[0].world;
    let id = w.creatures.ids()[0];
    w.creatures.get_mut(id).unwrap().body.health = 1;
    w.keepers[1].stock.gold += 7;
    c.run(6000);
    assert_eq!(c.host.table.stats().mended, 1);
    assert!(c.guests[0].notices.iter().any(|n| matches!(n, Notice::Mended(_))));
    c.agree();
}

#[test]
fn turns_that_overtake_a_repairing_world_are_not_lost() {
    let mut c = Company::begun(weather(10, 0, 0.0));
    c.run(3000);
    c.guests[0].world.keepers[1].stock.gold += 7;
    let before = c.guests[0].world.tick / 40;
    c.at_once("the guest's print", |c| c.guests[0].world.tick / 40 > before);
    // The world goes a slow way, what comes after it a fast one.
    c.hub.set(1, weather(1500, 0, 0.0));
    c.at_once("the world sent", |c| c.host.table.stats().worlds == 2);
    c.hub.set(1, weather(10, 0, 0.0));
    c.run(5000);
    assert_eq!(c.guests[0].table.stats().worlds, 2);
    assert!(c.host.table.room().unwrap().waits_for.is_none() && c.here(1));
    c.agree();
}

#[test]
fn spoiled_worlds_are_mended_in_foul_weather() {
    for seed in 1..5 {
        let mut c = Company::seeded(seed, weather(40, 200, 0.25)).with_guest();
        c.run(3000);
        c.guests[0].world.keepers[1].stock.gold += 7;
        c.run(8000);
        assert!(c.guests[0].table.stats().mended > 0, "seed {seed}");
        c.agree();
    }
}

/// The first keeper's core goes out: that game ends with its next tick.
fn put_out(world: &mut World) {
    let core = world.keepers[0].core.unwrap();
    if let Some(Thing { kind: ThingKind::Core { health }, .. }) = world.things.get_mut(core) {
        *health = 0;
    }
}

#[test]
fn a_game_that_ends_on_one_machine_only_is_mended() {
    for on_host in [false, true] {
        let mut c = Company::begun(weather(30, 10, 0.0));
        c.run(3000);
        put_out(if on_host { &mut c.host.world } else { &mut c.guests[0].world });
        c.run(9000);
        assert_eq!(c.host.world.over.is_some(), on_host);
        assert_eq!(c.host.table.stats().mended, 1, "on the host: {on_host}");
        c.agree();
    }
}

#[test]
fn a_game_that_ends_alike_needs_no_repair_and_begins_anew() {
    let mut c = Company::begun(weather(60, 20, 0.05));
    c.run(3000);
    c.host.table.order(Order::GiveUp);
    c.run(9000);
    assert!(c.host.world.over.is_some() && c.guests[0].world.over == c.host.world.over);
    assert_eq!((c.host.table.stats().worlds, c.host.table.stats().mended), (1, 0));
    c.host.table.wish(Wish::Begin);
    c.until("the next game", |c| c.guests[0].table.phase() == Phase::Playing && c.guests[0].world.over.is_none());
    c.run(2000);
    c.agree();
}

#[test]
fn a_world_that_cannot_be_read_is_sent_again_and_again() {
    let mut c = Company::open(weather(10, 0, 0.0));
    let mut raw = c.hub.join(c.weather);
    c.run(100);
    raw.pump(c.now);
    raw.send(Peer(0), How::Sure, &Word::hello(PROGRAM, of_rules(&c.rules), "raw", 9).write());
    raw.send(Peer(0), How::Sure, &Word::Wish(Wish::Ready(true)).write());
    c.run(200);
    c.host.table.wish(Wish::Begin);
    c.run(300);
    assert_eq!(c.host.table.stats().worlds, 1);
    raw.send(Peer(0), How::Sure, &Word::Lost.write());
    c.run(300);
    assert_eq!(c.host.table.stats().worlds, 2);
    // Too soon for another, but not forgotten.
    raw.send(Peer(0), How::Sure, &Word::Lost.write());
    c.run(300);
    assert_eq!(c.host.table.stats().worlds, 2);
    c.run(1000);
    assert_eq!(c.host.table.stats().worlds, 3);
}

#[test]
fn the_door_says_why_not() {
    let mut c = Company::open(weather(10, 0, 0.0));
    let other = Machine::new(Table::join(c.hub.join(c.weather), "another", "old", 2));
    c.guests = vec![c.guest("first", 1), other];
    c.run(1000);
    assert_eq!(c.guests[0].table.phase(), Phase::Waiting);
    assert_eq!(c.guests[1].table.phase(), Phase::Ended(Why::Version));
    // The duel has two seats.
    c.guests[1] = c.guest("third", 3);
    c.run(1000);
    assert_eq!(c.guests[1].table.phase(), Phase::Ended(Why::Full));
    let mut others = c.rules.clone();
    others.base.core += 1;
    let mut strange = c.guest("strange", 4);
    for _ in 0..30 {
        c.run(FRAME);
        strange.frame(c.now, &others);
    }
    assert_eq!(strange.table.phase(), Phase::Ended(Why::Rules));
    // Whoever leaves before the game gives the seat free, and may come with the next one.
    c.guests[0].table.leave();
    c.run(500);
    assert_eq!(c.host.table.room().unwrap().seats[1].who, Who::Open);
    c.host.table.leave();
    assert_eq!(c.host.table.phase(), Phase::Ended(Why::Closed));
}

#[test]
fn anybody_may_stop_time_and_the_table_begins_anew() {
    let mut c = Company::begun(weather(40, 10, 0.0));
    c.run(2000);
    c.guests[0].table.wish(Wish::Pause(true));
    c.run(1000);
    let stood = c.host.world.tick;
    c.guests[0].table.order(Order::Flag { at: None });
    c.run(2000);
    assert_eq!(c.host.world.tick, stood);
    assert_eq!(c.guests[0].world.tick, stood);
    assert!(c.host.notices.iter().any(|n| matches!(n, Notice::Paused(_))));
    c.host.table.wish(Wish::Pause(false));
    c.run(1000);
    assert!(c.host.world.tick > stood);
    assert!(!c.guests[0].table.under_way().contains(&Order::Flag { at: None }));
    c.agree();
    c.host.table.wish(Wish::End);
    c.run(1000);
    assert_eq!(c.guests[0].table.phase(), Phase::Waiting);
    c.host.table.wish(Wish::Begin);
    c.until("the next game", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(2000);
    assert!(c.host.world.tick < 100, "{}", c.host.world.tick);
    c.agree();
}

#[test]
fn a_heap_of_orders_goes_through_in_packets() {
    let mut c = Company::begun(weather(20, 0, 0.05));
    for i in 0..1000u32 {
        let at = Tile::new((i % 40) as u8 + 4, (i / 40) as u8 + 4);
        c.guests[0].table.order(Order::Mark { from: at, to: at, on: true });
        c.host.table.order(Order::Mark { from: at, to: at, on: false });
    }
    c.run(5000);
    assert!(c.guests[0].table.under_way().len() < 20 && c.host.table.under_way().len() < 20);
    assert!(c.hub.largest_loose() <= LOOSE);
    c.agree();
}

#[test]
fn a_saved_game_goes_on_with_whoever_comes() {
    let mut c = Company::begun(weather(10, 0, 0.0));
    c.run(3000);
    let save = ug_level::save(&c.host.world);
    let room = c.host.table.room().unwrap().clone();
    let (hub, link) = Hub::open(11);
    c.hub = hub;
    c.host = Machine::new(Table::host(link, PROGRAM, room, Some(ug_level::load(&save).unwrap())));
    c.guests = vec![c.guest("somebody else", 9)];
    c.until("a seat", |c| c.guests[0].table.seat().is_some());
    c.guests[0].table.wish(Wish::Ready(true));
    c.until("ready", |c| ready(c.host.table.room().unwrap(), 1));
    c.host.table.wish(Wish::Begin);
    c.until("the saved game", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(2000);
    assert!(c.here(1));
    c.agree();
}

/// Whether the person of this chair is ready.
fn ready(room: &Room, seat: usize) -> bool {
    matches!(room.seats[seat].who, Who::Person { ready: true, .. })
}

#[test]
fn a_guest_sets_only_their_own_side() {
    let mut c = Company::open(weather(10, 0, 0.0));
    let guest = c.guest("guest", 1);
    c.guests.push(guest);
    c.until("a seat", |c| c.guests[0].table.seat().is_some());
    let host_side = c.host.table.room().unwrap().seats[0].side;
    c.guests[0].table.wish(Wish::Side(host_side));
    c.run(500);
    c.guests[0].table.wish(Wish::Chair { seat: 0, who: Who::Open, side: 1 - host_side });
    c.run(1000);
    for room in [c.host.table.room().unwrap(), c.guests[0].table.room().unwrap()] {
        assert_eq!(room.seats[0].side, host_side);
        assert_eq!(room.seats[1].side, host_side);
    }
}

#[test]
fn a_changed_side_takes_the_ready_marks_of_others_off() {
    let mut c = Company::open(weather(10, 0, 0.0));
    let guest = c.guest("guest", 1);
    c.guests.push(guest);
    c.until("a seat", |c| c.guests[0].table.seat().is_some());
    c.guests[0].table.wish(Wish::Ready(true));
    c.until("ready", |c| ready(c.host.table.room().unwrap(), 1));
    c.host.table.wish(Wish::Side(1));
    c.until("the mark is off", |c| !ready(c.host.table.room().unwrap(), 1));
    assert!(!ready(c.guests[0].table.room().unwrap(), 1));
    c.guests[0].table.wish(Wish::Ready(true));
    c.until("ready again", |c| ready(c.host.table.room().unwrap(), 1));
    c.guests[0].table.wish(Wish::Side(0));
    c.run(1000);
    assert!(ready(c.host.table.room().unwrap(), 1), "a guest keeps their own mark when they change their own side");
}

#[test]
fn no_seat_or_setting_moves_while_the_game_runs() {
    let mut c = Company::begun(weather(40, 10, 0.0));
    c.run(2000);
    let before = c.host.table.room().unwrap().clone();
    c.guests[0].table.wish(Wish::Side(0));
    c.guests[0].table.wish(Wish::Ready(false));
    c.guests[0].table.wish(Wish::Sit(0));
    c.host.table.wish(Wish::Chair { seat: 1, who: Who::Open, side: 0 });
    c.host.table.wish(Wish::Setting { land: "duel".into(), seed: 99, difficulty: before.difficulty, raids: false, goal: 4 });
    c.run(1000);
    let after = c.host.table.room().unwrap();
    assert!(after.playing);
    assert_eq!(after.seats, before.seats);
    assert_eq!((after.seed, after.raids, after.goal), (before.seed, before.raids, before.goal));
    c.agree();
}

#[test]
fn a_saved_game_waits_for_the_missing_and_goes_on_with_the_late() {
    let mut c = Company::begun(weather(10, 0, 0.0));
    c.run(3000);
    let save = ug_level::save(&c.host.world);
    let room = c.host.table.room().unwrap().clone();
    let (hub, link) = Hub::open(12);
    c.hub = hub;
    c.host = Machine::new(Table::host(link, PROGRAM, room, Some(ug_level::load(&save).unwrap())));
    c.guests = Vec::new();
    c.run(2000);
    assert_eq!(c.host.table.phase(), Phase::Waiting);
    c.host.table.wish(Wish::Begin);
    c.run(1000);
    assert_eq!(c.host.table.phase(), Phase::Waiting);
    c.guests = vec![c.guest("late", 5)];
    c.until("a seat", |c| c.guests[0].table.seat().is_some());
    c.guests[0].table.wish(Wish::Ready(true));
    c.until("ready", |c| ready(c.host.table.room().unwrap(), 1));
    c.host.table.wish(Wish::Begin);
    c.until("the game", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(2000);
    c.agree();
}

#[test]
fn a_land_with_no_chair_for_somebody_is_not_chosen() {
    // A third chair with somebody in it: no land of two has a chair for them.
    let mut room = Room::new("duel", 5, "host");
    let difficulty = room.difficulty;
    room.seats.push(Seat { keeper: Keeper(2), person: 0, side: 2, who: Who::Person { name: "away".into(), ready: true, here: false, ping: 0 } });
    let (hub, link) = Hub::open(13);
    let mut c = Company::open(weather(10, 0, 0.0));
    c.hub = hub;
    c.host = Machine::new(Table::host(link, PROGRAM, room, None));
    c.host.table.wish(Wish::Setting { land: "duel".into(), seed: 5, difficulty, raids: true, goal: ug_level::GOAL });
    c.run(500);
    let after = c.host.table.room().unwrap();
    assert_eq!(after.seats.len(), 3, "a land change sends nobody away");
    assert!(matches!(after.seats[2].who, Who::Person { .. }));
}

#[test]
fn a_saved_dungeon_with_nobody_waits_for_a_person_or_the_computer() {
    let mut c = Company::begun(weather(10, 0, 0.0));
    c.run(3000);
    let save = ug_level::save(&c.host.world);
    let mut room = c.host.table.room().unwrap().clone();
    room.seats[1].who = Who::Open;
    let (hub, link) = Hub::open(14);
    c.hub = hub;
    c.host = Machine::new(Table::host(link, PROGRAM, room, Some(ug_level::load(&save).unwrap())));
    c.guests = Vec::new();
    c.run(500);
    assert!(c.host.table.room().unwrap().stranded);
    c.host.table.wish(Wish::Begin);
    c.run(1000);
    assert_eq!(c.host.table.phase(), Phase::Waiting, "an open dungeon of the save does not begin");
    let side = c.host.table.room().unwrap().seats[1].side;
    c.host.table.wish(Wish::Chair { seat: 1, who: Who::Computer(500), side });
    c.until("the computer's chair", |c| !c.host.table.room().unwrap().stranded);
    c.host.table.wish(Wish::Begin);
    c.until("the game", |c| c.host.table.phase() == Phase::Playing);
    assert!(c.host.world.keepers[1].computer.is_some(), "the computer minds the dungeon from the first tick");
}

#[test]
fn noise_is_not_a_word() {
    let mut state = 1u64;
    let mut noise = |len: usize| -> Vec<u8> {
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                (state >> 33) as u8
            })
            .collect()
    };
    for i in 0..20_000 {
        let _ = Word::read(&noise(i % 61));
    }
    let mut c = Company::open(weather(0, 0, 0.0));
    let mut stranger = c.hub.join(c.weather);
    c.run(100);
    stranger.pump(c.now);
    for i in 0..200 {
        stranger.send(Peer(0), How::Sure, &noise(i));
    }
    let guest = c.guest("guest", 1);
    c.guests.push(guest);
    c.until("a seat", |c| c.guests[0].table.seat().is_some());
    assert_eq!(c.host.table.phase(), Phase::Waiting);
}

/// The host and a guest in one dungeon of the duel, the other one the computer's.
fn two_in_one() -> Company {
    let mut c = Company::open(weather(10, 0, 0.0));
    c.host.table.wish(Wish::Chair { seat: 1, who: Who::Computer(300), side: 1 });
    c.host.table.wish(Wish::Second { keeper: Keeper(0), on: true });
    c.run(100);
    c.with_guest_in(2)
}

#[test]
fn two_people_share_a_dungeon_and_the_computer_has_it_only_without_both() {
    let mut c = two_in_one();
    assert_eq!((c.guests[0].table.me(), c.guests[0].table.person()), (Some(Keeper(0)), Some(1)));
    assert_eq!((c.host.table.me(), c.host.table.person()), (Some(Keeper(0)), Some(0)));
    c.run(20_000);
    c.agree();
    // Each of them holds somebody; one sees where the other one's hand is.
    let workers = |c: &Company| {
        let ours = c.host.world.creatures.iter().filter(|(_, x)| x.keeper == Keeper(0) && x.about());
        ours.map(|x| x.0).collect::<Vec<_>>()
    };
    let who = workers(&c);
    (c.host.player, c.guests[0].player) = (None, None);
    c.host.table.order(Order::PickUp { creature: who[0] });
    c.guests[0].table.order(Order::PickUp { creature: who[1] });
    let at = who.iter().find_map(|id| Some(c.host.world.creatures.get(*id)?.walk.at));
    c.guests[0].table.point(at);
    c.at_once("a second hand", |c| c.host.world.keepers[0].magic.hand_of(1).contains(&who[1]));
    c.run(500);
    assert_eq!((c.host.table.beside(), c.guests[0].table.beside()), (at, None));
    // The guest goes: the dungeon stays the host's, and what the guest held falls.
    c.guests[0].table.leave();
    c.run(3000);
    c.guests.clear();
    assert!(c.host.world.keepers[0].magic.hand_of(1).is_empty());
    assert!(c.host.world.keepers[0].computer.is_none() && !c.host.handed.contains(&(Keeper(0), true)));
}

#[test]
fn a_second_seat_is_only_beside_a_person() {
    let mut c = Company::open(weather(10, 0, 0.0));
    // Nobody sits in the other chair: there is nobody to help.
    c.host.table.wish(Wish::Second { keeper: Keeper(1), on: true });
    c.run(100);
    assert_eq!(c.host.table.room().unwrap().seats.len(), 2);
    let (a, b) = (c.guest("a", 1), c.guest("b", 2));
    c.guests.push(a);
    c.until("the first seat", |c| c.guests[0].table.seat() == Some(1));
    c.host.table.wish(Wish::Second { keeper: Keeper(0), on: true });
    c.host.table.wish(Wish::Second { keeper: Keeper(1), on: true });
    c.run(500);
    c.guests.push(b);
    c.until("a second seat", |c| c.guests[1].table.seat() == Some(2));
    c.guests[1].table.wish(Wish::Sit(3));
    c.until("the other second seat", |c| c.guests[1].table.me() == Some(Keeper(1)) && c.guests[1].table.person() == Some(1));
    // The first seat of the row goes away and everybody keeps theirs; then the chair is empty and the helper moves up.
    c.host.table.wish(Wish::Second { keeper: Keeper(0), on: false });
    c.until("a shorter row", |c| c.guests[1].table.seat() == Some(2) && c.guests[1].table.room().unwrap().seats.len() == 3);
    assert_eq!((c.guests[1].table.me(), c.guests[1].table.person()), (Some(Keeper(1)), Some(1)));
    c.guests[0].table.leave();
    c.run(200);
    c.guests.remove(0);
    c.until("the chair", |c| c.guests[0].table.person() == Some(0) && c.guests[0].table.me() == Some(Keeper(1)));
    // Another land: the second seats stay behind the chairs.
    let difficulty = c.host.table.room().unwrap().difficulty;
    c.host.table.wish(Wish::Setting { land: "corners".into(), seed: 5, difficulty, raids: true, goal: ug_level::GOAL });
    c.until("four chairs", |c| c.guests[0].table.room().unwrap().seats.len() == 5);
    let room = c.guests[0].table.room().unwrap();
    assert_eq!((room.chairs().len(), room.seats[4].keeper, room.seats[4].person), (4, Keeper(1), 1));
}

/// The host in the first chair, a guest in the second with a helper beside it: a dungeon of two people, and one of the computer's
/// own in the other. Everybody has begun.
fn two_dungeons() -> Company {
    let mut c = Company::open(weather(10, 0, 0.0));
    let a = c.guest("a", 1);
    c.guests.push(a);
    c.until("the second chair", |c| c.guests[0].table.seat() == Some(1));
    c.host.table.wish(Wish::Second { keeper: Keeper(1), on: true });
    c.run(100);
    let b = c.guest("b", 2);
    c.guests.push(b);
    c.until("the helper's seat", |c| c.guests[1].table.seat() == Some(2));
    for g in &mut c.guests {
        g.table.wish(Wish::Ready(true));
    }
    c.until("ready", |c| ready(c.host.table.room().unwrap(), 1) && ready(c.host.table.room().unwrap(), 2));
    c.host.table.wish(Wish::Begin);
    c.until("the game", |c| c.guests.iter().all(|g| g.table.phase() == Phase::Playing));
    c
}

/// The creature of this keeper that the hand of a person may take.
fn one_of(c: &Company, keeper: u8) -> CreatureId {
    c.host.world.creatures.iter().find(|(_, x)| x.keeper == Keeper(keeper) && x.about()).map(|x| x.0).unwrap()
}

#[test]
fn a_helper_cut_off_lets_go_of_what_it_held_and_comes_back() {
    let mut c = two_in_one();
    c.run(3000);
    let id = one_of(&c, 0);
    c.guests[0].table.order(Order::PickUp { creature: id });
    c.at_once("a second hand", |c| c.host.world.keepers[0].magic.hand_of(1).contains(&id));
    c.hub.cut(1);
    c.run(30_000);
    assert!(!c.here(2));
    assert!(c.host.world.keepers[0].magic.hand_of(1).is_empty(), "what the helper held falls");
    assert!(c.host.world.keepers[0].computer.is_none() && !c.host.handed.contains(&(Keeper(0), true)));
    assert!(c.here(0), "the host is still in the dungeon");
    // Back with the same pass: the same seat, and the game goes on together.
    c.guests.clear();
    let back = c.guest("guest", 1);
    c.guests.push(back);
    c.until("the game again", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(3000);
    assert!(c.here(2));
    assert_eq!((c.guests[0].table.me(), c.guests[0].table.person()), (Some(Keeper(0)), Some(1)));
    c.agree();
}

#[test]
fn a_helper_keeps_the_dungeon_when_the_person_of_its_chair_is_cut_off() {
    let mut c = two_dungeons();
    c.run(3000);
    let id = one_of(&c, 1);
    c.guests[0].table.order(Order::PickUp { creature: id });
    c.at_once("a hand of the chair", |c| c.host.world.keepers[1].magic.hand_of(0).contains(&id));
    c.hub.cut(1);
    c.run(30_000);
    assert!(!c.here(1) && c.here(2));
    assert!(c.host.world.keepers[1].magic.hand_of(0).is_empty(), "what the chair held falls");
    assert!(c.host.world.keepers[1].computer.is_none(), "the helper keeps the dungeon");
    assert!(!c.host.handed.iter().any(|h| h.0 == Keeper(1)));
    // The chair's person comes back, as the same person, and the helper goes on beside them.
    c.guests.remove(0);
    let a = c.guest("a", 1);
    c.guests.insert(0, a);
    c.until("the chair again", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(3000);
    assert!(c.here(1));
    c.agree();
}

#[test]
fn a_dungeon_with_nobody_left_goes_to_the_computer_until_one_is_back() {
    let mut c = two_dungeons();
    c.run(3000);
    c.hub.cut(1);
    c.hub.cut(2);
    c.run(30_000);
    assert!(c.host.world.keepers[1].computer.is_some());
    assert!(c.host.handed.contains(&(Keeper(1), true)));
    c.guests.clear();
    let b = c.guest("b", 2);
    c.guests.push(b);
    c.until("the game again", |c| c.guests[0].table.phase() == Phase::Playing);
    c.run(3000);
    assert!(c.host.world.keepers[1].computer.is_none());
    assert!(c.host.handed.contains(&(Keeper(1), false)));
    c.agree();
}

#[test]
fn a_saved_game_without_its_helper_lets_go_of_what_the_helper_held() {
    let mut c = two_in_one();
    c.run(3000);
    let id = one_of(&c, 0);
    c.guests[0].table.order(Order::PickUp { creature: id });
    c.at_once("a second hand", |c| c.host.world.keepers[0].magic.hand_of(1).contains(&id));
    let save = ug_level::save(&c.host.world);
    let mut room = c.host.table.room().unwrap().clone();
    room.seats[2].who = Who::Open;
    let (hub, link) = Hub::open(15);
    c.hub = hub;
    c.host = Machine::new(Table::host(link, PROGRAM, room, Some(ug_level::load(&save).unwrap())));
    c.guests = Vec::new();
    c.run(500);
    c.host.table.wish(Wish::Begin);
    c.until("the saved game", |c| c.host.table.phase() == Phase::Playing);
    c.run(5000);
    assert!(c.host.world.keepers[0].magic.hand_of(1).is_empty());
    assert_ne!(c.host.world.creatures.get(id).unwrap().driver, Driver::Hand, "nobody hangs in the air");
}

#[test]
fn a_mended_world_keeps_what_the_helper_holds() {
    let mut c = two_in_one();
    c.run(3000);
    let id = one_of(&c, 0);
    c.guests[0].table.order(Order::PickUp { creature: id });
    c.at_once("a second hand", |c| c.host.world.keepers[0].magic.hand_of(1).contains(&id));
    c.run(1000);
    let w = &mut c.guests[0].world;
    let other = w.creatures.ids()[0];
    w.creatures.get_mut(other).unwrap().body.health = 1;
    w.keepers[1].stock.gold += 7;
    c.run(6000);
    assert_eq!(c.host.table.stats().mended, 1);
    c.agree();
    assert!(c.host.world.keepers[0].magic.hand_of(1).contains(&id));
    assert!(c.guests[0].world.keepers[0].magic.hand_of(1).contains(&id));
}
