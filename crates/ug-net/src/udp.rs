//! The way over the network: plain UDP from the standard library. The host opens one port and everybody else goes there.
//!
//! Who knocks gets a number that only the right address can know and has to send it back, so nobody can be made to answer to a stranger
//! and no memory is spent on somebody who isn't there. Nothing is secret: names and orders can be read on the way.

use crate::{
    link::*,
    pipe::{Heard, LONGEST, PACKET, Pipe},
    words::Why,
};
use std::{
    collections::BTreeMap,
    hash::{BuildHasher, RandomState},
    io::ErrorKind,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs, UdpSocket},
    sync::{Mutex, mpsc},
    time::Duration,
};

/// Changes with the form of the packets; the words have a number of their own.
const MARK: [u8; 4] = *b"LOG1";
/// First byte after the mark.
const KNOCK: u8 = 0;
const ANSWER: u8 = 1;
const DATA: u8 = 2;
const BYE: u8 = 3;
/// So long without a sound, and somebody is gone.
const SILENT: Duration = Duration::from_secs(5);
/// How often and how long a guest knocks.
const AGAIN: Duration = Duration::from_millis(250);
const KNOCKS: Duration = Duration::from_secs(8);
/// How long somebody who has to go may still get what was said before.
const LINGER: Duration = Duration::from_secs(2);
/// More than ever sit at a table; the others hear why from there.
const PEERS: usize = 16;
/// Guests have only short things to say.
const FROM_GUEST: usize = 256 << 10;
/// Packets read in one go: a flood shall not stop the game.
const READS: usize = 4096;

/// Opens the door. [`Why::Address`]: somebody else has the port, perhaps another game on this machine.
pub fn open(port: u16) -> Result<Box<dyn Link>, Why> {
    let v4 = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|_| Why::Address)?;
    // The newer kind of address as well, where the system lets both have the same port.
    let port = v4.local_addr().map_or(port, |a| a.port());
    let sockets: Vec<UdpSocket> = [Some(v4), UdpSocket::bind((Ipv6Addr::UNSPECIFIED, port)).ok()].into_iter().flatten().collect();
    if sockets.iter().any(|s| s.set_nonblocking(true).is_err()) {
        return Err(Why::Address);
    }
    Ok(Box::new(Door { sockets, secret: RandomState::new(), peers: BTreeMap::new(), next: 1, traffic: Traffic::default(), now: Duration::ZERO }))
}

/// Goes to a door: `name`, `name:port`, `1.2.3.4`, `[::1]:47810`. Looking up a name takes its time and is done meanwhile.
pub fn join(address: &str) -> Result<Box<dyn Link>, Why> {
    let address = with_port(address.trim()).ok_or(Why::Address)?;
    let (tell, found) = mpsc::channel();
    std::thread::spawn(move || {
        let all: Vec<SocketAddr> = address.to_socket_addrs().map(Iterator::collect).unwrap_or_default();
        let _ = tell.send(all.iter().find(|a| a.is_ipv4()).or(all.first()).copied());
    });
    let salt = RandomState::new().hash_one(0u8);
    Ok(Box::new(Way { state: State::Looking(Mutex::new(found)), salt, began: None, traffic: Traffic::default(), now: Duration::ZERO }))
}

/// Adds our port when the address has none. `None` when it can't be one.
fn with_port(address: &str) -> Option<String> {
    let bad = |c: char| c.is_whitespace() || c.is_control() || c == '/';
    if address.is_empty() || address.len() > 260 || address.chars().any(bad) {
        return None;
    }
    if address.parse::<Ipv6Addr>().is_ok() {
        return Some(format!("[{address}]:{}", crate::PORT));
    }
    let has_port = match address.rsplit_once(':') {
        Some((_, port)) if !port.ends_with(']') => {
            port.parse::<u16>().ok().filter(|p| *p > 0)?;
            true
        }
        _ => false,
    };
    Some(if has_port { address.into() } else { format!("{address}:{}", crate::PORT) })
}

fn packet(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(PACKET + 5);
    out.extend(MARK);
    out.push(kind);
    parts.iter().for_each(|p| out.extend(*p));
    out
}
fn number(bytes: &[u8], at: usize) -> Option<u64> {
    bytes.get(at..at + 8)?.try_into().ok().map(u64::from_le_bytes)
}
fn put(socket: &UdpSocket, to: SocketAddr, bytes: &[u8], traffic: &mut Traffic) {
    // What can't be sent is as good as lost, and that is provided for.
    if socket.send_to(bytes, to).is_ok() {
        traffic.sent += bytes.len() as u64;
        traffic.packets_sent += 1;
    }
}
/// All packets that lie there.
fn take(socket: &UdpSocket, traffic: &mut Traffic, mut each: impl FnMut(&mut Traffic, SocketAddr, u8, &[u8])) {
    let mut buffer = [0; 2048];
    for _ in 0..READS {
        match socket.recv_from(&mut buffer) {
            Ok((n, from)) => {
                traffic.received += n as u64;
                traffic.packets_received += 1;
                if n > 4 && buffer[..4] == MARK {
                    each(traffic, from, buffer[4], &buffer[5..n]);
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => break,
            // Windows tells here that an earlier packet found nobody; that says nothing about the others.
            Err(_) => {}
        }
    }
}

// ---- the host --------------------------------------------------------------------------------------------------------------------

struct Door {
    sockets: Vec<UdpSocket>,
    secret: RandomState,
    peers: BTreeMap<Peer, Other>,
    next: u32,
    traffic: Traffic,
    now: Duration,
}
struct Other {
    at: SocketAddr,
    socket: usize,
    token: u64,
    pipe: Pipe,
    /// Has to go; until then it may still hear what was said.
    leaves: Option<Duration>,
}
impl Door {
    fn say(&mut self, nr: usize, to: SocketAddr, bytes: &[u8]) {
        if let Some(socket) = self.sockets.get(nr) {
            put(socket, to, bytes, &mut self.traffic);
        }
    }
}
impl Link for Door {
    fn pump(&mut self, now: Duration) -> Vec<News> {
        self.now = now;
        let mut news = Vec::new();
        let Door { sockets, secret, peers, next, traffic, .. } = self;
        for (nr, socket) in sockets.iter().enumerate() {
            take(socket, traffic, |traffic, from, kind, bytes| {
                let who = peers.iter().find(|(_, o)| o.at == from).map(|(id, _)| *id);
                match kind {
                    KNOCK => {
                        let (Some(salt), Some(token)) = (number(bytes, 0), number(bytes, 8)) else { return };
                        // The answer is not longer than the question, so nobody gains by asking in another's name.
                        let right = secret.hash_one((from, salt));
                        if token != right {
                            put(socket, from, &packet(ANSWER, &[&salt.to_le_bytes(), &right.to_le_bytes()]), traffic);
                            return;
                        }
                        if let Some(id) = who {
                            if peers.get(&id).is_some_and(|o| o.token == token) {
                                return;
                            }
                            // The same address begins anew: the program was started again.
                            if peers.remove(&id).is_some_and(|o| o.leaves.is_none()) {
                                news.push(News::Gone(id, "came anew".into()));
                            }
                        }
                        if peers.len() < PEERS {
                            let id = Peer(*next);
                            *next = next.wrapping_add(1);
                            peers.insert(id, Other { at: from, socket: nr, token, pipe: Pipe::new(token, now, FROM_GUEST), leaves: None });
                            news.push(News::Came(id));
                        }
                    }
                    DATA => {
                        let Some((id, other)) = who.and_then(|id| Some((id, peers.get_mut(&id)?))) else { return };
                        match other.pipe.hear(now, bytes) {
                            Heard::Fine(all) if other.leaves.is_none() => news.extend(all.into_iter().map(|b| News::Bytes(id, b))),
                            Heard::Wrong => {
                                peers.remove(&id);
                                news.push(News::Gone(id, "makes no sense".into()));
                            }
                            _ => {}
                        }
                    }
                    BYE => {
                        let gone = who.filter(|id| peers.get(id).is_some_and(|o| number(bytes, 0) == Some(o.token)));
                        if let Some(id) = gone
                            && peers.remove(&id).is_some_and(|o| o.leaves.is_none())
                        {
                            news.push(News::Gone(id, "left".into()));
                        }
                    }
                    _ => {}
                }
            });
        }
        let mut say = Vec::new();
        peers.retain(|id, other| {
            let done = other.leaves.is_some_and(|until| now >= until || other.pipe.empty());
            if done || now.saturating_sub(other.pipe.heard) > SILENT {
                if other.leaves.is_none() {
                    news.push(News::Gone(*id, "silent".into()));
                }
                say.push((other.socket, other.at, packet(BYE, &[&other.token.to_le_bytes()])));
                return false;
            }
            say.extend(other.pipe.due(now).into_iter().map(|p| (other.socket, other.at, packet(DATA, &[&p]))));
            true
        });
        for (nr, to, bytes) in say {
            self.say(nr, to, &bytes);
        }
        news
    }
    fn send(&mut self, to: Peer, how: How, bytes: &[u8]) {
        let Some(other) = self.peers.get_mut(&to).filter(|o| o.leaves.is_none()) else { return };
        if let Some(p) = other.pipe.send(self.now, how, bytes) {
            let (nr, at) = (other.socket, other.at);
            self.say(nr, at, &packet(DATA, &[&p]));
        }
    }
    fn close(&mut self, peer: Peer) {
        if let Some(other) = self.peers.get_mut(&peer) {
            other.leaves.get_or_insert(self.now + LINGER);
        }
    }
    fn ping(&self, peer: Peer) -> Option<Duration> {
        self.peers.get(&peer)?.pipe.ping()
    }
    fn traffic(&self) -> Traffic {
        self.traffic
    }
}
impl Drop for Door {
    fn drop(&mut self) {
        let all: Vec<_> = self.peers.values().map(|o| (o.socket, o.at, packet(BYE, &[&o.token.to_le_bytes()]))).collect();
        // Twice, because nobody asks again.
        for (nr, to, bytes) in all.iter().chain(&all) {
            self.say(*nr, *to, bytes);
        }
    }
}

// ---- a guest ---------------------------------------------------------------------------------------------------------------------

const HOST: Peer = Peer(0);

struct Way {
    state: State,
    salt: u64,
    began: Option<Duration>,
    traffic: Traffic,
    now: Duration,
}
enum State {
    Looking(Mutex<mpsc::Receiver<Option<SocketAddr>>>),
    /// The number the host gave, 0 at first, and when I knocked last.
    Knocking { socket: UdpSocket, to: SocketAddr, token: u64, last: Option<Duration> },
    /// `until`: I am leaving.
    Open { socket: UdpSocket, to: SocketAddr, token: u64, pipe: Box<Pipe>, until: Option<Duration> },
    Closed,
}
impl Way {
    fn gone(&mut self, why: &str) -> Vec<News> {
        self.state = State::Closed;
        vec![News::Gone(HOST, why.into())]
    }
}
impl Link for Way {
    fn pump(&mut self, now: Duration) -> Vec<News> {
        self.now = now;
        let began = *self.began.get_or_insert(now);
        let traffic = &mut self.traffic;
        match &mut self.state {
            State::Closed => Vec::new(),
            State::Looking(found) => {
                let answer = found.get_mut().map_or(Err(mpsc::TryRecvError::Disconnected), |f| f.try_recv());
                let to = match answer {
                    Ok(Some(to)) => to,
                    Err(mpsc::TryRecvError::Empty) if now.saturating_sub(began) < KNOCKS => return Vec::new(),
                    _ => return self.gone("no such address"),
                };
                let own: SocketAddr = if to.is_ipv4() { (Ipv4Addr::UNSPECIFIED, 0).into() } else { (Ipv6Addr::UNSPECIFIED, 0).into() };
                match UdpSocket::bind(own).and_then(|s| s.set_nonblocking(true).map(|()| s)) {
                    Ok(socket) => self.state = State::Knocking { socket, to, token: 0, last: None },
                    Err(_) => return self.gone("no way out"),
                }
                self.began = Some(now);
                Vec::new()
            }
            State::Knocking { socket, to, token, last } => {
                let (to, salt) = (*to, self.salt);
                let (mut open, mut news) = (None::<Pipe>, Vec::new());
                take(socket, traffic, |_, from, kind, bytes| match kind {
                    ANSWER if from == to && number(bytes, 0) == Some(salt) => {
                        if let Some(new) = number(bytes, 8).filter(|t| t != token) {
                            (*token, *last) = (new, None);
                        }
                    }
                    // The first real packet: I am in.
                    DATA if from == to && *token != 0 => {
                        let pipe = open.get_or_insert_with(|| Pipe::new(*token, now, LONGEST));
                        if let Heard::Fine(all) = pipe.hear(now, bytes) {
                            if news.is_empty() {
                                news.push(News::Came(HOST));
                            }
                            news.extend(all.into_iter().map(|b| News::Bytes(HOST, b)));
                        }
                    }
                    _ => {}
                });
                if !news.is_empty()
                    && let Some(pipe) = open
                {
                    let token = *token;
                    if let State::Knocking { socket, .. } = std::mem::replace(&mut self.state, State::Closed) {
                        self.state = State::Open { socket, to, token, pipe: Box::new(pipe), until: None };
                    }
                    return news;
                }
                if now.saturating_sub(began) > KNOCKS {
                    return self.gone("nobody answered");
                }
                if last.is_none_or(|t| now.saturating_sub(t) >= AGAIN) {
                    *last = Some(now);
                    put(socket, to, &packet(KNOCK, &[&salt.to_le_bytes(), &token.to_le_bytes()]), traffic);
                }
                Vec::new()
            }
            State::Open { socket, to, token, pipe, until } => {
                let (to, mut news, mut end) = (*to, Vec::new(), None);
                take(socket, traffic, |_, from, kind, bytes| match kind {
                    DATA if from == to => match pipe.hear(now, bytes) {
                        Heard::Fine(all) => news.extend(all.into_iter().map(|b| News::Bytes(HOST, b))),
                        Heard::Wrong => end = Some("makes no sense"),
                        Heard::Nothing => {}
                    },
                    BYE if from == to && number(bytes, 0) == Some(*token) => end = Some("closed"),
                    _ => {}
                });
                if now.saturating_sub(pipe.heard) > SILENT {
                    end = Some("silent");
                }
                let left = until.is_some_and(|t| now >= t || pipe.empty());
                if left || end.is_some() {
                    put(socket, to, &packet(BYE, &[&token.to_le_bytes()]), traffic);
                    let told = self.gone(end.unwrap_or("left"));
                    news.extend(told);
                    return news;
                }
                for p in pipe.due(now) {
                    put(socket, to, &packet(DATA, &[&p]), traffic);
                }
                news
            }
        }
    }
    fn send(&mut self, _to: Peer, how: How, bytes: &[u8]) {
        if let State::Open { socket, to, pipe, until: None, .. } = &mut self.state
            && let Some(p) = pipe.send(self.now, how, bytes)
        {
            put(socket, *to, &packet(DATA, &[&p]), &mut self.traffic);
        }
    }
    fn close(&mut self, _peer: Peer) {
        match &mut self.state {
            State::Open { until, .. } => _ = until.get_or_insert(self.now + LINGER),
            _ => self.state = State::Closed,
        }
    }
    fn ping(&self, _peer: Peer) -> Option<Duration> {
        if let State::Open { pipe, .. } = &self.state { pipe.ping() } else { None }
    }
    fn traffic(&self) -> Traffic {
        self.traffic
    }
}
impl Drop for Way {
    fn drop(&mut self) {
        if let State::Open { socket, to, token, .. } = &self.state {
            let bye = packet(BYE, &[&token.to_le_bytes()]);
            put(socket, *to, &bye, &mut self.traffic);
            put(socket, *to, &bye, &mut self.traffic);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// A door on a port the system chooses, and its number.
    fn door() -> (Box<dyn Link>, u16) {
        let port = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        (open(port).unwrap(), port)
    }
    /// Pumps both until something is as wanted, five seconds at most.
    fn until(from: Instant, links: &mut [&mut Box<dyn Link>], mut each: impl FnMut(usize, News) -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end {
            for (nr, link) in links.iter_mut().enumerate() {
                for news in link.pump(from.elapsed()) {
                    if each(nr, news) {
                        return true;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    #[test]
    fn a_guest_comes_talks_and_leaves() {
        let from = Instant::now();
        let (mut host, port) = door();
        assert!(matches!(open(port), Err(Why::Address)), "the port is taken");
        let mut guest = join(&format!("127.0.0.1:{port}")).unwrap();
        let mut who = None;
        let mut inside = false;
        assert!(until(from, &mut [&mut host, &mut guest], |nr, news| {
            match news {
                News::Came(p) if nr == 0 => who = Some(p),
                News::Came(_) => inside = true,
                _ => {}
            }
            who.is_some() && inside
        }));
        let who = who.unwrap();
        let world: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 253) as u8).collect();
        host.send(who, How::Sure, &world);
        host.send(who, How::Sure, b"after");
        guest.send(HOST, How::Loose, b"hello");
        let mut got = Vec::new();
        assert!(until(from, &mut [&mut host, &mut guest], |nr, news| {
            if let News::Bytes(_, b) = news {
                got.push((nr, b));
            }
            got.len() == 3
        }));
        assert!(got.contains(&(0, b"hello".to_vec())));
        let to_guest: Vec<_> = got.into_iter().filter(|g| g.0 == 1).map(|g| g.1).collect();
        assert!(to_guest == [world, b"after".to_vec()]);
        assert!(host.ping(who).is_some_and(|p| p < Duration::from_millis(500)));
        // Shown out: the last words arrive first.
        host.send(who, How::Sure, b"because");
        host.close(who);
        let mut last = Vec::new();
        assert!(until(from, &mut [&mut host, &mut guest], |nr, news| {
            if nr == 1 {
                last.push(news);
            }
            matches!(last.last(), Some(News::Gone(..)))
        }));
        assert_eq!(last[0], News::Bytes(HOST, b"because".to_vec()));
    }

    #[test]
    fn a_dropped_guest_is_gone_at_once_and_a_new_one_is_another() {
        let from = Instant::now();
        let (mut host, port) = door();
        let mut seen = Vec::new();
        for _ in 0..2 {
            let mut guest = join(&format!("localhost:{port}")).unwrap();
            assert!(until(from, &mut [&mut host, &mut guest], |nr, news| {
                if let News::Came(p) = news {
                    if nr == 1 {
                        return true;
                    }
                    seen.push(p);
                }
                false
            }));
            drop(guest);
            assert!(until(from, &mut [&mut host], |_, news| matches!(news, News::Gone(..))));
        }
        assert!(seen.len() == 2 && seen[0] != seen[1], "{seen:?}");
    }

    #[test]
    fn strangers_do_no_harm() {
        let from = Instant::now();
        let (mut host, port) = door();
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_nonblocking(true).unwrap();
        let mut dice = 1u64;
        for n in 0..3000usize {
            dice = dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mut bytes: Vec<u8> = (0..n % 90).map(|i| (dice >> (i % 57)) as u8).collect();
            if n % 3 > 0 {
                bytes.splice(0..0, [MARK[0], MARK[1], MARK[2], MARK[3], (n % 6) as u8]);
            }
            let _ = socket.send_to(&bytes, ("127.0.0.1", port));
            if n % 100 == 0 {
                assert_eq!(host.pump(from.elapsed()), vec![]);
            }
        }
        assert_eq!(host.pump(from.elapsed()), vec![]);
        assert!(host.traffic().sent <= host.traffic().received, "answers are never longer than questions");
    }

    #[test]
    fn addresses() {
        let port = crate::PORT;
        for (given, wanted) in [
            ("dungeon.example", Some(format!("dungeon.example:{port}"))),
            ("10.0.0.5:5000", Some("10.0.0.5:5000".into())),
            ("10.0.0.5", Some(format!("10.0.0.5:{port}"))),
            ("::1", Some(format!("[::1]:{port}"))),
            ("[::1]", Some(format!("[::1]:{port}"))),
            ("[::1]:80", Some("[::1]:80".into())),
            ("", None),
            ("host:", None),
            ("host:70000", None),
            ("a b", None),
            ("http://x", None),
        ] {
            assert_eq!(with_port(given), wanted, "{given}");
        }
    }
}
