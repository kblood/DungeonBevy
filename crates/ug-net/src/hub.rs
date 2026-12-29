//! Links within one program, with whatever weather a test wants. Owner: lane `line`.

use crate::link::*;
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

/// How bad the way is, for each direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weather {
    /// One way.
    pub delay: Duration,
    /// Up to so much more, by chance: packets overtake each other.
    pub jitter: Duration,
    /// 0 to 1: so many packets are lost. What was sent [`How::Sure`] comes later instead.
    pub loss: f32,
}
/// A host's door and the ways to it.
pub struct Hub {
    net: Arc<Mutex<Net>>,
}
/// The directions of a way.
const UP: usize = 0;
const DOWN: usize = 1;
/// What a lost sure packet costs, besides a round trip.
const AGAIN: Duration = Duration::from_millis(200);

#[derive(Default)]
struct Net {
    now: Duration,
    /// State of the dice.
    chance: u64,
    /// Counts packets, so that equal times keep the order of sending.
    sent: u64,
    ways: Vec<Way>,
    largest_loose: usize,
}
struct Way {
    weather: Weather,
    /// Silent without a goodbye.
    cut: bool,
    closed: bool,
    under_way: [Vec<Packet>; 2],
    /// When the last sure one of each direction arrives: none overtakes it.
    sure: [Duration; 2],
}
struct Packet {
    due: Duration,
    nr: u64,
    what: What,
}
enum What {
    Came,
    Bytes(Vec<u8>),
    Gone,
}
impl Net {
    fn roll(&mut self) -> u64 {
        // SplitMix64.
        self.chance = self.chance.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.chance;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn happens(&mut self, share: f32) -> bool {
        share > 0.0 && ((self.roll() % 1_000_000) as f32) < share * 1_000_000.0
    }
    /// When something sent now arrives, the weather being this.
    fn arrival(&mut self, weather: Weather) -> Duration {
        let jitter = self.roll() % (weather.jitter.as_micros() as u64 + 1);
        self.now + weather.delay + Duration::from_micros(jitter)
    }
    fn push(&mut self, way: usize, dir: usize, due: Duration, what: What) {
        self.sent += 1;
        let nr = self.sent;
        self.ways[way].under_way[dir].push(Packet { due, nr, what });
    }
    fn send(&mut self, way: usize, dir: usize, how: How, bytes: &[u8]) {
        let Some(w) = self.ways.get(way) else { return };
        if w.cut || w.closed {
            return;
        }
        let weather = w.weather;
        match how {
            How::Loose => {
                self.largest_loose = self.largest_loose.max(bytes.len());
                if bytes.len() > LOOSE || self.happens(weather.loss) {
                    return;
                }
                let due = self.arrival(weather);
                self.push(way, dir, due, What::Bytes(bytes.to_vec()));
                if self.happens(weather.loss / 2.0) {
                    let twice = self.arrival(weather) + Duration::from_millis(10);
                    self.push(way, dir, twice, What::Bytes(bytes.to_vec()));
                }
            }
            How::Sure => {
                let mut due = self.arrival(weather);
                for _ in 0..8 {
                    if !self.happens(weather.loss) {
                        break;
                    }
                    due += AGAIN + weather.delay * 2;
                }
                self.sure(way, dir, due, What::Bytes(bytes.to_vec()));
            }
        }
    }
    fn sure(&mut self, way: usize, dir: usize, due: Duration, what: What) {
        let due = due.max(self.ways[way].sure[dir]);
        self.ways[way].sure[dir] = due;
        self.push(way, dir, due, what);
    }
    /// The end at `dir`'s far side closes: the other one hears of it after what is on the way.
    fn close(&mut self, way: usize, dir: usize) {
        let Some(w) = self.ways.get_mut(way) else { return };
        if w.closed || w.cut {
            return;
        }
        w.closed = true;
        w.under_way[1 - dir].clear();
        let due = self.now + w.weather.delay;
        self.sure(way, dir, due, What::Gone);
    }
    /// What has arrived in one direction of one way.
    fn arrived(&mut self, way: usize, dir: usize) -> Vec<Packet> {
        let now = self.now;
        let Some(w) = self.ways.get_mut(way) else { return Vec::new() };
        let (due, later): (Vec<Packet>, Vec<Packet>) = std::mem::take(&mut w.under_way[dir]).into_iter().partition(|p| p.due <= now);
        w.under_way[dir] = later;
        if w.cut { Vec::new() } else { due }
    }
}
fn lock(net: &Mutex<Net>) -> MutexGuard<'_, Net> {
    net.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
impl Hub {
    /// The door and the link behind it. The seed makes the weather the same each time.
    pub fn open(seed: u64) -> (Hub, Box<dyn Link>) {
        let net = Arc::new(Mutex::new(Net { chance: seed, ..Net::default() }));
        (Hub { net: net.clone() }, Box::new(HostEnd { net, traffic: Traffic::default() }))
    }
    /// A new guest's link.
    pub fn join(&self, weather: Weather) -> Box<dyn Link> {
        let mut net = lock(&self.net);
        let way = net.ways.len();
        net.ways.push(Way { weather, cut: false, closed: false, under_way: Default::default(), sure: [Duration::ZERO; 2] });
        let (there, back) = (net.now + weather.delay, net.now + weather.delay * 2);
        net.sure(way, UP, there, What::Came);
        net.sure(way, DOWN, back, What::Came);
        Box::new(GuestEnd { net: self.net.clone(), way, traffic: Traffic::default() })
    }
    /// How many have joined: the number of the newest one, which [`Hub::cut`] and [`Hub::set`] take.
    pub fn joined(&self) -> u32 {
        lock(&self.net).ways.len() as u32
    }
    /// Silence without goodbye, for good.
    pub fn cut(&self, nr: u32) {
        if let Some(w) = lock(&self.net).ways.get_mut((nr as usize).wrapping_sub(1)) {
            w.cut = true;
        }
    }
    pub fn set(&self, nr: u32, weather: Weather) {
        if let Some(w) = lock(&self.net).ways.get_mut((nr as usize).wrapping_sub(1)) {
            w.weather = weather;
        }
    }
    /// The longest packet anybody has tried to send loose.
    pub fn largest_loose(&self) -> usize {
        lock(&self.net).largest_loose
    }
}

struct HostEnd {
    net: Arc<Mutex<Net>>,
    traffic: Traffic,
}
struct GuestEnd {
    net: Arc<Mutex<Net>>,
    way: usize,
    traffic: Traffic,
}
fn count_out(t: &mut Traffic, bytes: &[u8]) {
    t.sent += bytes.len() as u64;
    t.packets_sent += 1;
}
fn news(packets: Vec<(usize, Packet)>, t: &mut Traffic) -> Vec<News> {
    packets
        .into_iter()
        .map(|(peer, p)| {
            let peer = Peer(peer as u32);
            match p.what {
                What::Came => News::Came(peer),
                What::Bytes(b) => {
                    t.received += b.len() as u64;
                    t.packets_received += 1;
                    News::Bytes(peer, b)
                }
                What::Gone => News::Gone(peer, "closed".into()),
            }
        })
        .collect()
}
/// There and back.
fn round(net: &Mutex<Net>, way: usize) -> Option<Duration> {
    lock(net).ways.get(way).map(|w| w.weather.delay * 2 + w.weather.jitter)
}
impl Link for HostEnd {
    fn pump(&mut self, now: Duration) -> Vec<News> {
        let mut net = lock(&self.net);
        net.now = net.now.max(now);
        let mut all = Vec::new();
        for way in 0..net.ways.len() {
            all.extend(net.arrived(way, UP).into_iter().map(|p| (way + 1, p)));
        }
        all.sort_by_key(|(_, p)| (p.due, p.nr));
        news(all, &mut self.traffic)
    }
    fn send(&mut self, to: Peer, how: How, bytes: &[u8]) {
        count_out(&mut self.traffic, bytes);
        lock(&self.net).send((to.0 as usize).wrapping_sub(1), DOWN, how, bytes);
    }
    fn close(&mut self, peer: Peer) {
        lock(&self.net).close((peer.0 as usize).wrapping_sub(1), DOWN);
    }
    fn ping(&self, peer: Peer) -> Option<Duration> {
        round(&self.net, (peer.0 as usize).wrapping_sub(1))
    }
    fn traffic(&self) -> Traffic {
        self.traffic
    }
}
impl Link for GuestEnd {
    fn pump(&mut self, now: Duration) -> Vec<News> {
        let mut net = lock(&self.net);
        net.now = net.now.max(now);
        let mut all: Vec<(usize, Packet)> = net.arrived(self.way, DOWN).into_iter().map(|p| (0, p)).collect();
        all.sort_by_key(|(_, p)| (p.due, p.nr));
        news(all, &mut self.traffic)
    }
    fn send(&mut self, _to: Peer, how: How, bytes: &[u8]) {
        count_out(&mut self.traffic, bytes);
        lock(&self.net).send(self.way, UP, how, bytes);
    }
    fn close(&mut self, _peer: Peer) {
        lock(&self.net).close(self.way, UP);
    }
    fn ping(&self, _peer: Peer) -> Option<Duration> {
        round(&self.net, self.way)
    }
    fn traffic(&self) -> Traffic {
        self.traffic
    }
}
