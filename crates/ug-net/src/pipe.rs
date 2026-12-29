//! One way to somebody over packets that may be lost, doubled or late: what was sent [`How::Sure`] arrives whole and in order. Knows
//! neither sockets nor clocks, so that a test can lose packets as it likes.
//!
//! Messages are cut into chunks with running numbers. Every packet tells which chunks have come, and carries the chunks that are due.

use crate::link::{How, LOOSE};
use std::{
    collections::{BTreeMap, VecDeque},
    time::Duration,
};

/// The longest packet: goes through every tunnel without being cut.
pub(crate) const PACKET: usize = 1200;
const CHUNK: usize = 1024;
/// Token, next, count of the bits, stamp, echo, hold.
const HEAD: usize = 8 + 4 + 1 + 4 + 4 + 2;
/// Chunks under way at the same time: at first, at least and at most. As many bits a packet can confirm.
const FIRST: usize = 32;
const LEAST: usize = 8;
const MOST: usize = 256;
/// Somebody who has nothing to say says so.
const QUIET: Duration = Duration::from_millis(100);
/// The longest sure message.
pub(crate) const LONGEST: usize = 16 << 20;
const _: () = assert!(HEAD + MOST / 8 + 3 + LOOSE <= PACKET && HEAD + MOST / 8 + 7 + CHUNK <= PACKET);

struct Chunk {
    nr: u32,
    last: bool,
    bytes: Vec<u8>,
    /// When it was sent last, and whether it was sent more than once.
    sent: Option<Duration>,
    again: bool,
    /// It has come, but one before it has not.
    there: bool,
}
pub(crate) struct Pipe {
    token: u64,
    out: VecDeque<Chunk>,
    next_out: u32,
    window: usize,
    /// No second punishment for what was lost together.
    shrunk: Duration,

    /// The first chunk that has not come, and those behind it that have.
    next_in: u32,
    ahead: BTreeMap<u32, (bool, Vec<u8>)>,
    whole: Vec<u8>,
    /// Longer sure messages are not taken.
    most: usize,

    ping: Option<Duration>,
    /// The other's last stamp and when it came.
    stamp: Option<(u32, Duration)>,
    pub heard: Duration,
    said: Duration,
    owes: bool,
}
/// What a packet brought.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Heard {
    Fine(Vec<Vec<u8>>),
    /// Not for us, or damaged.
    Nothing,
    /// The other one breaks the rules.
    Wrong,
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2)?.try_into().ok().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)?.try_into().ok().map(u32::from_le_bytes)
    }
}
fn millis(t: Duration) -> u32 {
    t.as_millis() as u32
}

impl Pipe {
    pub fn new(token: u64, now: Duration, most: usize) -> Pipe {
        Pipe {
            token,
            out: VecDeque::new(),
            next_out: 0,
            window: FIRST,
            shrunk: now,
            next_in: 0,
            ahead: BTreeMap::new(),
            whole: Vec::new(),
            most,
            ping: None,
            stamp: None,
            heard: now,
            said: now,
            owes: true,
        }
    }
    pub fn ping(&self) -> Option<Duration> {
        self.ping
    }
    /// Nothing sure is under way any more.
    pub fn empty(&self) -> bool {
        self.out.is_empty()
    }
    /// How long to wait for a confirmation.
    fn patience(&self) -> Duration {
        self.ping.map_or(Duration::from_millis(300), |p| p * 3 / 2 + Duration::from_millis(50)).max(Duration::from_millis(100))
    }
    /// Loose words become a packet at once; sure ones wait for [`Pipe::due`].
    pub fn send(&mut self, now: Duration, how: How, bytes: &[u8]) -> Option<Vec<u8>> {
        match how {
            How::Loose if bytes.len() <= LOOSE => {
                let mut packet = self.head(now);
                packet.push(0);
                packet.extend((bytes.len() as u16).to_le_bytes());
                packet.extend(bytes);
                Some(packet)
            }
            How::Sure if bytes.len() <= LONGEST => {
                let count = bytes.len().div_ceil(CHUNK).max(1);
                for i in 0..count {
                    let part = &bytes[i * CHUNK..((i + 1) * CHUNK).min(bytes.len())];
                    let chunk = Chunk { nr: self.next_out, last: i + 1 == count, bytes: part.to_vec(), sent: None, again: false, there: false };
                    self.out.push_back(chunk);
                    self.next_out = self.next_out.wrapping_add(1);
                }
                None
            }
            _ => None,
        }
    }
    /// The beginning of every packet: what has come here, and the time for the ping.
    fn head(&mut self, now: Duration) -> Vec<u8> {
        let mut bits: Vec<u8> = Vec::new();
        for nr in self.ahead.keys() {
            let i = nr.wrapping_sub(self.next_in).wrapping_sub(1) as usize;
            if i < MOST {
                bits.resize(bits.len().max(i / 8 + 1), 0);
                bits[i / 8] |= 1 << (i % 8);
            }
        }
        let (echo, hold) = self.stamp.map_or((u32::MAX, 0), |(s, at)| (s, now.saturating_sub(at).as_millis().min(60_000) as u16));
        let mut packet = Vec::with_capacity(PACKET);
        packet.extend(self.token.to_le_bytes());
        packet.extend(self.next_in.to_le_bytes());
        packet.push(bits.len() as u8);
        packet.extend(&bits);
        packet.extend(millis(now).to_le_bytes());
        packet.extend(echo.to_le_bytes());
        packet.extend(hold.to_le_bytes());
        (self.said, self.owes) = (now, false);
        packet
    }
    /// Packets that have to go now: chunks for the first time or again, and at least one now and then.
    pub fn due(&mut self, now: Duration) -> Vec<Vec<u8>> {
        let patience = self.patience();
        // Three later ones have come: this one won't any more.
        let mut later = 0;
        let mut lost = Vec::new();
        for (i, c) in self.out.iter().enumerate().take(MOST).rev() {
            if c.there {
                later += 1;
            } else if let Some(sent) = c.sent {
                let age = now.saturating_sub(sent);
                let overtaken = later >= 3 && age > self.ping.unwrap_or(patience).max(Duration::from_millis(10));
                if age > patience || overtaken {
                    lost.push(i);
                }
            }
        }
        lost.reverse();
        if !lost.is_empty() && now.saturating_sub(self.shrunk) > patience {
            self.window = (self.window / 2).max(LEAST);
            self.shrunk = now;
        }
        let mut packets = Vec::new();
        let first_times: Vec<usize> = {
            let under_way = self.out.iter().take(MOST).filter(|c| c.sent.is_some() && !c.there).count();
            let free = self.window.saturating_sub(under_way);
            self.out.iter().enumerate().take(MOST).filter(|(_, c)| c.sent.is_none()).map(|(i, _)| i).take(free).collect()
        };
        for i in lost.into_iter().take(self.window).chain(first_times) {
            let mut packet = self.head(now);
            let c = &mut self.out[i];
            c.again = c.sent.is_some();
            c.sent = Some(now);
            packet.push(if c.last { 2 } else { 1 });
            packet.extend(c.nr.to_le_bytes());
            packet.extend((c.bytes.len() as u16).to_le_bytes());
            packet.extend(&c.bytes);
            packets.push(packet);
        }
        if packets.is_empty() && (self.owes || now.saturating_sub(self.said) >= QUIET) {
            packets.push(self.head(now));
        }
        packets
    }
    pub fn hear(&mut self, now: Duration, packet: &[u8]) -> Heard {
        self.read(now, packet).unwrap_or(Heard::Nothing)
    }
    fn read(&mut self, now: Duration, packet: &[u8]) -> Option<Heard> {
        let mut r = Reader(packet);
        if r.take(8)? != self.token.to_le_bytes() {
            return None;
        }
        let next = r.u32()?;
        let count = usize::from(r.u8()?);
        let bits = r.take(count)?;
        let (stamp, echo, hold) = (r.u32()?, r.u32()?, r.u16()?);
        // It is one of ours and whole up to here.
        self.heard = now;
        if self.stamp.is_none_or(|(s, _)| stamp.wrapping_sub(s) as i32 >= 0) {
            self.stamp = Some((stamp, now));
        }
        if echo != u32::MAX {
            let way = millis(now).wrapping_sub(echo).wrapping_sub(hold.into());
            if way < 60_000 {
                let way = Duration::from_millis(way.into());
                self.ping = Some(self.ping.map_or(way, |p| (p * 7 + way) / 8));
            }
        }
        self.confirm(next, bits);
        let mut whole = Vec::new();
        while !r.0.is_empty() {
            match r.u8()? {
                0 => {
                    let n = usize::from(r.u16()?);
                    whole.push(r.take(n)?.to_vec());
                }
                kind @ (1 | 2) => {
                    let nr = r.u32()?;
                    let n = usize::from(r.u16()?);
                    let bytes = r.take(n)?;
                    self.owes = true;
                    let far = nr.wrapping_sub(self.next_in);
                    if n > CHUNK || (far as i32 >= 0 && far as usize >= MOST) {
                        return Some(Heard::Wrong);
                    }
                    if far as i32 >= 0 {
                        self.ahead.insert(nr, (kind == 2, bytes.to_vec()));
                    }
                }
                _ => return Some(Heard::Wrong),
            }
        }
        while let Some((last, bytes)) = self.ahead.remove(&self.next_in) {
            self.next_in = self.next_in.wrapping_add(1);
            self.whole.extend(bytes);
            if self.whole.len() > self.most {
                return Some(Heard::Wrong);
            }
            if last {
                whole.push(std::mem::take(&mut self.whole));
            }
        }
        Some(Heard::Fine(whole))
    }
    fn confirm(&mut self, next: u32, bits: &[u8]) {
        let mut news = 0;
        while self.out.front().is_some_and(|c| c.sent.is_some() && next.wrapping_sub(c.nr) as i32 > 0) {
            news += usize::from(self.out.pop_front().is_some_and(|c| !c.there));
        }
        // An old packet speaks of an older beginning; its bits are right all the same.
        for (i, _) in (0..bits.len() * 8).enumerate().filter(|(i, _)| bits[i / 8] & (1 << (i % 8)) != 0) {
            let nr = next.wrapping_add(1 + i as u32);
            let Some(front) = self.out.front().map(|c| c.nr) else { break };
            let at = nr.wrapping_sub(front) as usize;
            if let Some(c) = self.out.get_mut(at).filter(|c| c.sent.is_some() && !c.there) {
                c.there = true;
                news += 1;
            }
        }
        self.window = (self.window + news).min(MOST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    /// Two pipes and a bad way between them; gives what arrived at `b` and after how many milliseconds all was there.
    fn carry(messages: &[Vec<u8>], loss: u64, delay: u32) -> (Vec<Vec<u8>>, u32) {
        let (mut a, mut b) = (Pipe::new(7, Duration::ZERO, LONGEST), Pipe::new(7, Duration::ZERO, LONGEST));
        let mut dice = 88172645463325252u64;
        let mut roll = || {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            dice
        };
        let mut air: BTreeMap<(u32, u32), (bool, Vec<u8>)> = BTreeMap::new();
        let (mut nr, mut got) = (0, Vec::new());
        for m in messages {
            assert!(a.send(Duration::ZERO, How::Sure, m).is_none());
        }
        for t in (0..120_000).step_by(16) {
            let now = MS * t;
            while let Some(first) = air.first_key_value().map(|(k, _)| *k).filter(|k| k.0 <= t) {
                let Some((to_b, packet)) = air.remove(&first) else { break };
                match if to_b { b.hear(now, &packet) } else { a.hear(now, &packet) } {
                    Heard::Fine(m) => got.extend(m),
                    other => panic!("{other:?}"),
                }
            }
            for (to_b, packet) in a.due(now).into_iter().map(|p| (true, p)).chain(b.due(now).into_iter().map(|p| (false, p))) {
                assert!(packet.len() <= PACKET);
                for _ in 0..1 + usize::from(roll() % 50 == 0) {
                    if roll() % 100 >= loss {
                        nr += 1;
                        air.insert((t + delay + (roll() % 20) as u32, nr), (to_b, packet.clone()));
                    }
                }
            }
            if got.len() == messages.len() && a.empty() {
                return (got, t);
            }
        }
        (got, u32::MAX)
    }

    #[test]
    fn all_arrives_whole_and_in_order() {
        let messages: Vec<Vec<u8>> = [0usize, 1, 1023, 1024, 1025, 400_000, 7].iter().map(|n| (0..*n).map(|i| (i * 31 % 251) as u8).collect()).collect();
        for (loss, delay) in [(0, 0), (2, 40), (10, 120), (40, 30)] {
            let (got, ms) = carry(&messages, loss, delay);
            assert!(got == messages, "{loss} % lost, {delay} ms: {} of {}", got.len(), messages.len());
            println!("400 kB with {loss} % lost and {delay} ms one way: {ms} ms");
            assert!(loss > 10 || ms < 15_000, "{ms} ms");
        }
    }

    #[test]
    fn rubbish_does_no_harm() {
        let mut p = Pipe::new(7, Duration::ZERO, 4096);
        let good = Pipe::new(7, Duration::ZERO, 4096).due(MS).remove(0);
        assert_eq!(p.hear(MS, &good), Heard::Fine(vec![]));
        for n in 0..good.len() {
            assert_eq!(p.hear(MS, &good[..n]), Heard::Nothing);
        }
        for i in 0..good.len() * 255 {
            let mut bad = good.clone();
            bad[i / 255] ^= (i % 255 + 1) as u8;
            bad.extend([1, 2, 3, i as u8, 5, 6, 0]);
            p.hear(MS, &bad);
        }
        let mut long = Pipe::new(7, Duration::ZERO, LONGEST);
        long.send(MS, How::Sure, &[1; 9000]);
        let mut fresh = Pipe::new(7, Duration::ZERO, 4096);
        assert!(long.due(MS).iter().any(|packet| fresh.hear(MS, packet) == Heard::Wrong), "longer than allowed");
    }
}
