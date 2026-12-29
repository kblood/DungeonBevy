//! The host's turns: when one is due, what goes into its bundle, and who gets the bundles or the whole world. Owner: lane `line`.

use crate::{
    TURN,
    host::{AGAIN, Host, TICK},
    link::*,
    pack, prints,
    table::Frame,
    words::*,
};
use std::time::Duration;
use ug_contract::{Command, Event, HZ, Keeper, Order, Rules, World};

/// Turns of 60 s at normal speed.
const HISTORY: u32 = 600;
/// Orders of one person in one bundle.
const ORDERS: usize = 200;
/// Packets of bundles at once for somebody who is far behind.
const WINDOW: usize = 4;
/// Prints kept for comparing.
const PRINTS: usize = 300;
/// So long the host still goes at half speed for somebody before it stands still.
const HALF: Duration = Duration::from_secs(2);
/// Between two worlds for somebody who cannot read them.
const RETRY: Duration = Duration::from_secs(1);
/// So long after the end a guest that has run that far may take to say how its game ended.
const NO_END: Duration = Duration::from_secs(5);

impl Host {
    /// Runs what the clock says, closing bundles on the way. `true` when one was closed.
    pub(crate) fn run(
        &mut self,
        now: Duration,
        dt: Duration,
        world: &mut World,
        rules: &Rules,
        see: &mut dyn FnMut(&World, Option<&[Event]>),
        frame: &mut Frame,
    ) -> bool {
        let waited = self.peers.values().filter_map(|f| f.waited_since).min();
        // A turn that is closed is always finished: a world can be sent only between two turns.
        let standing = self.room.paused.is_some() || waited.is_some_and(|since| now.saturating_sub(since) >= HALF);
        let percent: u64 = match () {
            _ if standing => u64::from(!world.tick.is_multiple_of(TURN)) * 100,
            _ if waited.is_some() => 50,
            _ => 100,
        };
        self.clock += dt.as_micros() as u64 * u64::from(HZ) * u64::from(self.room.speed) / 100 * percent / 100;
        let mut closed = false;
        while self.clock >= TICK && world.over.is_none() {
            if world.tick.is_multiple_of(TURN) {
                if standing {
                    break;
                }
                self.close(world);
                closed = true;
            }
            self.clock -= TICK;
            prints::run_tick(world, rules, see, &mut frame.events);
            if let Some(print) = prints::due(world) {
                self.prints.push_back(print);
                if self.prints.len() > PRINTS {
                    self.prints.pop_front();
                }
            }
            if world.tick.is_multiple_of(TURN) || world.over.is_some() {
                self.send_worlds(now, world);
            }
        }
        self.clock = self.clock.min(TICK);
        if world.tick.is_multiple_of(TURN) || world.over.is_some() {
            self.send_worlds(now, world);
        }
        closed
    }

    /// Worlds that have been asked for, and games that have not ended alike.
    pub(crate) fn mend(&mut self, now: Duration, world: &World) {
        if world.over.is_none() {
            self.ending = None;
        } else if self.ending.is_none() {
            self.ending = Some((now, world.tick, ug_sim::print_of(world)));
        }
        let ending = self.ending;
        for far in self.peers.values_mut().filter(|f| f.seat.is_some() && f.needs_world.is_none()) {
            let rested = far.repaired.map(|at| now.saturating_sub(at));
            if far.lost && rested.is_none_or(|r| r >= RETRY) {
                (far.lost, far.repaired) = (false, Some(now));
                far.wants_world(false);
                continue;
            }
            if far.ended.is_some_and(|e| ending.is_some_and(|(_, tick, print)| (tick, print) == e)) {
                (far.ended, far.has_end) = (None, true);
            }
            let apart = match far.ended {
                // Its game has ended, and mine has not at that tick, or otherwise.
                Some((tick, _)) => world.tick >= tick,
                // Mine has, it has come as far and does not say so.
                None => !far.has_end && ending.is_some_and(|(since, tick, _)| far.tick >= tick && now.saturating_sub(since) >= NO_END),
            };
            if apart && rested.is_none_or(|r| r >= AGAIN) {
                (far.ended, far.repaired) = (None, Some(now));
                far.wants_world(true);
                self.stats.mended += 1;
            }
        }
    }

    /// The bundle of the turn that begins: what has come, in turns from seat to seat, as much as fits into a packet.
    fn close(&mut self, world: &mut World) {
        let turn = world.tick / TURN;
        let mut orders = std::mem::take(&mut self.house);
        let mut used: usize = orders.iter().map(pack::size).sum();
        let mut rows: Vec<(usize, (Keeper, u8), &mut Vec<Order>)> = Vec::new();
        if let Some(s) = self.room.seats.get(self.seat) {
            rows.push((self.seat, (s.keeper, s.person), &mut self.own));
        }
        for far in self.peers.values_mut() {
            let Some(seat) = far.seat else { continue };
            if let Some(s) = self.room.seats.get(seat) {
                rows.push((seat, (s.keeper, s.person), &mut far.pending));
            }
        }
        rows.sort_by_key(|r| r.0);
        let mut taken = vec![0; rows.len()];
        'full: for i in 0..ORDERS {
            let mut any = false;
            for (row, n) in rows.iter().zip(&mut taken) {
                let Some(order) = row.2.get(i) else { continue };
                let next = (row.1.0, row.1.1, *order);
                used += pack::size(&next);
                if used > pack::BUDGET {
                    break 'full;
                }
                orders.push(next);
                (*n, any) = (*n + 1, true);
            }
            if !any {
                break;
            }
        }
        for (row, n) in rows.into_iter().zip(taken) {
            row.2.drain(..n);
        }
        for &(by, person, order) in &orders {
            world.queue.push(Command { tick: world.tick + 1, by, person, order });
        }
        self.history.push_back(Bundle { turn, orders });
        while self.history.len() > (HISTORY * self.room.speed.max(100) / 100) as usize {
            self.history.pop_front();
        }
    }

    /// Between two turns: the world for those who wait for it.
    fn send_worlds(&mut self, now: Duration, world: &World) {
        if world.tick == 0 || self.peers.values().all(|f| f.needs_world.is_none()) {
            return;
        }
        let turn = (world.tick - 1) / TURN;
        self.tell_room();
        let waiting: Vec<Peer> = self.peers.iter().filter(|p| p.1.needs_world.is_some()).map(|p| *p.0).collect();
        for peer in waiting {
            // What it still lacks of the old world, so that it can be compared with the new one.
            self.send_bundles(now, peer);
            let Some(far) = self.peers.get_mut(&peer) else { continue };
            let Some(mend) = far.needs_world.take() else { continue };
            (far.confirmed, far.fetching, far.checked_from) = (turn + 1, Some(world.tick), world.tick + 1);
            (far.lost, far.ended, far.has_end) = (false, None, world.over.is_some());
            for word in pack::world_words(world, self.game, turn, mend) {
                self.link.send(peer, How::Sure, &word.write());
            }
            self.stats.worlds += 1;
        }
    }

    /// The bundles a guest has not confirmed, also none: it says that the host is there.
    pub(crate) fn send_bundles(&mut self, now: Duration, peer: Peer) {
        let hand = self.peers.get(&peer).and_then(|f| self.hand_beside(f.seat?));
        let Some(far) = self.peers.get_mut(&peer) else { return };
        far.sent = now;
        let first = self.history.front().map_or(u32::MAX, |b| b.turn);
        let mut from = if far.confirmed == u32::MAX { self.history.len() } else { far.confirmed.saturating_sub(first) as usize };
        for _ in 0..WINDOW {
            let rest = self.history.iter().skip(from);
            // A bundle is never longer than a packet, so one always goes.
            let n = pack::fitting(rest.clone()).max(usize::from(rest.len() > 0));
            let bundles: Vec<Bundle> = rest.take(n).cloned().collect();
            let word = Word::Bundles(Bundles { game: self.game, bundles, next_order: far.next_order, hand });
            self.link.send(peer, How::Loose, &word.write());
            from += n;
            if from >= self.history.len() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hub, host::Far};

    #[test]
    fn whoever_is_waited_for_the_host_stands_between_two_turns() {
        let rules = ug_rules::rules();
        let (_hub, link) = Hub::open(1);
        let mut host = Host::new(link, "test", Room::new("duel", 1, "host"), None);
        let mut world = ug_level::start_company(&host.room.setup(), &rules);
        (host.room.playing, host.room.speed) = (true, 300);
        let mut far = Far::new(Duration::ZERO);
        far.waited_since = Some(Duration::ZERO);
        host.peers.insert(Peer(1), far);
        let (mut frame, mut see) = (Frame::default(), |_: &World, _: Option<&[Event]>| {});
        // One tick into a turn, and then long enough to stand, with frames that bring three.
        host.clock = TICK;
        host.run(Duration::ZERO, Duration::ZERO, &mut world, &rules, &mut see, &mut frame);
        assert_eq!(world.tick, 1);
        for i in 0..20 {
            let dt = Duration::from_millis(50);
            host.run(HALF + dt * i, dt, &mut world, &rules, &mut see, &mut frame);
        }
        assert_eq!(world.tick, TURN);
    }
}
