//! The door and the table: who comes in and sits where, what is wished, and what there is to tell about it.

use crate::{
    TURN,
    host::{Held, Host, TICK},
    link::*,
    table::{Frame, Notice},
    words::*,
};
use std::time::Duration;
use ug_contract::{Rules, World};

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
        (Some(seat), None) if is.playing => out.push(Notice::GoesOn(name(was, seat))),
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
        let machine = self.held[seat].machine;
        self.held[seat] = Held { pass: Some(pass), machine, ..Held::default() };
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
            .or_else(|| others().find(|(_, s)| !self.room.playing && s.who == Who::Open))
            .map(|s| s.0)
    }

    /// A link is closed or silent, or somebody has said goodbye.
    pub(crate) fn gone(&mut self, now: Duration, peer: Peer, bye: bool) {
        self.link.close(peer);
        let Some(seat) = self.peers.remove(&peer).and_then(|f| f.seat) else { return };
        if !self.room.playing {
            self.empty(seat);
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

    /// What everybody may wish. `true` when somebody has moved.
    fn wished(&mut self, seat: usize, wish: &Wish) -> Option<usize> {
        match *wish {
            Wish::Sit(to) => {
                let to = usize::from(to);
                if !self.room.playing && self.room.seats.get(to).is_some_and(|s| s.who == Who::Open) && seat < self.room.seats.len() {
                    self.room.seats[to].who = std::mem::replace(&mut self.room.seats[seat].who, Who::Open);
                    self.held.swap(seat, to);
                    return Some(to);
                }
            }
            Wish::Ready(is) => {
                if let Some(Seat { who: Who::Person { ready, .. }, .. }) = self.room.seats.get_mut(seat) {
                    *ready = is;
                }
            }
            Wish::Pause(true) if self.room.playing => {
                self.room.paused.get_or_insert(seat as u8);
            }
            Wish::Pause(false) => self.room.paused = None,
            _ => {}
        }
        None
    }

    pub(crate) fn guest_wish(&mut self, peer: Peer, seat: usize, wish: Wish) {
        if let Some(to) = self.wished(seat, &wish)
            && let Some(far) = self.peers.get_mut(&peer)
        {
            far.seat = Some(to);
            self.link.send(peer, How::Sure, &Word::Admit { seat: to as u8 }.write());
        }
    }

    pub(crate) fn own_wish(&mut self, now: Duration, wish: Wish, world: &mut World, rules: &Rules, frame: &mut Frame) {
        match wish {
            Wish::Sit(_) | Wish::Ready(_) | Wish::Pause(_) => {
                if let Some(to) = self.wished(self.seat, &wish) {
                    self.seat = to;
                }
            }
            Wish::Setting { land, seed, difficulty, raids, goal } if !self.room.playing => {
                let Some(land) = ug_level::lands().iter().find(|l| l.key == land) else { return };
                (self.room.land, self.room.seed, self.room.difficulty, self.room.raids) = (land.key.into(), seed, difficulty, raids);
                self.room.goal = goal;
                let seats = usize::from(land.keepers).min(SEATS);
                for seat in seats..self.room.seats.len() {
                    self.send_away(seat);
                }
                self.room.seats.truncate(seats);
                for k in self.room.seats.len()..seats {
                    self.room.seats.push(Seat { keeper: ug_contract::Keeper(k as u8), side: k as u8, who: Who::Open });
                }
                self.seat = self.seat.min(seats.saturating_sub(1));
            }
            Wish::Chair { seat, who, side } if !self.room.playing => {
                let seat = usize::from(seat);
                if seat >= self.room.seats.len() {
                    return;
                }
                self.room.seats[seat].side = side;
                if seat != self.seat && !matches!(who, Who::Person { .. }) {
                    self.send_away(seat);
                    self.room.seats[seat].who = who;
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

    /// A new world, when everybody is here and ready and two sides have taken chairs.
    fn begin(&mut self, now: Duration, world: &mut World, rules: &Rules, frame: &mut Frame) {
        let all_ready =
            self.room.seats.iter().all(|s| !matches!(s.who, Who::Person { ready: false, .. } | Who::Person { here: false, .. }));
        let mut sides: Vec<u8> = self.room.seats.iter().filter(|s| s.who != Who::Open).map(|s| s.side).collect();
        sides.sort_unstable();
        sides.dedup();
        if (self.room.playing && world.over.is_none()) || !all_ready || sides.len() < 2 {
            return;
        }
        *world = ug_level::start_company(&self.room.setup(), rules);
        frame.fresh = true;
        self.room.playing = true;
        (self.room.paused, self.room.waits_for) = (None, None);
        self.game += 1;
        self.forget();
        for (i, s) in self.room.seats.iter().enumerate() {
            self.held[i].machine = matches!(s.who, Who::Computer(_));
            (self.held[i].away, self.held[i].bye) = (None, false);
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
    }
}
