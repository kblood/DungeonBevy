//! Room between figures in the picture. In the rules those who strike stay where they are, and so a fight ends up in one heap;
//! here everybody is drawn a little to the side, so that each can be told from the next. Nobody is moved in the simulation.

use bevy::prelude::*;
use ug_contract::{Act, Creature, Driver, Latch, World};

/// Nobody is drawn farther from where it is, in metres.
const MOST: f32 = 0.75;
/// The broad ones need more: so far that they stop sharing one body, but their blows still land.
const MOST_BROAD: f32 = 0.9;
const BROAD: f32 = 0.75;
/// Who digs has to reach his block, and who stands guard his post.
const AT_WORK: f32 = 0.35;
const ON_GUARD: f32 = 0.5;
/// Metres of a figure that stay out of walls.
const SHOULDER: f32 = 0.4;

/// Where everybody was drawn in the frame before.
#[derive(Default)]
pub struct Elbows {
    crowd: Vec<(u32, Vec2, f32, bool)>,
    next: Vec<(u32, Vec2, f32, bool)>,
}
/// Floor on which anybody may stand.
pub fn open(w: &World, x: f32, z: f32) -> bool {
    let t = w.map.at((x / ug_view::TILE).floor() as i32, (z / ug_view::TILE).floor() as i32);
    t.is_some_and(|t| w.map[t].ground.open() && w.map[t].latch == Latch::None)
}
/// There is a wall `way` from `at`: as near to it as shoulders allow, but never a jump away from it.
fn short_of_wall(at: f32, way: f32, before: f32) -> f32 {
    let side = way.signum();
    let tile = ((at + way + SHOULDER * side) / ug_view::TILE).floor();
    let edge = (if side > 0.0 { tile } else { tile + 1.0 }) * ug_view::TILE;
    let room = ((edge - at) * side - SHOULDER).max(0.0);
    side * way.abs().min(room.max(before * side))
}
impl Elbows {
    /// How far one makes room, `r` metres wide to each side; 0: who sleeps or sits at something is exactly where its place is.
    pub fn gives(who: &Creature, r: f32) -> f32 {
        if who.captive.is_some() || matches!(who.driver, Driver::Hand | Driver::Player | Driver::Down | Driver::Captive) {
            return 0.0;
        }
        match who.act {
            Act::Dig | Act::Mine | Act::Fortify => AT_WORK,
            Act::Guard if who.spot.is_some() => ON_GUARD,
            Act::Stand | Act::Go | Act::Guard | Act::Cheer | Act::Attack(_) if who.spot.is_none() => {
                if r > BROAD { MOST_BROAD } else { MOST }
            }
            _ => 0.0,
        }
    }
    pub fn turn(&mut self) {
        std::mem::swap(&mut self.crowd, &mut self.next);
        self.next.clear();
    }
    pub fn stands(&mut self, id: u32, at: Vec3, r: f32, gives: bool) {
        self.next.push((id, Vec2::new(at.x, at.z), r, gives));
    }
    /// The new way aside of one that is at `there`, `r` metres wide to each side, at most `most`. `open`: whether there is floor.
    #[allow(clippy::too_many_arguments)]
    pub fn aside(&self, open: impl Fn(f32, f32) -> bool, id: u32, there: Vec3, was: Vec2, r: f32, most: f32, dt: f32) -> Vec2 {
        let at = Vec2::new(there.x, there.z) + was;
        let mut push = Vec2::ZERO;
        for (other, p, wide, gives) in &self.crowd {
            let touch = (r + wide) * 1.1;
            let way = at - *p;
            let d2 = way.length_squared();
            if *other == id || d2 >= touch * touch {
                continue;
            }
            let d = d2.sqrt();
            // On the same spot each has its own way out.
            let way = if d > 0.03 { way / d } else { Vec2::from_angle(id as f32 * 2.4) };
            push += way * (touch - d) * if *gives { 0.5 } else { 1.0 };
        }
        let mut now = (was + push * (1.0 - (-6.0 * dt).exp())) * (-0.9 * dt).exp();
        now = now.clamp_length_max(most);
        let ease = (-8.0 * dt).exp();
        if now.x != 0.0 && !open(there.x + now.x + SHOULDER * now.x.signum(), there.z) {
            now.x = short_of_wall(there.x, now.x, was.x * ease);
        }
        if now.y != 0.0 && !open(there.x + now.x, there.z + now.y + SHOULDER * now.y.signum()) {
            now.y = short_of_wall(there.z, now.y, was.y * ease);
        }
        now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heap_spreads_but_not_into_the_wall() {
        let mut all = [Vec2::ZERO; 6];
        let mut elbows = Elbows::default();
        for _ in 0..240 {
            elbows.turn();
            for (id, aside) in all.iter_mut().enumerate() {
                *aside = elbows.aside(|x, _| x < 4.0, id as u32, Vec3::new(3.4, 0.0, 3.0), *aside, 0.35, MOST, 1.0 / 60.0);
                elbows.stands(id as u32, Vec3::new(3.4 + aside.x, 0.0, 3.0 + aside.y), 0.35, true);
            }
        }
        for (i, a) in all.iter().enumerate() {
            assert!(a.length() <= MOST + 0.001 && a.x <= 0.201, "{all:?}");
            assert!(all.iter().skip(i + 1).all(|b| a.distance(*b) > 0.25), "{all:?}");
        }
    }
}
