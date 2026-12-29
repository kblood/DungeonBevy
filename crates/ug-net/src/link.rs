//! What carries the words. The rest of the crate knows only this.

use std::time::Duration;

/// Somebody at the other end. For a guest there is only the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Peer(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Arrives, once, and in the order of sending; any size up to 16 MiB. Something lost costs time.
    Sure,
    /// Now or never, perhaps twice, perhaps in another order. At most [`LOOSE`] bytes. For what is said again anyway.
    Loose,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// The way to somebody is open. The first news of a peer.
    Came(Peer),
    Bytes(Peer, Vec<u8>),
    /// Closed, or silent for too long. The last news of a peer; whoever comes back is a new one. The text is for the log.
    Gone(Peer, String),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    pub sent: u64,
    pub received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
}
pub trait Link: Send + Sync {
    /// Lets the link work and hands over what has happened since. `now` is the time since the program began; it never goes back.
    fn pump(&mut self, now: Duration) -> Vec<News>;
    /// To somebody who is gone: nothing happens.
    fn send(&mut self, to: Peer, how: How, bytes: &[u8]);
    /// Shows somebody out, after what was sent [`How::Sure`] before.
    fn close(&mut self, peer: Peer);
    /// There and back, when it is known.
    fn ping(&self, peer: Peer) -> Option<Duration>;
    fn traffic(&self) -> Traffic;
}
/// Bytes that surely fit into one packet.
pub const LOOSE: usize = 1100;
