//! From a dot of the screen to a place in the dungeon. Plain arithmetic, no physics.

use bevy::math::{IVec2, Quat, Vec2, Vec3};
use ug_view::{TILE, WALL};

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec3,
    /// Length 1.
    pub along: Vec3,
}
impl Beam {
    /// `dot` from the top left of a picture of `size` dots; `fov` is the angle of its height.
    pub fn new(eye: Vec3, turn: Quat, fov: f32, dot: Vec2, size: Vec2) -> Beam {
        let k = (fov * 0.5).tan();
        let x = (dot.x / size.x * 2.0 - 1.0) * k * size.x / size.y;
        let y = (1.0 - dot.y / size.y * 2.0) * k;
        Beam { from: eye, along: (turn * Vec3::new(x, y, -1.0)).normalize() }
    }
    /// Where it comes down to this height.
    pub fn at_height(&self, y: f32) -> Option<Vec3> {
        let t = (y - self.from.y) / self.along.y;
        (self.along.y.abs() > 1e-4 && t > 0.0).then(|| self.from + self.along * t)
    }
    /// The first floor, block top or block side it meets, for a beam that starts over the blocks. Outside the map all is solid.
    pub fn meet(&self, solid: impl Fn(IVec2) -> bool) -> Option<(IVec2, Vec3)> {
        if self.along.y >= -1e-4 {
            return None;
        }
        let enter = ((WALL - self.from.y) / self.along.y).max(0.0);
        let floor = -self.from.y / self.along.y;
        let p = self.from + self.along * enter;
        let mut tile = IVec2::new((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32);
        if solid(tile) {
            return Some((tile, p));
        }
        let step = IVec2::new(if self.along.x < 0.0 { -1 } else { 1 }, if self.along.z < 0.0 { -1 } else { 1 });
        let edge = |i: i32, s: i32, from: f32, along: f32| {
            if along.abs() < 1e-6 { f32::MAX } else { ((i + i32::from(s > 0)) as f32 * TILE - from) / along }
        };
        for _ in 0..256 {
            let tx = edge(tile.x, step.x, self.from.x, self.along.x);
            let tz = edge(tile.y, step.y, self.from.z, self.along.z);
            let t = tx.min(tz);
            if floor <= t {
                return Some((tile, self.from + self.along * floor));
            }
            if tx < tz {
                tile.x += step.x
            } else {
                tile.y += step.y
            }
            if solid(tile) {
                return Some((tile, self.from + self.along * t));
            }
        }
        None
    }
    /// How near it passes to a line going up from `feet`, and how far along the beam that is.
    pub fn passes(&self, feet: Vec3, high: f32) -> (f32, f32) {
        // Nearest points of two lines, the second one with ends.
        let w = self.from - feet;
        let (b, d, e) = (self.along.y, self.along.dot(w), w.y);
        let flat = 1.0 - b * b;
        let up = if flat < 1e-5 { 0.0 } else { ((e - b * d) / flat).clamp(0.0, high) };
        let on = feet + Vec3::Y * up;
        let t = self.along.dot(on - self.from).max(0.0);
        ((self.from + self.along * t).distance(on), t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slanting_beam_meets_floor_top_and_creature() {
        let eye = Vec3::new(5.0, 10.0, 15.0);
        let turn = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_4);
        let beam = Beam::new(eye, turn, 0.75, Vec2::new(50.0, 50.0), Vec2::new(100.0, 100.0));
        let (tile, at) = beam.meet(|_| false).unwrap();
        assert_eq!(tile, IVec2::new(2, 2));
        assert!(at.distance(Vec3::new(5.0, 0.0, 5.0)) < 0.01);
        let (tile, at) = beam.meet(|t| t.y == 3).unwrap();
        assert!(tile.y == 3 && (at.y - WALL).abs() < 0.01);
        assert!(beam.passes(Vec3::new(5.0, 0.0, 5.5), 1.2).0 < 0.01);
        assert!(beam.passes(Vec3::new(7.0, 0.0, 5.5), 1.2).0 > 1.9);
    }
}
