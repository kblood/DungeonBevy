//! A guest's side of a table: its own orders on the way, the bundles, the clock it plays them by. Owner: lane `line`.

use crate::{
    TURN, door,
    link::*,
    pace::Pace,
    pack::{self, Assembly},
    prints,
    table::{Frame, Notice, Phase, Stats},
    words::*,
};
use std::{collections::BTreeMap, time::Duration};
use ug_contract::{Command, Event, HZ, Keeper, Order, Pos, Rules, World};

/// What one tick counts on the clock: microseconds times ticks a second.
const TICK: u64 = 1_000_000;
/// A frame that comes later than this has stood still.
const LONGEST: Duration = Duration::from_millis(500);
const KEEPALIVE: Duration = Duration::from_millis(100);
/// So long nothing from the host, or no answer at the door.
const SILENT: Duration = Duration::from_secs(10);
/// So many turns behind, and ticks are run as fast as they come, this many a frame.
const FAR_BEHIND: u32 = 10;
const AT_ONCE: u32 = 100;
/// Bundles kept, those that have run too, and own orders that wait, at most.
const KEPT: usize = 4000;
/// So often a world that can't be read is asked for again.
const TRIES: u8 = 3;

pub(crate) struct Guest {
    link: Box<dyn Link>,
    program: String,
    name: String,
    pass: u64,
    host: Option<Peer>,
    greeted: bool,
    rules: Option<u64>,
    born: Option<Duration>,
    heard: Duration,
    last: Option<Duration>,
    seat: Option<u8>,
    room: Option<Room>,
    ended: Option<Why>,
    /// The newest game heard of, and the one whose world is here.
    game: u32,
    loaded: Option<u32>,
    bundles: BTreeMap<u32, Bundle>,
    coming: Assembly,
    /// Orders the host has not confirmed, and the number of the first.
    unsent: Vec<Order>,
    first: u32,
    /// Orders that are in no bundle that has run.
    under: Vec<Order>,
    clock: u64,
    pace: Pace,
    catching: bool,
    sent: Duration,
    /// There is an order or a world to tell of at once.
    urgent: bool,
    /// Where my hand is, and that of the other person in my dungeon.
    hand: Option<Pos>,
    beside: Option<Pos>,
    failures: u8,
    stalled: Option<Duration>,
    stats: Stats,
    notices: Vec<Notice>,
}

impl Guest {
    pub(crate) fn new(link: Box<dyn Link>, program: &str, name: &str, pass: u64) -> Guest {
        Guest {
            link,
            program: program.into(),
            name: name.into(),
            pass,
            host: None,
            greeted: false,
            rules: None,
            born: None,
            heard: Duration::ZERO,
            last: None,
            seat: None,
            room: None,
            ended: None,
            game: 0,
            loaded: None,
            bundles: BTreeMap::new(),
            coming: Assembly::default(),
            unsent: Vec::new(),
            first: 0,
            under: Vec::new(),
            clock: 0,
            pace: Pace::default(),
            catching: false,
            sent: Duration::ZERO,
            urgent: false,
            hand: None,
            beside: None,
            failures: 0,
            stalled: None,
            stats: Stats::default(),
            notices: Vec::new(),
        }
    }

    pub(crate) fn frame(
        &mut self,
        now: Duration,
        world: &mut World,
        rules: &Rules,
        see: &mut dyn FnMut(&World, Option<&[Event]>),
    ) -> Frame {
        let mut frame = Frame::default();
        let dt = self.last.map_or(Duration::ZERO, |l| now.saturating_sub(l).min(LONGEST));
        self.last = Some(now.max(self.last.unwrap_or_default()));
        if self.born.is_none() {
            (self.born, self.heard) = (Some(now), now);
        }
        let print = *self.rules.get_or_insert_with(|| prints::of_rules(rules));
        for news in self.link.pump(now) {
            if self.ended.is_none() {
                self.hear(now, news, world, rules, &mut frame);
            }
        }
        if self.ended.is_none() {
            if let Some(host) = self.host
                && !self.greeted
            {
                self.greeted = true;
                let hello = Word::hello(&self.program, print, &self.name, self.pass);
                self.link.send(host, How::Sure, &hello.write());
            }
            let since = if self.seat.is_some() { self.heard } else { self.born.unwrap_or(now) };
            if now.saturating_sub(since) > SILENT {
                self.ended = Some(Why::Silent);
            }
        }
        if self.ended.is_none() {
            let turned = self.phase() == Phase::Playing && self.run(now, dt, world, rules, see, &mut frame);
            if self.seat.is_some() && (self.urgent || turned || now.saturating_sub(self.sent) >= KEEPALIVE) {
                self.send_orders(now, world);
            }
        }
        frame.part = (self.clock.min(TICK) as f64 / TICK as f64) as f32;
        frame.notices = std::mem::take(&mut self.notices);
        frame
    }

    fn hear(&mut self, now: Duration, news: News, world: &mut World, rules: &Rules, frame: &mut Frame) {
        let bytes = match news {
            News::Came(host) => {
                self.host = Some(host);
                return;
            }
            News::Gone(..) => {
                self.ended = Some(Why::Silent);
                return;
            }
            News::Bytes(_, bytes) => bytes,
        };
        self.heard = now;
        match Word::read(&bytes) {
            Some(Word::Admit { seat }) => self.seat = Some(seat),
            Some(Word::Refuse(why)) => self.ended = Some(why),
            Some(Word::Bye) => self.ended = Some(Why::Closed),
            Some(Word::Room(room)) => self.sit(room),
            Some(Word::Bundles(b)) => self.bundles(b, world),
            Some(Word::World { game, turn, mend, part, of, bytes }) => {
                if !self.newer(game) {
                    return;
                }
                match self.coming.add(game, turn, part, of, bytes) {
                    None => {}
                    Some(Ok(new)) => self.take_world(new, turn, mend, world, rules, frame),
                    Some(Err(())) => {
                        self.failures += 1;
                        if self.failures > TRIES {
                            self.ended = Some(Why::Silent);
                        } else if let Some(host) = self.host {
                            self.link.send(host, How::Sure, &Word::Lost.write());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// The room is another one.
    fn sit(&mut self, room: Room) {
        if let Some(was) = &self.room {
            door::notices(was, &room, self.seat, &mut self.notices);
        }
        if !room.playing {
            self.loaded = None;
            self.drop_game();
            self.clock = 0;
        }
        self.room = Some(room);
    }

    /// Forgets what belongs to a game that is over; the count of the orders goes on.
    fn drop_game(&mut self) {
        self.bundles.clear();
        self.coming = Assembly::default();
        self.first = self.first.wrapping_add(self.unsent.len() as u32);
        self.unsent.clear();
        self.under.clear();
    }
    /// `true` when something of this game is of the newest one.
    fn newer(&mut self, game: u32) -> bool {
        if game > self.game {
            self.game = game;
            self.drop_game();
        }
        game == self.game
    }

    /// The first turn that is still to run, as far as it is known.
    fn start(&self, world: &World) -> Option<u32> {
        match () {
            _ if self.loaded == Some(self.game) => Some(world.tick.div_ceil(TURN)),
            _ => self.coming.coming(self.game).map(|t| t.saturating_add(1)),
        }
    }
    /// The first turn from `from` on whose bundle is missing.
    fn end(&self, from: u32) -> u32 {
        let mut next = from;
        for &turn in self.bundles.range(from..).map(|b| b.0) {
            if turn != next {
                break;
            }
            next += 1;
        }
        next
    }

    fn bundles(&mut self, b: Bundles, world: &World) {
        let confirmed = (b.next_order.saturating_sub(self.first) as usize).min(self.unsent.len());
        self.unsent.drain(..confirmed);
        self.first = self.first.wrapping_add(confirmed as u32);
        if !self.newer(b.game) {
            return;
        }
        self.beside = b.hand;
        let start = self.start(world).unwrap_or(0);
        for bundle in b.bundles.into_iter().filter(|x| x.turn >= start && x.turn < u32::MAX / TURN) {
            self.bundles.insert(bundle.turn, bundle);
        }
        while self.bundles.len() > KEPT {
            self.bundles.pop_first();
        }
    }

    fn take_world(&mut self, new: World, turn: u32, mend: bool, world: &mut World, rules: &Rules, frame: &mut Frame) {
        if mend && self.loaded == Some(self.game) {
            let text = self.compare(world, &new, rules);
            self.notices.push(Notice::Mended(text));
            self.stats.mended += 1;
        }
        *world = new;
        self.loaded = Some(self.game);
        self.bundles = self.bundles.split_off(&turn.saturating_add(1));
        self.under = self.unsent.clone();
        (self.clock, self.catching, self.stalled, self.urgent) = (0, false, None, true);
        self.pace.rest();
        frame.fresh = true;
        self.stats.worlds += 1;
    }

    /// The first difference between my world, run on as far as my bundles go, and the host's.
    fn compare(&self, mine: &mut World, theirs: &World, rules: &Rules) -> String {
        while mine.tick < theirs.tick && mine.over.is_none() {
            if mine.tick.is_multiple_of(TURN) {
                let Some(bundle) = self.bundles.get(&(mine.tick / TURN)) else { break };
                queue(mine, bundle);
            }
            ug_sim::step(mine, rules);
        }
        let what = prints::first_difference(mine, theirs).unwrap_or_else(|| "nothing in the save".into());
        if mine.tick == theirs.tick { what } else { format!("(ticks {} and {}) {what}", mine.tick, theirs.tick) }
    }

    /// My dungeon, and which of its people I am.
    fn me(&self) -> Option<(Keeper, u8)> {
        let seat = self.room.as_ref()?.seats.get(usize::from(self.seat?))?;
        Some((seat.keeper, seat.person))
    }

    /// Runs what the clock says and the bundles allow. `true` when a turn began.
    fn run(
        &mut self,
        now: Duration,
        dt: Duration,
        world: &mut World,
        rules: &Rules,
        see: &mut dyn FnMut(&World, Option<&[Event]>),
        frame: &mut Frame,
    ) -> bool {
        let Some(room) = &self.room else { return false };
        let (speed, paused) = (room.speed.clamp(1, 1000), room.paused.is_some());
        let period = Duration::from_micros(u64::from(TURN) * 100_000_000 / (u64::from(HZ) * u64::from(speed)));
        let start = world.tick.div_ceil(TURN);
        let end = self.end(start);
        let in_hand = |tick: u32| end.saturating_mul(TURN).saturating_sub(tick);
        let waiting = room.waits_for.is_some();
        let percent = if paused {
            self.pace.rest();
            self.stalled = None;
            100
        } else {
            // While the host waits for somebody the turns come late for everybody: that is not the way's doing.
            if waiting {
                self.pace.rest();
            } else {
                self.pace.heard(now, end, period);
            }
            self.pace.percent(in_hand(world.tick), dt, period)
        };
        self.clock += dt.as_micros() as u64 * u64::from(HZ) * u64::from(speed) / 100 * percent / 100;
        let wanted = self.pace.wanted(period);
        if end - start > FAR_BEHIND + wanted / TURN {
            self.catching = true;
        }
        let mine = self.me();
        let (mut at_once, mut turned) = (AT_ONCE, false);
        while world.over.is_none() {
            let extra = self.catching && at_once > 0 && in_hand(world.tick) > wanted;
            if self.clock < TICK && !extra {
                break;
            }
            if world.tick.is_multiple_of(TURN) {
                // It stays: a world that repairs this one may be older than what has run here, and the host does not say it again.
                let Some(bundle) = self.bundles.get(&(world.tick / TURN)) else {
                    if !paused {
                        let since = *self.stalled.get_or_insert(now);
                        self.stats.stall = self.stats.stall.max(now.saturating_sub(since));
                    }
                    break;
                };
                for &(by, person, order) in &bundle.orders {
                    if Some((by, person)) == mine
                        && let Some(i) = self.under.iter().position(|o| *o == order)
                    {
                        self.under.remove(i);
                    }
                }
                queue(world, bundle);
                turned = true;
            }
            if extra {
                at_once -= 1;
            } else {
                self.clock -= TICK;
            }
            // Only time seen without the bundle counts: it may have come long before this frame.
            self.stalled = None;
            prints::run_tick(world, rules, see, &mut frame.events);
            if let (Some((tick, print, full)), Some(host)) = (prints::due(world), self.host) {
                let over = world.over.is_some();
                self.link.send(host, How::Sure, &Word::Print { tick, print, full, over }.write());
            }
        }
        if in_hand(world.tick) <= wanted {
            self.catching = false;
        }
        self.clock = self.clock.min(TICK);
        turned
    }

    fn send_orders(&mut self, now: Duration, world: &World) {
        let Some(host) = self.host else { return };
        let n = pack::fitting(self.unsent.iter());
        let loaded = self.loaded == Some(self.game);
        let word = Word::Orders(Orders {
            game: self.game,
            first: self.first,
            orders: self.unsent[..n].to_vec(),
            next_turn: self.start(world).map_or(0, |s| self.end(s)),
            tick: if loaded { world.tick } else { 0 },
            hand: self.hand,
        });
        self.link.send(host, How::Loose, &word.write());
        (self.sent, self.urgent) = (now, false);
    }

    pub(crate) fn order(&mut self, order: Order) {
        if self.phase() == Phase::Playing && self.unsent.len() < KEPT && !matches!(order, Order::Computer { .. }) {
            self.unsent.push(order);
            self.under.push(order);
            self.urgent = true;
        }
    }
    pub(crate) fn point(&mut self, at: Option<Pos>) {
        self.hand = at;
    }
    pub(crate) fn beside(&self) -> Option<Pos> {
        self.beside
    }
    pub(crate) fn under_way(&self) -> &[Order] {
        &self.under
    }
    pub(crate) fn wish(&mut self, wish: Wish) {
        if let (Some(host), Some(_), None) = (self.host, self.seat, self.ended)
            && matches!(wish, Wish::Sit(_) | Wish::Ready(_) | Wish::Pause(_) | Wish::Side(_))
        {
            self.link.send(host, How::Sure, &Word::Wish(wish).write());
        }
    }
    pub(crate) fn room(&self) -> Option<&Room> {
        self.room.as_ref()
    }
    pub(crate) fn seat(&self) -> Option<u8> {
        self.seat
    }
    pub(crate) fn phase(&self) -> Phase {
        match (self.ended, self.seat, &self.room) {
            (Some(why), ..) => Phase::Ended(why),
            (None, Some(_), Some(room)) if !room.playing => Phase::Waiting,
            (None, Some(_), Some(_)) if self.loaded == Some(self.game) => Phase::Playing,
            (None, Some(_), Some(_)) => Phase::Fetching,
            _ => Phase::Knocking,
        }
    }
    pub(crate) fn stats(&self) -> Stats {
        self.stats
    }
    pub(crate) fn traffic(&self) -> Traffic {
        self.link.traffic()
    }
    pub(crate) fn leave(&mut self) {
        if self.ended.is_some() {
            return;
        }
        if let Some(host) = self.host {
            self.link.send(host, How::Sure, &Word::Bye.write());
            self.link.close(host);
        }
        self.ended = Some(Why::Closed);
    }
}
/// The orders of a bundle, for the tick that is about to run.
fn queue(world: &mut World, bundle: &Bundle) {
    let tick = world.tick + 1;
    world.queue.extend(bundle.orders.iter().map(|&(by, person, order)| Command { tick, by, person, order }));
}
