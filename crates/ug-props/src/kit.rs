//! What every piece of furniture is made with: parts by paint, colours, and small things that turn up everywhere.

pub use bevy::math::{Quat, Vec3};
pub use ug_shape::{Ink, Shape, alpha, chance, ink, mix, shade};

pub const I: Quat = Quat::IDENTITY;
pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
pub fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
/// A place on a circle.
pub fn round(i: u32, of: u32, r: f32) -> Vec3 {
    let a = i as f32 / of as f32 * std::f32::consts::TAU;
    v(a.sin() * r, 0.0, a.cos() * r)
}

/// One model: a shape for each of `ug_view::Paints` that it needs.
#[derive(Default)]
pub struct Parts {
    pub solid: Shape,
    pub metal: Shape,
    pub glow: Shape,
    pub water: Shape,
    pub ghost: Shape,
    pub spark: Shape,
}
impl Parts {
    /// Grain, round light and a painted shade towards the floor. For all that stands on the ground.
    pub fn finish(mut self, seed: u32) -> Parts {
        for s in [&mut self.solid, &mut self.metal] {
            s.soft(42.0);
        }
        self.solid.grain(seed, 0.09);
        self.solid.dusk(0.0, 0.7, 0.58);
        self.metal.dusk(0.0, 0.5, 0.6);
        self
    }
}

// Colours: warm things on a cold floor.
pub fn wood() -> Ink {
    ink(0xA9713F)
}
pub fn dark_wood() -> Ink {
    ink(0x6E4528)
}
pub fn pale_wood() -> Ink {
    ink(0xD2A468)
}
pub fn stone() -> Ink {
    ink(0x8C8794)
}
pub fn dark_stone() -> Ink {
    ink(0x565468)
}
pub fn iron() -> Ink {
    ink(0x9AA0AE)
}
pub fn dark_iron() -> Ink {
    ink(0x565B6B)
}
pub fn gold() -> Ink {
    ink(0xFFC53A)
}
pub fn brass() -> Ink {
    ink(0xE0A045)
}
pub fn bone() -> Ink {
    ink(0xEFE3C4)
}
pub fn straw() -> Ink {
    ink(0xE8C060)
}
pub fn paper() -> Ink {
    ink(0xF4E8CC)
}
pub fn wax() -> Ink {
    ink(0xF6E6B8)
}
pub fn leather() -> Ink {
    ink(0x8A4B2B)
}
pub fn red() -> Ink {
    ink(0xC93A32)
}
pub fn moss() -> Ink {
    ink(0x6F9A45)
}
/// Flames for the paint that shines.
pub fn fire() -> Ink {
    ink(0xFF7A18)
}
pub fn fire_core() -> Ink {
    ink(0xFFD060)
}
pub fn soul() -> Ink {
    ink(0x4FF0A0)
}
/// The cloth of a side: the colours of `ug-terrain`'s banners.
pub fn livery(owner: u8) -> Ink {
    let colours = ug_contract::COLOURS;
    ink(colours[usize::from(owner).min(colours.len() - 1)])
}
pub fn cloth(nr: u32) -> Ink {
    ink([0xC4473A, 0x3F7FA8, 0xD98A2E, 0x6E9A48, 0x8E5AA8, 0x2F9C8C][nr as usize % 6])
}

/// A flame round `at`, `h` high: a bright drop inside a warm one.
pub fn flame(p: &mut Parts, at: Vec3, h: f32) {
    let w = h * 0.3;
    p.glow.lathe(
        at,
        &[(0.0, 0.0), (w, h * 0.28), (w * 0.62, h * 0.6), (0.0, h)],
        6,
        &[fire_core(), shade(fire(), 0.9), shade(fire(), 0.55)],
    );
}
pub fn candle(p: &mut Parts, at: Vec3, h: f32, r: f32) {
    p.solid.lathe(at, &[(r * 1.5, 0.0), (r * 1.1, 0.02), (r, 0.05), (r, h), (0.0, h - r * 0.3)], 7, &[wax()]);
    p.glow.lathe(at + v(0.0, h, 0.0), &[(0.0, 0.0), (r * 0.6, 0.05), (0.0, 0.17)], 5, &[fire_core(), fire()]);
}
pub fn book(s: &mut Shape, at: Vec3, turn: Quat, half: Vec3, c: Ink) {
    s.block(at, half, 0.012, turn, c);
    s.cuboid(at + turn * v(half.x * 0.06, 0.0, 0.0), v(half.x * 0.98, half.y * 0.66, half.z * 1.02), turn, paper());
}
/// Lies along `turn * x`.
pub fn long_bone(s: &mut Shape, at: Vec3, turn: Quat, long: f32) {
    let (a, b) = (at - turn * v(long, 0.0, 0.0), at + turn * v(long, 0.0, 0.0));
    let r = long * 0.17;
    s.taper(a, b, r * 0.62, r * 0.62, 5, bone());
    for end in [a, b] {
        for side in [-1.0, 1.0] {
            s.ball(end + turn * v(0.0, 0.0, side * r * 0.75), Vec3::splat(r), 6, bone());
        }
    }
}
/// A friendly skull that looks along `turn * z`.
pub fn skull(s: &mut Shape, at: Vec3, turn: Quat, r: f32) {
    let dark = ink(0x2A2030);
    s.ball(at, v(r, r * 0.92, r * 1.08), 10, bone());
    s.block(at + turn * v(0.0, -r * 0.72, r * 0.45), v(r * 0.52, r * 0.34, r * 0.42), r * 0.1, turn, shade(bone(), 0.92));
    for side in [-1.0, 1.0] {
        s.ball(at + turn * v(side * r * 0.38, -r * 0.05, r * 0.86), Vec3::splat(r * 0.27), 6, dark);
        s.cuboid(at + turn * v(side * r * 0.17, -r * 0.8, r * 0.88), v(r * 0.03, r * 0.2, r * 0.02), turn, dark);
    }
}
pub fn coin(s: &mut Shape, at: Vec3, turn: Quat, r: f32) {
    let up = turn * v(0.0, r * 0.13, 0.0);
    s.taper(at - up, at + up, r, r, 8, gold());
}
/// A plank between two points, with its broad side up.
pub fn plank(s: &mut Shape, a: Vec3, b: Vec3, wide: f32, thick: f32, c: Ink) {
    let along = b - a;
    let turn = Quat::from_rotation_arc(Vec3::X, along.normalize_or(Vec3::X));
    s.block((a + b) / 2.0, v(along.length() / 2.0, thick, wide), thick * 0.4, turn, c);
}
/// Straws lying about in a circle.
pub fn litter(s: &mut Shape, at: Vec3, r: f32, many: u32, seed: u32, c: Ink) {
    for i in 0..many {
        let (a, far) = (chance(seed, i * 3) * 6.28, chance(seed, i * 3 + 1).sqrt() * r);
        let turn = ry(chance(seed, i * 3 + 2) * 6.28);
        let long = 0.12 + 0.12 * chance(seed, i + 91);
        let middle = at + v(a.sin() * far, 0.02 + 0.03 * chance(seed, i + 17), a.cos() * far);
        s.cuboid(middle, v(long, 0.012, 0.022), turn, shade(c, 0.75 + 0.45 * chance(seed, i + 40)));
    }
}
/// A plump cushion.
pub fn cushion(s: &mut Shape, at: Vec3, r: Vec3, turn: Quat, c: Ink) {
    let mut one = Shape::default();
    one.ball(Vec3::ZERO, Vec3::ONE, 12, c);
    one.bend(|p| {
        let square = p.x.abs().max(p.z.abs()).max(0.2);
        let out = (p.x * p.x + p.z * p.z).sqrt().max(0.001) / square;
        v(p.x * (1.0 + (out - 1.0) * 0.8), p.y, p.z * (1.0 + (out - 1.0) * 0.8))
    });
    s.put(&one, at, turn, r);
}
pub fn mushroom(s: &mut Shape, at: Vec3, h: f32, r: f32, cap: Ink) {
    let stalk = ink(0xF2E2C6);
    s.lathe(at, &[(r * 0.42, 0.0), (r * 0.3, h * 0.35), (r * 0.34, h * 0.8)], 8, &[stalk]);
    s.lathe(
        at + v(0.0, h * 0.72, 0.0),
        &[(r * 0.3, 0.0), (r * 0.95, -r * 0.08), (r, r * 0.12), (r * 0.78, r * 0.48), (r * 0.4, r * 0.7), (0.0, r * 0.76)],
        10,
        &[shade(stalk, 0.8), cap, cap, shade(cap, 1.12), shade(cap, 1.2)],
    );
    for i in 0..4 {
        let dot = round(i, 4, r * 0.62) + v(0.0, h * 0.72 + r * 0.56, 0.0);
        s.taper(at + dot, at + dot * v(1.05, 1.0, 1.05) + v(0.0, r * 0.1, 0.0), r * 0.15, 0.0, 5, ink(0xFFF3DC));
    }
}
/// Gold that shines even where no lamp reaches: a thin skin of light over the metal, painted as if a lamp stood to the south.
pub fn gilded(p: &mut Parts, power: f32) {
    let mut skin = p.metal.clone();
    for ((at, n), c) in skin.places.iter_mut().zip(&skin.normals).zip(&mut skin.colours) {
        let n = Vec3::from(*n);
        *at = (Vec3::from(*at) + n * 0.004).into();
        let light = n.dot(v(0.35, 0.75, 0.56)).max(0.0);
        *c = shade(*c, power * (0.16 + 0.55 * light + 0.9 * light.powi(6)));
        c[3] = 1.0;
    }
    p.spark.add(&skin, Vec3::ZERO, I, 1.0);
}
