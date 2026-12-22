//! One thing in the world, before it becomes an entity.

use crate::kit::{Ink, Vec3, chance};
use crate::models::Model;
use ug_contract::{ThingId, Tile, TrapKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Still,
    /// Grows out of the ground once, then stands.
    Pop,
    Flame,
    /// Hangs in the air: metres up and down.
    Bob(f32),
    /// Bobs and turns, to be noticed.
    Float,
    /// Radians a second round y.
    Spin(f32),
    /// Round its place: radius and radians a second.
    Orbit(f32, f32),
    /// A heart: beats a second.
    Beat(f32),
    /// The crust round it: beats a second.
    Crust(f32),
    /// Up and away within so many metres, again and again.
    Rise(f32),
    /// The leather of the bellows.
    Breathe,
    Tickle,
    /// Like a wheel on an axle along its x: radians a second.
    Roll(f32),
    /// Like a pendulum: how far, in radians.
    Swing(f32),
    /// Water under pressure.
    Gush,
    /// Light on water: to and fro, never the same way.
    Drift,
    Sway,
    /// A leaf of this door: which side it hangs on (1 or -1), and how crooked.
    Leaf(ThingId, f32, f32),
    Trap(ThingId, TrapKind),
    /// There while this trap is ready, else gone.
    Ready(ThingId, TrapKind),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// Metres over the item.
    pub up: f32,
    pub ink: Ink,
    pub reach: f32,
    pub power: f32,
    pub flicker: f32,
    /// Beats a second; 0 burns quietly.
    pub beat: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub model: Model,
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub motion: Motion,
    pub lamp: Option<Lamp>,
}
impl Item {
    pub fn new(model: Model, at: Vec3, yaw: f32) -> Item {
        Item { model, at, yaw, size: 1.0, motion: Motion::Still, lamp: None }
    }
    pub fn moves(mut self, motion: Motion) -> Item {
        self.motion = motion;
        self
    }
    pub fn size(mut self, size: f32) -> Item {
        self.size = size;
        self
    }
    pub fn lit(mut self, up: f32, ink: Ink, reach: f32, power: f32, flicker: f32) -> Item {
        self.lamp = Some(Lamp { up, ink, reach, power, flicker, beat: 0.0 });
        self
    }
    pub fn beats(mut self, beat: f32) -> Item {
        if let Some(lamp) = &mut self.lamp {
            lamp.beat = beat;
        }
        self
    }
}

/// Chance of a tile: always the same, so that a room that is drawn anew looks as before.
pub fn dice(t: Tile, nr: u32) -> f32 {
    chance(u32::from(t.x) * 131 + u32::from(t.y) * 7919, nr)
}
/// The same as a number under `n`.
pub fn pick(t: Tile, nr: u32, n: u32) -> u8 {
    ((dice(t, nr) * n as f32) as u32).min(n.saturating_sub(1)) as u8
}
/// The turn that lets +z look along a direction on the ground.
pub fn look(x: f32, z: f32) -> f32 {
    x.atan2(z)
}
/// To tell whether something must be drawn anew.
#[derive(Clone, Copy)]
pub struct Print(pub u64);
impl Print {
    pub fn new() -> Print {
        Print(0xCBF2_9CE4_8422_2325)
    }
    pub fn add(mut self, n: u64) -> Print {
        self.0 = (self.0 ^ n).wrapping_mul(0x0000_0100_0000_01B3);
        self.0 ^= self.0 >> 29;
        self
    }
}
