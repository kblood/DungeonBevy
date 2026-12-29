//! Links within one program, with whatever weather a test wants. Owner: lane `line`.

use crate::link::*;
use std::time::Duration;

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
pub struct Hub {}
impl Hub {
    /// The door and the link behind it. The seed makes the weather the same each time.
    pub fn open(_seed: u64) -> (Hub, Box<dyn Link>) {
        (Hub {}, Box::new(Nothing))
    }
    /// A new guest's link.
    pub fn join(&self, _weather: Weather) -> Box<dyn Link> {
        Box::new(Nothing)
    }
}
struct Nothing;
impl Link for Nothing {
    fn pump(&mut self, _now: Duration) -> Vec<News> {
        Vec::new()
    }
    fn send(&mut self, _to: Peer, _how: How, _bytes: &[u8]) {}
    fn close(&mut self, _peer: Peer) {}
    fn ping(&self, _peer: Peer) -> Option<Duration> {
        None
    }
    fn traffic(&self) -> Traffic {
        Traffic::default()
    }
}
