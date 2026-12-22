//! All that flies: a flat pool of small things and of larger marks, with their physics. No engine but its vectors.

use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::{CreatureId, Foe};
use ug_shape::Ink;

/// Chance for the picture only; the simulation has its own.
#[derive(Clone, Copy, Debug)]
pub struct Rand(pub u32);
impl Rand {
    /// 0 up to 1.
    pub fn one(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn both(&mut self) -> f32 {
        self.one() * 2.0 - 1.0
    }
    pub fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.one()
    }
    /// Any direction.
    pub fn dir(&mut self) -> Vec3 {
        let y = self.both();
        self.flat() * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y
    }
    /// Any direction along the floor.
    pub fn flat(&mut self) -> Vec3 {
        let a = self.one() * TAU;
        Vec3::new(a.sin(), 0.0, a.cos())
    }
    /// Anywhere in a circle on the floor.
    pub fn disc(&mut self, radius: f32) -> Vec3 {
        self.flat() * (self.one().sqrt() * radius)
    }
    pub fn pick(&mut self, of: &[Ink]) -> Ink {
        of.get((self.one() * of.len() as f32) as usize).copied().unwrap_or([1.0; 4])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Round, with a soft edge: glow, smoke, dust.
    Soft,
    /// Drawn out along its way.
    Streak,
    /// Four long points.
    Star,
    /// A lump with three visible sides.
    Chunk,
    /// A long lump: splinters, bars.
    Splinter,
    Card,
    Feather,
    Coin,
    Bone,
    Note,
    Zed,
    Plus,
    /// Flat ring on the floor.
    Ripple,
}
impl Form {
    pub fn is_solid(self) -> bool {
        matches!(self, Form::Chunk | Form::Splinter | Form::Card | Form::Feather | Form::Coin | Form::Bone)
    }
}

/// One small thing. An age under 0 waits.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub form: Form,
    pub at: Vec3,
    pub go: Vec3,
    /// Metres a second, each second, downwards.
    pub pull: f32,
    pub drag: f32,
    pub age: f32,
    pub life: f32,
    /// Half its width, at the beginning and at the end.
    pub size: f32,
    pub grow: f32,
    pub ink: Ink,
    pub end: Ink,
    /// Adds its light, instead of covering.
    pub add: bool,
    pub turn: f32,
    pub spin: f32,
    /// Jumps when it meets the floor, and stays there.
    pub lands: bool,
}
impl Default for Bit {
    fn default() -> Self {
        Bit {
            form: Form::Soft,
            at: Vec3::ZERO,
            go: Vec3::ZERO,
            pull: 0.0,
            drag: 0.0,
            age: 0.0,
            life: 0.5,
            size: 0.1,
            grow: 0.0,
            ink: [1.0; 4],
            end: [1.0; 4],
            add: true,
            turn: 0.0,
            spin: 0.0,
            lands: false,
        }
    }
}

/// What a larger mark looks like; drawn in `marks.rs` and `solids.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    /// Runs outwards over the floor; how thick, as a share of its size.
    Ring(f32),
    /// Light on the floor.
    Disc,
    /// Soap bubble round a body.
    Bubble,
    /// Pillar of light, so high.
    Column(f32),
    /// The way of a blade: first angle, how far it sweeps, and how far the plane is tipped over.
    Arc {
        from: f32,
        sweep: f32,
        tilt: f32,
    },
    /// A lunge straight ahead.
    Thrust,
    /// Teeth that snap shut.
    Jaws,
    Bolt {
        to: Vec3,
    },
    /// Held from bone to foe: how much it wavers.
    Beam {
        to: Vec3,
        wave: f32,
    },
    /// Turning rings that run along a line.
    Spell {
        to: Vec3,
    },
    /// A sun drawn on the floor.
    Sun,
    /// Broken floor.
    Cracks,
    Web,
    /// Sound: arcs that run ahead; the angle to each side.
    Waves(f32),
    /// A ring of things growing out of the floor.
    Grow(Crop),
    /// The great sword of light.
    Sword,
    /// Dark face with eyes.
    Face,
    /// Little stars round a head.
    Dizzy,
    Number {
        value: u32,
        plus: bool,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crop {
    Ice,
    Stone,
    Roots,
    Hands,
    Mushrooms,
    Teeth,
    Shields,
}
/// A larger shape. With a life of 0 it is drawn once.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub sign: Sign,
    pub at: Vec3,
    /// Round y; 0 looks along +z.
    pub turn: f32,
    pub size: f32,
    pub ink: Ink,
    pub age: f32,
    pub life: f32,
    pub add: bool,
    pub seed: u32,
    /// Moves with it.
    pub on: Option<CreatureId>,
    /// The other end of a beam.
    pub foe: Option<Foe>,
}
impl Default for Mark {
    fn default() -> Self {
        Mark {
            sign: Sign::Disc,
            at: Vec3::ZERO,
            turn: 0.0,
            size: 1.0,
            ink: [1.0; 4],
            age: 0.0,
            life: 0.4,
            add: true,
            seed: 1,
            on: None,
            foe: None,
        }
    }
}

/// A light for a moment.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub ink: Ink,
    pub power: f32,
    pub reach: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Debug)]
pub struct Pool {
    pub bits: Vec<Bit>,
    pub marks: Vec<Mark>,
    pub lamps: Vec<Lamp>,
    pub rand: Rand,
    /// Most bits at once.
    pub most: usize,
    /// How many of the bits a recipe asks for are really made.
    pub rich: f32,
    /// Seconds of this frame, in the time of the game.
    pub dt: f32,
    /// Seconds since the start, for whatever turns or wavers by itself.
    pub now: f32,
    pub calm: bool,
    /// Asked for in this frame: how strongly, and where.
    pub shakes: Vec<(Vec3, f32)>,
}
impl Default for Pool {
    fn default() -> Self {
        Pool {
            bits: Vec::with_capacity(4096),
            marks: Vec::with_capacity(128),
            lamps: Vec::with_capacity(32),
            rand: Rand(0x9E37_79B9),
            most: 4000,
            rich: 1.0,
            dt: 0.0,
            now: 0.0,
            calm: false,
            shakes: Vec::new(),
        }
    }
}
impl Pool {
    pub fn clear(&mut self) {
        self.bits.clear();
        self.marks.clear();
        self.lamps.clear();
        self.shakes.clear();
    }
    pub fn put(&mut self, b: Bit) {
        if self.bits.len() < self.most {
            self.bits.push(b);
        }
    }
    /// `n` of them, fewer on a low quality; the fraction is left to chance.
    pub fn burst(&mut self, n: f32, mut make: impl FnMut(&mut Rand) -> Bit) {
        let n = (n * self.rich).max(0.0) + self.rand.one();
        for _ in 0..n as usize {
            let b = make(&mut self.rand);
            self.put(b);
        }
    }
    /// So many a second, called every frame.
    pub fn rate(&mut self, a_second: f32, make: impl FnMut(&mut Rand) -> Bit) {
        self.burst(a_second * self.dt, make);
    }
    pub fn mark(&mut self, mut m: Mark) {
        if self.marks.len() < 600 {
            if m.seed == 1 {
                m.seed = (self.rand.one() * 1e6) as u32 + 2;
            }
            self.marks.push(m);
        }
    }
    pub fn lamp(&mut self, at: Vec3, ink: Ink, power: f32, reach: f32, life: f32) {
        if self.lamps.len() < 64 {
            self.lamps.push(Lamp { at, ink, power, reach, age: 0.0, life });
        }
    }
    pub fn shake(&mut self, at: Vec3, how: f32) {
        if !self.calm {
            self.shakes.push((at, how));
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.dt = dt;
        self.now = (self.now + dt) % 3600.0;
        for b in &mut self.bits {
            b.age += dt;
            if b.age <= 0.0 {
                continue;
            }
            b.go.y -= b.pull * dt;
            b.go *= (1.0 - b.drag * dt).max(0.0);
            b.at += b.go * dt;
            b.turn += b.spin * dt;
            if b.lands && b.at.y < 0.05 && b.go.y < 0.0 {
                b.at.y = 0.05;
                b.go = Vec3::new(b.go.x * 0.55, b.go.y * -0.35, b.go.z * 0.55);
                b.spin *= 0.5;
            }
        }
        self.bits.retain(|b| b.age < b.life);
        for m in &mut self.marks {
            m.age += dt;
        }
        self.marks.retain(|m| m.age < m.life);
        for l in &mut self.lamps {
            l.age += dt;
        }
        self.lamps.retain(|l| l.age < l.life);
    }
}

pub fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}
/// The same colour with another alpha.
pub fn thin(c: Ink, alpha: f32) -> Ink {
    [c[0], c[1], c[2], alpha]
}
pub fn clear(c: Ink) -> Ink {
    thin(c, 0.0)
}
/// Towards white, for the middle of a flame.
pub fn pale(c: Ink, by: f32) -> Ink {
    let most = c[0].max(c[1]).max(c[2]).max(0.2);
    mix(c, [most, most, most, c[3]], by)
}
/// Fast at first, then slower.
pub fn ease(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}
/// Direction along the floor of a turn round y.
pub fn ahead(turn: f32) -> Vec3 {
    Vec3::new(turn.sin(), 0.0, turn.cos())
}
