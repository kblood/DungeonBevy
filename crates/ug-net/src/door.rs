//! The door and the table: who comes in and sits where, what is wished, and what there is to tell about it.

use crate::{
    TURN,
    host::{Held, Host, TICK},
    link::*,
    prints,
    table::{Frame, Notice},
    words::*,
};
use std::time::Duration;
use ug_contract::{Keeper, Rival, Rules, World};

/// What has happened between two looks at the room. `me` is not told about.
pub(crate) fn notices(was: &Room, is: &Room, me: Option<u8>, out: &mut Vec<Notice>) {
    let mine = me.and_then(|m| person(is, m)).map(|p| p.0);
    let (old, new) = (persons(was, mine), persons(is, mine));
    for (name, here) in &new {
        match old.iter().find(|p| p.0 == *name) {
            None => out.push(Notice::Came((*name).to_owned())),
            Some((_, before)) if before != here => {
                out.push(if *here { Notice::Back((*name).to_owned()) } else { Notice::Left((*name).to_owned()) });
            }
            Some(_) => {}
        }
    }
    for (name, _) in old.iter().filter(|p| p.1 && new.iter().all(|n| n.0 != p.0)) {
        out.push(Notice::Left((*name).to_owned()));
    }
    let name = |room: &Room, seat: u8| person(room, seat).map_or_else(String::new, |p| p.0.to_owned());
    match (was.paused, is.paused) {
        (None, Some(seat)) => out.push(Notice::Paused(name(is, seat))),
        (Some(_), None) if is.playing => out.push(Notice::GoesOn(is.went_on.map_or_else(String::new, |seat| name(is, seat)))),
        _ => {}
    }
}
/// Name and presence of the person in a seat.
fn person(room: &Room, seat: u8) -> Option<(&str, bool)> {
    match &room.seats.get(usize::from(seat))?.who {
        Who::Person { name, here, .. } => Some((name, *here)),
        _ => None,
    }
}
fn persons<'a>(room: &'a Room, but: Option<&str>) -> Vec<(&'a str, bool)> {
    (0..room.seats.len() as u8).filter_map(|i| person(room, i)).filter(|p| but != Some(p.0)).collect()
}
/// A saved world in place of a new one, run on to the end of a turn so that turns and ticks fit again.
fn resume(saved: World, world: &mut World, rules: &Rules, frame: &mut Frame) {
    *world = saved;
    while !world.tick.is_multiple_of(TURN) && world.over.is_none() {
        prints::run_tick(world, rules, &mut |_, _| {}, &mut frame.events);
    }
}
/// A name as it may be shown: no control characters, not too long, never empty.
fn clean(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).take(NAME).collect();
    if name.trim().is_empty() { "?".into() } else { name }
}

impl Host {
    /// Lets somebody in, or says why not.
    pub(crate) fn admit(&mut self, peer: Peer, why: Option<Why>, name: &str, pass: u64) {
        let name = clean(name);
        let found = if why.is_none() { self.find_seat(&name, pass) } else { None };
        let Some(seat) = found else {
            self.link.send(peer, How::Sure, &Word::Refuse(why.unwrap_or(Why::Full)).write());
            self.link.close(peer);
            self.peers.remove(&peer);
            return;
        };
        // The same person on a way that has not yet been found silent.
        let old: Vec<Peer> = self.peers.iter().filter(|(p, f)| **p != peer && f.seat == Some(seat)).map(|p| *p.0).collect();
        for p in old {
            self.link.close(p);
            self.peers.remove(&p);
        }
        let ready = matches!(&self.room.seats[seat].who, Who::Person { name: n, ready: true, .. } if *n == name);
        self.room.seats[seat].who = Who::Person { name, ready, here: true, ping: 0 };
        let Held { machine, let_go, .. } = self.held[seat];
        self.held[seat] = Held { pass: Some(pass), machine, let_go, ..Held::default() };
        let playing = self.room.playing;
        let Some(far) = self.peers.get_mut(&peer) else { return };
        far.seat = Some(seat);
        if playing {
            far.confirmed = u32::MAX;
            far.wants_world(false);
        }
        self.link.send(peer, How::Sure, &Word::Admit { seat: seat as u8 }.write());
        self.link.send(peer, How::Sure, &Word::Room(self.room.clone()).write());
    }

    /// The seat with that pass, else an empty chair of that name, else one of a saved game, else before the game an open one.
    fn find_seat(&self, name: &str, pass: u64) -> Option<usize> {
        let (seats, mine) = (&self.room.seats, self.seat);
        let others = move || seats.iter().enumerate().filter(move |s| s.0 != mine);
        let person = |s: &Seat| matches!(s.who, Who::Person { .. });
        let away = |s: &Seat| matches!(s.who, Who::Person { here: false, .. });
        let named = |s: &Seat| matches!(&s.who, Who::Person { name: n, here: false, .. } if n == name);
        others()
            .find(|(i, s)| person(s) && self.held[*i].pass == Some(pass))
            .or_else(|| others().find(|(_, s)| named(s)))
            .or_else(|| others().find(|(i, s)| away(s) && self.held[*i].pass.is_none()))
            .or_else(|| others().find(|(i, s)| !self.room.playing && s.who == Who::Open && self.stands(*i)))
            .map(|s| s.0)
    }

    /// Whether the dungeon of this chair stands. A new game has them all; a saved one has those of its persons.
    pub(crate) fn stands(&self, seat: usize) -> bool {
        let Some(world) = &self.saved else { return true };
        let Some(s) = self.room.seats.get(seat) else { return false };
        world.keepers.get(usize::from(s.keeper.0)).is_some_and(|k| k.plays)
    }

    /// A saved game goes on when each dungeon that stands has a person or the computer in its chair.
    fn fits_saved(&self) -> bool {
        self.room.seats.iter().enumerate().all(|(i, s)| match s.who {
            Who::Open => s.person > 0 || !self.stands(i),
            Who::Computer(_) => self.stands(i),
            Who::Person { .. } => true,
        })
    }

    /// Tells the room whether it is a saved game waiting, and whether it cannot begin yet.
    pub(crate) fn sync_saved(&mut self) {
        self.room.saved = self.saved.is_some();
        self.room.stranded = self.saved.is_some() && !self.fits_saved();
    }

    /// The computer minds the dungeons the table gives it, from the first tick of the saved game on.
    fn mind(&self, world: &mut World) {
        for s in self.room.chairs() {
            if let Who::Computer(skill) = s.who
                && let Some(k) = world.keepers.get_mut(usize::from(s.keeper.0))
            {
                k.computer = Some(Rival { skill, ..Rival::default() });
            }
        }
    }

    /// A link is closed or silent, or somebody has said goodbye.
    pub(crate) fn gone(&mut self, now: Duration, peer: Peer, bye: bool) {
        self.link.close(peer);
        let Some(seat) = self.peers.remove(&peer).and_then(|f| f.seat) else { return };
        if !self.room.playing {
            self.empty(seat);
            self.settle();
        } else if let Some(Seat { who: Who::Person { here, .. }, .. }) = self.room.seats.get_mut(seat) {
            *here = false;
            (self.held[seat].away, self.held[seat].bye) = (Some(now), bye);
        }
    }
    fn empty(&mut self, seat: usize) {
        if let Some(s) = self.room.seats.get_mut(seat) {
            s.who = Who::Open;
            self.held[seat] = Held::default();
        }
    }

    /// Before the game: a second person whose dungeon has nobody in its chair moves up into it, and one whose chair the computer has
    /// must go. A seat for a second person stays only beside a person.
    fn settle(&mut self) {
        if self.room.playing {
            return;
        }
        for i in (self.room.chairs().len()..self.room.seats.len()).rev() {
            let Some(chair) = self.room.seat_of(self.room.seats[i].keeper, 0) else { continue };
            if self.room.seats[chair].who == Who::Open && self.room.seats[i].who != Who::Open {
                self.move_to(i, chair);
            }
            if !matches!(self.room.seats[chair].who, Who::Person { .. }) {
                self.send_away(i);
                self.reseat(|seats| {
                    seats.remove(i);
                });
            }
        }
    }
    /// Whoever sits in one seat goes to another that is open.
    fn move_to(&mut self, from: usize, to: usize) {
        self.room.seats[to].who = std::mem::replace(&mut self.room.seats[from].who, Who::Open);
        self.held.swap(from, to);
        if self.seat == from {
            self.seat = to;
        }
        self.tell_seats(|s| if s == from { to } else { s });
    }
    /// Changes the row of seats: seats may be put in or, when nobody sits there, taken out. Everybody keeps their own.
    fn reseat(&mut self, change: impl FnOnce(&mut Vec<(Option<usize>, Seat)>)) {
        let mut row: Vec<(Option<usize>, Seat)> = self.room.seats.drain(..).enumerate().map(|(i, s)| (Some(i), s)).collect();
        change(&mut row);
        let old = self.held;
        self.held = [Held::default(); SEATS];
        for (held, (was, _)) in self.held.iter_mut().zip(&row) {
            *held = was.map_or(Held::default(), |i| old[i]);
        }
        let place = |seat: usize| row.iter().position(|r| r.0 == Some(seat)).unwrap_or(0);
        self.seat = place(self.seat);
        self.tell_seats(place);
        self.room.seats = row.into_iter().map(|r| r.1).collect();
    }
    /// The guests' seats have other numbers.
    fn tell_seats(&mut self, place: impl Fn(usize) -> usize) {
        for (peer, far) in &mut self.peers {
            let Some(was) = far.seat else { continue };
            let is = place(was);
            if is != was {
                far.seat = Some(is);
                self.link.send(*peer, How::Sure, &Word::Admit { seat: is as u8 }.write());
            }
        }
    }
    /// All people of the dungeon of this seat are on this side.
    fn take_side(&mut self, seat: usize, side: u8) {
        let Some(k) = self.room.seats.get(seat).map(|s| s.keeper) else { return };
        self.room.seats.iter_mut().filter(|s| s.keeper == k).for_each(|s| s.side = side);
    }

    /// What everybody may wish.
    fn wished(&mut self, seat: usize, wish: &Wish) {
        match *wish {
            Wish::Sit(to) => {
                let to = usize::from(to);
                let open = self.room.seats.get(to).is_some_and(|s| s.who == Who::Open) && self.stands(to);
                if !self.room.playing && open && seat < self.room.seats.len() {
                    self.move_to(seat, to);
                    self.unready(Some(to));
                    self.settle();
                }
            }
            // The sides of a saved game are those of its world: they stay.
            Wish::Side(side) if !self.room.playing && self.saved.is_none() && usize::from(side) < self.room.chairs().len() => {
                self.take_side(seat, side);
                self.unready(Some(seat));
            }
            Wish::Ready(is) if !self.room.playing => {
                if let Some(Seat { who: Who::Person { ready, .. }, .. }) = self.room.seats.get_mut(seat) {
                    *ready = is;
                }
            }
            Wish::Pause(true) if self.room.playing => {
                if self.room.paused.is_none() {
                    self.room.paused = Some(seat as u8);
                    self.room.went_on = None;
                }
            }
            Wish::Pause(false) => {
                if self.room.paused.is_some() {
                    self.room.went_on = Some(seat as u8);
                }
                self.room.paused = None;
            }
            _ => {}
        }
    }

    /// The persons who are not the host, nor `except`, are not ready any more: they have to see what has changed.
    fn unready(&mut self, except: Option<usize>) {
        let host = self.seat;
        for (i, s) in self.room.seats.iter_mut().enumerate() {
            if i != host && Some(i) != except && let Who::Person { ready, .. } = &mut s.who {
                *ready = false;
            }
        }
    }

    pub(crate) fn guest_wish(&mut self, seat: usize, wish: Wish) {
        self.wished(seat, &wish);
    }

    pub(crate) fn own_wish(&mut self, now: Duration, wish: Wish, world: &mut World, rules: &Rules, frame: &mut Frame) {
        match wish {
            Wish::Sit(_) | Wish::Ready(_) | Wish::Pause(_) | Wish::Side(_) => self.wished(self.seat, &wish),
            Wish::Setting { land, seed, difficulty, raids, goal } if !self.room.playing && self.saved.is_none() => {
                let Some(land) = ug_level::lands().iter().find(|l| l.key == land) else { return };
                // Nobody is sent away by a land: one that has no chair for a person is not chosen.
                let beyond = |s: &Seat| s.keeper.0 >= land.keepers;
                if self.room.seats.iter().any(|s| beyond(s) && matches!(s.who, Who::Person { .. })) {
                    return;
                }
                (self.room.land, self.room.seed, self.room.difficulty, self.room.raids) = (land.key.into(), seed, difficulty, raids);
                self.room.goal = goal;
                let chairs = self.room.chairs().len();
                self.reseat(|seats| {
                    seats.retain(|s| !beyond(&s.1));
                    for k in chairs..usize::from(land.keepers) {
                        let chair = Seat { keeper: Keeper(k as u8), person: 0, side: k as u8, who: Who::Open };
                        seats.insert(k, (None, chair));
                    }
                });
                self.unready(None);
            }
            Wish::Chair { seat, who, side } if !self.room.playing => {
                let seat = usize::from(seat);
                if seat >= self.room.seats.len() || usize::from(side) >= self.room.chairs().len() {
                    return;
                }
                // Only the chair of a dungeon that stands can be given to the computer; a saved game keeps its sides.
                if matches!(who, Who::Computer(_)) && (self.room.seats[seat].person > 0 || !self.stands(seat)) {
                    return;
                }
                // Nor a dungeon where the host helps.
                let helps = self.room.seats[self.seat].person > 0 && self.room.seats[self.seat].keeper == self.room.seats[seat].keeper;
                if helps && matches!(who, Who::Computer(_)) {
                    return;
                }
                if self.saved.is_none() {
                    self.take_side(seat, side);
                }
                if seat != self.seat && !matches!(who, Who::Person { .. }) {
                    self.send_away(seat);
                    self.room.seats[seat].who = who;
                    self.settle();
                }
                self.unready(None);
            }
            Wish::Second { keeper, on: true } if !self.room.playing && self.room.takes_second(keeper) => {
                let side = self.room.seat_of(keeper, 0).map_or(0, |i| self.room.seats[i].side);
                self.room.seats.push(Seat { keeper, person: 1, side, who: Who::Open });
            }
            Wish::Second { keeper, on: false } if !self.room.playing => {
                if let Some(i) = self.room.seat_of(keeper, 1).filter(|i| *i != self.seat) {
                    self.send_away(i);
                    self.reseat(|seats| {
                        seats.remove(i);
                    });
                }
            }
            Wish::Speed(speed) if [50, 100, 200, 300].contains(&speed) => self.room.speed = speed,
            Wish::Begin => self.begin(now, world, rules, frame),
            Wish::End if self.room.playing => self.end(),
            _ => {}
        }
    }

    /// Whoever sits there has to go.
    fn send_away(&mut self, seat: usize) {
        let there: Vec<Peer> = self.peers.iter().filter(|p| p.1.seat == Some(seat)).map(|p| *p.0).collect();
        for peer in there {
            self.link.send(peer, How::Sure, &Word::Refuse(Why::Out).write());
            self.link.close(peer);
            self.peers.remove(&peer);
        }
        self.empty(seat);
    }

    /// Whether the table may begin: two sides with a dungeon each, or one side together against the town (raids and a goal).
    pub(crate) fn can_begin(&self) -> bool {
        let mut sides: Vec<u8> = self.room.seats.iter().filter(|s| s.who != Who::Open).map(|s| s.side).collect();
        sides.sort_unstable();
        sides.dedup();
        sides.len() >= 2 || self.room.raids && self.room.goal > 0 && !sides.is_empty()
    }

    /// A new world, when everybody is here and ready and the table may begin. A saved game goes on instead.
    fn begin(&mut self, now: Duration, world: &mut World, rules: &Rules, frame: &mut Frame) {
        let all_ready =
            self.room.seats.iter().all(|s| !matches!(s.who, Who::Person { ready: false, .. } | Who::Person { here: false, .. }));
        let saved = self.saved.is_some();
        let fits = !saved || self.fits_saved();
        if (self.room.playing && world.over.is_none()) || !all_ready || !fits || !(saved || self.can_begin()) {
            return;
        }
        match self.saved.take() {
            Some(mut old) => {
                self.mind(&mut old);
                resume(old, world, rules, frame)
            }
            None => *world = ug_level::start_company(&self.room.setup(), rules),
        }
        frame.fresh = true;
        self.room.playing = true;
        (self.room.paused, self.room.waits_for, self.room.went_on) = (None, None, None);
        self.game += 1;
        self.forget();
        for (i, s) in self.room.seats.iter().enumerate() {
            let k = usize::from(s.keeper.0);
            // Whoever the world hands to the computer is taken back when the person is here.
            self.held[i].machine = world.keepers.get(k).is_some_and(|k| k.computer.is_some());
            (self.held[i].away, self.held[i].bye, self.held[i].let_go) = (None, false, false);
        }
        // A saved game may know a second person who is not at this table: what they held is let go.
        let helped = |k: Keeper| self.room.seat_of(k, 1).is_some_and(|i| matches!(self.room.seats[i].who, Who::Person { .. }));
        for k in self.room.chairs().iter().map(|s| s.keeper).filter(|k| !helped(*k)) {
            if world.keepers.get(usize::from(k.0)).is_some_and(|s| s.magic.persons() > 1) {
                self.house.extend(ug_level::let_go(world, k).map(|o| (k, 1, o)));
            }
        }
        for far in self.peers.values_mut().filter(|f| f.seat.is_some()) {
            let mut new = crate::host::Far::new(now);
            (new.seat, new.confirmed) = (far.seat, u32::MAX);
            new.wants_world(false);
            *far = new;
        }
        // The first turn at once, so that there is a world between two turns to send.
        self.clock = u64::from(TURN) * TICK;
    }

    fn forget(&mut self) {
        self.history.clear();
        self.own.clear();
        self.house.clear();
        self.prints.clear();
        self.ending = None;
    }

    /// Back to the table.
    fn end(&mut self) {
        self.room.playing = false;
        (self.room.paused, self.room.waits_for) = (None, None);
        self.forget();
        self.clock = 0;
        for far in self.peers.values_mut() {
            (far.needs_world, far.waited_since, far.behind_since, far.slow) = (None, None, None, false);
            far.pending.clear();
            far.confirmed = 0;
            (far.lost, far.ended, far.has_end) = (false, None, false);
        }
        for seat in 0..self.room.seats.len() {
            self.held[seat].away = None;
            if seat != self.seat && matches!(self.room.seats[seat].who, Who::Person { here: false, .. }) {
                self.empty(seat);
            }
            // Too slow is not gone: whoever is still on a link sits at the table again.
            if self.peers.values().any(|f| f.seat == Some(seat))
                && let Who::Person { here, .. } = &mut self.room.seats[seat].who
            {
                *here = true;
            }
        }
        self.settle();
    }
}
