//! The host's side of a table: its clock, the row of orders, the prints, the world for whoever needs it. Owner: lane `line`.

use crate::{
    PROTOCOL, TURN, door,
    link::*,
    prints,
    table::{Frame, Notice, Phase, Stats},
    words::*,
};
use std::{
    collections::{BTreeMap, VecDeque},
    time::Duration,
};
use ug_contract::{Event, Keeper, Order, Pos, Rules, World};

/// What one tick counts on the clock: microseconds times ticks a second.
pub(crate) const TICK: u64 = 1_000_000;
/// A frame that comes later than this has stood still.
const LONGEST: Duration = Duration::from_millis(250);
/// Say something so often even when there is nothing to say.
const KEEPALIVE: Duration = Duration::from_millis(100);
/// So long nothing: they are gone. So long gone: the computer takes over.
const SILENT: Duration = Duration::from_secs(5);
const ABSENT: Duration = Duration::from_secs(20);
/// Orders of one person that wait here.
const ORDERS: usize = 200;
/// Own orders that wait, at most.
const OWN: usize = 4000;
/// Ticks behind at normal speed: waited for, and good again. For so long, and at most so long.
const BEHIND: u32 = 60;
const CAUGHT: u32 = 20;
const PATIENCE: Duration = Duration::from_secs(1);
const WAITING: Duration = Duration::from_secs(20);
/// Between two repairs for one guest.
pub(crate) const AGAIN: Duration = Duration::from_secs(5);

/// Somebody who has come to the door.
pub(crate) struct Far {
    /// Place in the room, once admitted.
    pub seat: Option<usize>,
    pub since: Duration,
    pub heard: Duration,
    /// Messages that were no words.
    pub bad: u32,
    /// Orders that have come and are in no bundle yet, and the number of the next one.
    pub pending: Vec<Order>,
    pub next_order: u32,
    /// Where its hand is.
    pub hand: Option<Pos>,
    /// It has all bundles before this turn; `u32::MAX` while its world is not sent.
    pub confirmed: u32,
    /// The world is to be sent; `true` as a repair.
    pub needs_world: Option<bool>,
    /// The tick of a world on its way.
    pub fetching: Option<u32>,
    pub sent: Duration,
    /// Ticks it has run, as it says.
    pub tick: u32,
    /// Prints of earlier ticks are of a world that is gone.
    pub checked_from: u32,
    pub repaired: Option<Duration>,
    /// It could not go on and wants the world.
    pub lost: bool,
    /// Its game has ended, as it says: tick and print, not yet compared.
    pub ended: Option<(u32, u64)>,
    /// It has the same end as the host, or has been sent it.
    pub has_end: bool,
    pub behind_since: Option<Duration>,
    pub waited_since: Option<Duration>,
    /// Too slow for too long: counts as away until it has caught up.
    pub slow: bool,
}
impl Far {
    pub(crate) fn new(now: Duration) -> Far {
        Far {
            seat: None,
            since: now,
            heard: now,
            bad: 0,
            pending: Vec::new(),
            next_order: 0,
            hand: None,
            confirmed: 0,
            needs_world: None,
            fetching: None,
            sent: Duration::ZERO,
            tick: 0,
            checked_from: 0,
            repaired: None,
            lost: false,
            ended: None,
            has_end: false,
            behind_since: None,
            waited_since: None,
            slow: false,
        }
    }
    /// The world is to go out; until then no bundles, they may be of turns before it.
    pub(crate) fn wants_world(&mut self, mend: bool) {
        if self.needs_world.is_none() {
            self.needs_world = Some(mend);
        }
        self.behind_since = None;
        self.waited_since = None;
    }
}
/// What the host remembers of a seat besides what everybody sees.
#[derive(Clone, Copy, Default)]
pub(crate) struct Held {
    /// Of the person who sits or sat here.
    pub pass: Option<u64>,
    /// Since when they are away.
    pub away: Option<Duration>,
    /// They said goodbye: no waiting.
    pub bye: bool,
    /// What this person held has been let go.
    pub let_go: bool,
    /// Of a chair: the computer has been told to look after the dungeon.
    pub machine: bool,
}

pub(crate) struct Host {
    pub link: Box<dyn Link>,
    pub program: String,
    pub rules: Option<u64>,
    pub room: Room,
    /// The room as everybody has it.
    told: Room,
    pub seat: usize,
    pub peers: BTreeMap<Peer, Far>,
    pub held: [Held; SEATS],
    pub own: Vec<Order>,
    pub wishes: Vec<Wish>,
    /// Games begun at this table.
    pub game: u32,
    pub history: VecDeque<Bundle>,
    /// Orders the host gives for dungeons whose people are away.
    pub house: Vec<(Keeper, u8, Order)>,
    hand: Option<Pos>,
    pub prints: VecDeque<(u32, u64, bool)>,
    /// Since when the game is over, at which tick, and the print of that.
    pub ending: Option<(Duration, u32, u64)>,
    /// A world to go on with, once the table begins.
    pub saved: Option<World>,
    last: Option<Duration>,
    pub clock: u64,
    pinged: Duration,
    pub ended: bool,
    pub stats: Stats,
    notices: Vec<Notice>,
}

impl Host {
    pub(crate) fn new(link: Box<dyn Link>, program: &str, mut room: Room, world: Option<World>) -> Host {
        room.seats.truncate(SEATS);
        let person = |s: &Seat| matches!(s.who, Who::Person { .. });
        let present = |s: &Seat| matches!(s.who, Who::Person { here: true, .. });
        let seat = room.seats.iter().position(present).or_else(|| room.seats.iter().position(person)).unwrap_or(0);
        // A saved game waits at the table until it is begun: its chairs are as they were, and the persons are away.
        room.playing = false;
        room.paused = None;
        room.went_on = None;
        room.waits_for = None;
        for (i, s) in room.seats.iter_mut().enumerate() {
            if let Who::Person { here, ready, ping, .. } = &mut s.who {
                (*here, *ping) = (i == seat, 0);
                *ready |= i == seat;
            }
        }
        Host {
            link,
            program: program.into(),
            rules: None,
            told: room.clone(),
            room,
            seat,
            peers: BTreeMap::new(),
            held: [Held::default(); SEATS],
            own: Vec::new(),
            wishes: Vec::new(),
            game: 0,
            history: VecDeque::new(),
            house: Vec::new(),
            hand: None,
            prints: VecDeque::new(),
            ending: None,
            saved: world,
            last: None,
            clock: 0,
            pinged: Duration::ZERO,
            ended: false,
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
        self.rules.get_or_insert_with(|| prints::of_rules(rules));
        let news = self.link.pump(now);
        if self.ended {
            return frame;
        }
        for n in news {
            self.hear(now, n, world);
        }
        for wish in std::mem::take(&mut self.wishes) {
            self.own_wish(now, wish, world, rules, &mut frame);
        }
        self.look_after(now, world);
        if self.room.playing {
            self.mend(now, world);
        }
        let mut closed = false;
        if self.room.playing {
            closed = self.run(now, dt, world, rules, see, &mut frame);
        }
        self.tell(now, closed);
        frame.part = (self.clock.min(TICK) as f64 / TICK as f64) as f32;
        frame.notices = std::mem::take(&mut self.notices);
        frame
    }

    /// Sends the room to all who have a seat, when it is another one.
    pub(crate) fn tell_room(&mut self) {
        self.sync_saved();
        if self.room == self.told {
            return;
        }
        door::notices(&self.told, &self.room, Some(self.seat as u8), &mut self.notices);
        let word = Word::Room(self.room.clone()).write();
        for (peer, far) in &self.peers {
            if far.seat.is_some() {
                self.link.send(*peer, How::Sure, &word);
            }
        }
        self.told = self.room.clone();
    }

    fn tell(&mut self, now: Duration, closed: bool) {
        if now.saturating_sub(self.pinged) >= Duration::from_secs(2) {
            self.pinged = now;
            for (peer, far) in &self.peers {
                let ms = self.link.ping(*peer).map_or(0, |p| p.as_millis().min(9999) as u16);
                if let Some(Seat { who: Who::Person { ping, .. }, .. }) = far.seat.and_then(|s| self.room.seats.get_mut(s))
                    && ping.abs_diff(ms) > 5
                {
                    *ping = ms;
                }
            }
        }
        self.tell_room();
        let due: Vec<Peer> = self
            .peers
            .iter()
            .filter(|(_, f)| f.seat.is_some() && (closed || now.saturating_sub(f.sent) >= KEEPALIVE))
            .map(|p| *p.0)
            .collect();
        for peer in due {
            self.send_bundles(now, peer);
        }
    }

    fn hear(&mut self, now: Duration, news: News, world: &World) {
        match news {
            News::Came(peer) => {
                if self.peers.len() < 16 {
                    self.peers.insert(peer, Far::new(now));
                } else {
                    self.link.close(peer);
                }
            }
            News::Gone(peer, _) => self.gone(now, peer, false),
            News::Bytes(peer, bytes) => {
                let Some(far) = self.peers.get_mut(&peer) else { return };
                far.heard = now;
                match Word::read(&bytes) {
                    None => {
                        far.bad += 1;
                        if far.bad > 50 {
                            self.gone(now, peer, false);
                        }
                    }
                    Some(word) => self.word(now, peer, word, world),
                }
            }
        }
    }

    fn word(&mut self, now: Duration, peer: Peer, word: Word, world: &World) {
        let Some(far) = self.peers.get_mut(&peer) else { return };
        let Some(seat) = far.seat else {
            if let Word::Hello { protocol, program, rules, name, pass } = word {
                let same = protocol == PROTOCOL && program == self.program;
                let why = match () {
                    _ if !same => Some(Why::Version),
                    _ if Some(rules) != self.rules => Some(Why::Rules),
                    _ => None,
                };
                self.admit(peer, why, &name, pass);
            }
            return;
        };
        match word {
            Word::Orders(o) => self.orders(peer, o, world),
            Word::Wish(wish) => self.guest_wish(seat, wish),
            Word::Print { tick, print, over: true, .. } => {
                if tick >= far.checked_from {
                    far.ended = Some((tick, print));
                }
            }
            Word::Print { tick, print, full, .. } => {
                let other = self.prints.iter().any(|p| p.0 == tick && p.2 == full && p.1 != print);
                let lately = far.repaired.is_some_and(|at| now.saturating_sub(at) < AGAIN);
                if other && tick >= far.checked_from && far.needs_world.is_none() && !lately {
                    far.repaired = Some(now);
                    far.wants_world(true);
                    self.stats.mended += 1;
                }
            }
            // Kept until it may be served: it is said only once.
            Word::Lost => far.lost = self.room.playing,
            Word::Bye => self.gone(now, peer, true),
            _ => {}
        }
    }

    /// Orders and, with them, how far the guest is.
    fn orders(&mut self, peer: Peer, o: Orders, world: &World) {
        let Some(far) = self.peers.get_mut(&peer) else { return };
        if o.game != self.game || !self.room.playing {
            return;
        }
        // It has dropped orders of an older world: the count goes on from its number.
        if o.first > far.next_order {
            far.next_order = o.first;
        }
        let known = (far.next_order - o.first) as usize;
        let room = ORDERS.saturating_sub(far.pending.len());
        let new: Vec<Order> = o.orders.into_iter().skip(known).take(room).collect();
        far.next_order = far.next_order.saturating_add(new.len() as u32);
        // Only the host says who plays a dungeon.
        far.pending.extend(new.into_iter().filter(|o| !matches!(o, Order::Computer { .. })));
        let next = world.tick.div_ceil(TURN);
        if far.confirmed != u32::MAX && o.next_turn <= next {
            far.confirmed = far.confirmed.max(o.next_turn);
            if self.history.front().is_some_and(|b| far.confirmed < b.turn) {
                far.wants_world(false);
            }
        }
        far.hand = o.hand;
        far.tick = far.tick.max(o.tick.min(world.tick));
        if far.fetching.is_some_and(|t| far.tick >= t) {
            far.fetching = None;
        }
    }

    /// Who is gone, who is too slow, and for whom the computer takes over.
    fn look_after(&mut self, now: Duration, world: &World) {
        let silent: Vec<Peer> = self
            .peers
            .iter()
            .filter(|(_, f)| now.saturating_sub(f.heard) > SILENT || f.seat.is_none() && now.saturating_sub(f.since) > SILENT * 2)
            .map(|p| *p.0)
            .collect();
        for peer in silent {
            self.gone(now, peer, false);
        }
        let over = world.over.is_some();
        let running = self.room.playing && self.room.paused.is_none() && !over;
        let speed = self.room.speed;
        let mut waits = None;
        for far in self.peers.values_mut() {
            let Some(seat) = far.seat else { continue };
            let behind = world.tick.saturating_sub(far.tick);
            let caught = behind <= CAUGHT * speed / 100;
            let here = |room: &mut Room, is: bool| {
                if let Some(Seat { who: Who::Person { here, .. }, .. }) = room.seats.get_mut(seat) {
                    *here = is;
                }
            };
            // Also while time stands. After the end nobody is too slow, and a new game wants everybody here.
            let settled = far.needs_world.is_none() && far.fetching.is_none();
            if far.slow && (over || caught && settled) {
                far.slow = false;
                self.held[seat].away = None;
                here(&mut self.room, true);
            }
            if !running || !settled {
                far.behind_since = None;
                if !running {
                    far.waited_since = None;
                }
                continue;
            }
            if far.slow {
                // Nothing more to do until it has caught up.
            } else if let Some(since) = far.waited_since {
                if caught {
                    far.waited_since = None;
                } else if now.saturating_sub(since) > WAITING {
                    (far.waited_since, far.slow) = (None, true);
                    self.held[seat].away = Some(now);
                    here(&mut self.room, false);
                } else {
                    waits = Some(seat as u8);
                }
            } else if behind > BEHIND * speed / 100 {
                let since = *far.behind_since.get_or_insert(now);
                if now.saturating_sub(since) > PATIENCE {
                    (far.waited_since, far.behind_since) = (Some(now), None);
                    waits = Some(seat as u8);
                }
            } else {
                far.behind_since = None;
            }
        }
        self.room.waits_for = waits;
        if self.room.playing {
            self.take_over(now, world);
        }
    }

    /// Whoever is away for long lets go of what they held. Once nobody of a dungeon is left the computer has it, until one is back.
    fn take_over(&mut self, now: Duration, world: &World) {
        let gone = |i: usize, s: &Seat, held: &Held| {
            let away = held.bye || held.away.is_some_and(|at| now.saturating_sub(at) >= ABSENT);
            matches!(s.who, Who::Person { here: false, .. }) && i != self.seat && away
        };
        let here = |s: &Seat| matches!(s.who, Who::Person { here: true, .. });
        for (i, s) in self.room.seats.iter().enumerate() {
            let held = &mut self.held[i];
            if gone(i, s, held) && !held.let_go {
                self.house.extend(ug_level::let_go(world, s.keeper).map(|o| (s.keeper, s.person, o)));
                held.let_go = true;
            } else if here(s) && held.let_go {
                // Still waiting here: they never left as far as the world knows.
                self.house.retain(|o| (o.0, o.1) != (s.keeper, s.person) || !matches!(o.2, Order::Release | Order::Drop { .. }));
                held.let_go = false;
            }
        }
        for (i, chair) in self.room.chairs().iter().enumerate() {
            let k = chair.keeper;
            let people = || self.room.seats.iter().enumerate().filter(|p| p.1.keeper == k && matches!(p.1.who, Who::Person { .. }));
            let nobody = people().count() > 0 && people().all(|(i, s)| gone(i, s, &self.held[i]));
            let back = people().any(|p| here(p.1));
            if nobody && !self.held[i].machine {
                self.house.extend([Order::Flag { at: None }, Order::Computer { on: true }].map(|o| (k, 0, o)));
                self.held[i].machine = true;
            } else if back && self.held[i].machine {
                let before = self.house.len();
                self.house.retain(|o| o.0 != k || !matches!(o.2, Order::Flag { .. } | Order::Computer { .. }));
                if self.house.len() == before {
                    self.house.push((k, 0, Order::Computer { on: false }));
                }
                self.held[i].machine = false;
            }
        }
    }

    pub(crate) fn point(&mut self, at: Option<Pos>) {
        self.hand = at;
    }
    pub(crate) fn beside(&self) -> Option<Pos> {
        self.hand_beside(self.seat)
    }
    /// The hand of the other person in the dungeon of this seat.
    pub(crate) fn hand_beside(&self, seat: usize) -> Option<Pos> {
        let keeper = self.room.seats.get(seat)?.keeper;
        let other = self.room.seats.iter().enumerate().position(|(i, s)| i != seat && s.keeper == keeper)?;
        if other == self.seat {
            return self.hand;
        }
        self.peers.values().find(|f| f.seat == Some(other))?.hand
    }

    pub(crate) fn order(&mut self, order: Order) {
        if self.room.playing && !self.ended && self.own.len() < OWN && !matches!(order, Order::Computer { .. }) {
            self.own.push(order);
        }
    }
    pub(crate) fn under_way(&self) -> &[Order] {
        &self.own
    }
    pub(crate) fn wish(&mut self, wish: Wish) {
        self.wishes.push(wish);
    }
    pub(crate) fn room(&self) -> &Room {
        &self.room
    }
    pub(crate) fn seat(&self) -> Option<u8> {
        Some(self.seat as u8)
    }
    pub(crate) fn phase(&self) -> Phase {
        match () {
            _ if self.ended => Phase::Ended(Why::Closed),
            _ if self.room.playing => Phase::Playing,
            _ => Phase::Waiting,
        }
    }
    pub(crate) fn stats(&self) -> Stats {
        self.stats
    }
    pub(crate) fn traffic(&self) -> Traffic {
        self.link.traffic()
    }
    pub(crate) fn leave(&mut self) {
        if self.ended {
            return;
        }
        self.ended = true;
        for peer in self.peers.keys() {
            self.link.send(*peer, How::Sure, &Word::Bye.write());
            self.link.close(*peer);
        }
        self.peers.clear();
    }
}
