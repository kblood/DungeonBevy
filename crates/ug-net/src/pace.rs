//! How fast a guest plays: a small reserve of bundles, more of it when they arrive unevenly.

use crate::TURN;
use std::time::Duration;

/// Turns kept in hand.
const LEAST: u64 = 1;
const MOST: u64 = 6;

#[derive(Default)]
pub(crate) struct Pace {
    /// How late the latest bundles were, in microseconds; forgets slowly.
    uneven: u64,
    /// When bundles came last, and how far they reached then.
    last: Option<(Duration, u32)>,
    /// Ticks in hand, in thousandths, smoothed.
    level: i64,
}
impl Pace {
    /// Time stood still or the world is another one: what was measured says nothing.
    pub(crate) fn rest(&mut self) {
        self.last = None;
    }
    /// The bundles now reach up to the turn `end`; a turn should come every `period`.
    pub(crate) fn heard(&mut self, now: Duration, end: u32, period: Duration) {
        match self.last {
            Some((_, was)) if end <= was => return,
            Some((at, was)) => {
                let late = (now.saturating_sub(at)).saturating_sub(period * (end - was));
                // More than the largest reserve is of no use, and would take minutes to be forgotten.
                self.uneven = self.uneven.max(late.as_micros() as u64).min(MOST * period.as_micros() as u64);
            }
            None => {}
        }
        self.last = Some((now, end));
    }
    /// How fast to play, in hundredths, with so many ticks in hand.
    pub(crate) fn percent(&mut self, in_hand: u32, dt: Duration, period: Duration) -> u64 {
        let (dt, period) = (dt.as_micros() as u64, period.as_micros().max(1) as u64);
        self.uneven = self.uneven.saturating_sub(dt / 8);
        let reserve = (LEAST + (self.uneven + period / 2) / period).min(MOST);
        let weight = (dt / 1000).min(500) as i64;
        self.level += (i64::from(in_hand) * 1000 - self.level) * weight / 500;
        let wanted = (reserve * u64::from(TURN) * 1000 + 1000) as i64;
        (100 + (self.level - wanted) * 5 / 1000).clamp(80, 130) as u64
    }
    /// What catching up should leave: the reserve, in ticks.
    pub(crate) fn wanted(&self, period: Duration) -> u32 {
        let period = period.as_micros().max(1) as u64;
        ((LEAST + (self.uneven + period / 2) / period).min(MOST) as u32 + 1) * TURN
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_standstill_is_soon_forgotten() {
        let period = Duration::from_millis(100);
        let mut pace = Pace::default();
        pace.heard(Duration::ZERO, 1, period);
        pace.heard(Duration::from_secs(18), 2, period);
        assert_eq!(pace.wanted(period), (MOST as u32 + 1) * TURN);
        for _ in 0..200 {
            pace.percent(2 * TURN, Duration::from_millis(33), period);
        }
        assert_eq!(pace.wanted(period), (LEAST as u32 + 1) * TURN);
    }
}
