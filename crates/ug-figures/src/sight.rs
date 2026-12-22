//! Which tiles my side sees at this moment. No engine.

use std::collections::VecDeque;
use ug_contract::{Driver, Keeper, Rules, Tile, World};

/// How far the light of claimed land and of a creature carries, in tiles along open ground.
const LAND: u8 = 4;

/// One truth for each cell of the map.
#[derive(Default)]
pub struct Sight {
    left: Vec<u8>,
    queue: VecDeque<Tile>,
}
impl Sight {
    pub fn sees(&self, w: &World, t: Tile) -> bool {
        t.x < w.map.w && t.y < w.map.h && self.left.get(nr(w, t)).is_some_and(|l| *l > 0)
    }
    /// Spreads over open ground from my land and my creatures; so nobody is seen through a wall.
    pub fn look(&mut self, w: &World, rules: &Rules, me: Keeper) {
        self.left.clear();
        self.left.resize(w.map.cells.len(), 0);
        self.queue.clear();
        for (i, cell) in w.map.cells.iter().enumerate() {
            if cell.owner == me && cell.ground.open() {
                self.left[i] = LAND;
                self.queue.push_back(w.map.tile(i));
            }
        }
        for (_, c) in w.creatures.iter() {
            let t = c.tile();
            if c.keeper == me && c.driver != Driver::Captive && t.x < w.map.w && t.y < w.map.h {
                let far = rules.kinds.get(usize::from(c.kind.0)).map_or(4, |k| k.sight).max(2);
                let i = nr(w, t);
                if self.left[i] < far {
                    self.left[i] = far;
                    self.queue.push_back(t);
                }
            }
        }
        while let Some(t) = self.queue.pop_front() {
            let left = self.left[nr(w, t)];
            if left <= 1 {
                continue;
            }
            for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
                let (x, y) = (i32::from(t.x) + dx, i32::from(t.y) + dy);
                let Some(n) = w.map.at(x, y) else { continue };
                let i = nr(w, n);
                let cell = &w.map.cells[i];
                if self.left[i] < left - 1 && cell.ground.open() {
                    self.left[i] = left - 1;
                    self.queue.push_back(n);
                }
            }
        }
    }
}
fn nr(w: &World, t: Tile) -> usize {
    usize::from(t.y) * usize::from(w.map.w) + usize::from(t.x)
}
