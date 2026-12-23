//! What hangs over a head and looks at the player: health, level, sleep, moods, fates. Painted from flat pieces, later ones on top.
//! No engine.

use crate::marks::{band, faint, push};
use bevy::math::Vec3;
use std::f32::consts::TAU;
use ug_contract::Fate;
use ug_shape::{Ink, Shape, ink};

/// Paints on a plane that faces the camera. `one` is the length of a unit of the drawings below in metres.
pub struct Pen<'a> {
    pub s: &'a mut Shape,
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub one: f32,
}
impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> Vec3 {
        self.at + (self.right * x + self.up * y) * self.one
    }
    /// A pen somewhere else, with another size.
    fn moved(&mut self, x: f32, y: f32, by: f32) -> Pen<'_> {
        let at = self.p(x, y);
        Pen { at, right: self.right, up: self.up, one: self.one * by, s: &mut *self.s }
    }
    pub fn bar(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Ink) {
        let p = [self.p(x0, y0), self.p(x1, y0), self.p(x1, y1), self.p(x0, y1)];
        band(self.s, p, [c; 4]);
    }
    /// Lighter above than below.
    fn shaded(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Ink) {
        let p = [self.p(x0, y0), self.p(x1, y0), self.p(x1, y1), self.p(x0, y1)];
        let low = [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6, c[3]];
        band(self.s, p, [low, low, c, c]);
    }
    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Ink) {
        self.many(
            &std::array::from_fn::<_, 12, _>(|i| {
                let a = i as f32 / 12.0 * TAU;
                (x + rx * a.cos(), y + ry * a.sin())
            }),
            c,
        );
    }
    /// Corners of a shape without dents.
    pub fn many(&mut self, corners: &[(f32, f32)], c: Ink) {
        let first = self.s.places.len() as u32;
        for (x, y) in corners {
            let p = self.p(*x, *y);
            push(self.s, p, c);
        }
        for i in 2..corners.len() as u32 {
            self.s.corners.extend([first, first + i - 1, first + i]);
        }
    }
    /// A stroke from one place to another.
    fn stroke(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, c: Ink) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = wide * 0.5 / (dx * dx + dy * dy).sqrt().max(1e-4);
        let (nx, ny) = (-dy * k, dx * k);
        self.many(&[(a.0 + nx, a.1 + ny), (a.0 - nx, a.1 - ny), (b.0 - nx, b.1 - ny), (b.0 + nx, b.1 + ny)], c);
    }
}

/// Middle of the lower edge at 0; `half` units to each side. Thin, with a dark edge and a line in the colour of the keeper.
/// Red is for foes alone, whatever is left of them: mine go from green to yellow, and blink when it gets serious.
pub fn health(pen: &mut Pen, share: f32, owner: Ink, foe: bool, half: f32, alpha: f32, t: f32) {
    let share = share.clamp(0.0, 1.0);
    let edge = 0.024;
    pen.bar(-half - edge, -edge, half + edge, 0.1 + edge, faint(ink(0x08060C), 0.88 * alpha));
    let c = ink(match () {
        _ if foe => 0xF0442E,
        _ if share > 0.6 => 0x63D45A,
        _ if share > 0.3 || (t * 1.8).fract() < 0.5 => 0xF6BE35,
        _ => 0xFFF6C8,
    });
    pen.bar(-half, 0.022, half, 0.1, faint(ink(0x2A2430), alpha));
    pen.shaded(-half, 0.022, -half + 2.0 * half * share, 0.1, faint(c, alpha));
    pen.bar(-half, 0.0, half, 0.018, faint(owner, 0.85 * alpha));
}
/// The time that is left to save somebody who lies there.
pub fn waits(pen: &mut Pen, left: f32, half: f32) {
    pen.bar(-half - 0.02, -0.02, half + 0.02, 0.07, faint(ink(0x08060C), 0.7));
    pen.bar(-half, 0.0, -half + 2.0 * half * left.clamp(0.0, 1.0), 0.05, faint(ink(0xD8D2E0), 0.8));
}
/// Small drops over the bar, golden ones from level 6 on.
pub fn level(pen: &mut Pen, level: u8) {
    let (n, c) = if level > 5 { (level - 5, ink(0xFFD24A)) } else { (level, ink(0xDCE6EE)) };
    for i in 0..n.min(5) {
        let x = (f32::from(i) - f32::from(n.min(5) - 1) * 0.5) * 0.15;
        let drop = |r: f32| [(x - r, 0.22), (x, 0.22 - r * 1.2), (x + r, 0.22), (x, 0.22 + r * 1.2)];
        pen.many(&drop(0.074), faint(ink(0x08060C), 0.9));
        pen.many(&drop(0.05), c);
    }
}
/// Somebody stands here behind a wall, just below.
pub fn behind(pen: &mut Pen, owner: Ink, big: f32) {
    let drop = |k: f32| [(-0.17 * k, 0.17 + 0.11 * k), (0.0, 0.17 - 0.17 * k), (0.17 * k, 0.17 + 0.11 * k)];
    let pen = &mut pen.moved(0.0, 0.0, big);
    pen.many(&drop(1.35), faint(ink(0x08060C), 0.85));
    pen.many(&drop(0.9), faint(owner, 0.95));
}
/// How far a captive's fate has come.
pub fn fate(pen: &mut Pen, fate: Fate, done: f32) {
    let c = match fate {
        Fate::Hold => ink(0xFFC84A),
        Fate::Wither => ink(0xD8D2BE),
        Fate::Persuade => ink(0xFF7FB0),
    };
    if fate != Fate::Hold {
        pen.bar(-0.44, -0.02, 0.44, 0.105, faint(ink(0x08060C), 0.85));
        pen.shaded(-0.415, 0.005, -0.415 + 0.83 * done.clamp(0.0, 1.0), 0.08, c);
    }
    // A padlock, a bone, a heart, on a dark plate: behind it are bars of iron, straw and torches.
    let pen = &mut pen.moved(0.0, 0.03, 1.2);
    pen.oval(0.0, 0.33, 0.27, 0.27, faint(c, 0.9));
    pen.oval(0.0, 0.33, 0.245, 0.245, ink(0x14101C));
    match fate {
        Fate::Hold => {
            pen.stroke((-0.075, 0.32), (-0.075, 0.43), 0.04, c);
            pen.stroke((0.075, 0.32), (0.075, 0.43), 0.04, c);
            pen.stroke((-0.085, 0.42), (-0.04, 0.475), 0.04, c);
            pen.stroke((0.085, 0.42), (0.04, 0.475), 0.04, c);
            pen.bar(-0.05, 0.455, 0.05, 0.495, c);
            pen.bar(-0.125, 0.18, 0.125, 0.35, c);
            pen.oval(0.0, 0.28, 0.03, 0.03, ink(0x14101C));
            pen.bar(-0.013, 0.21, 0.013, 0.28, ink(0x14101C));
        }
        Fate::Wither => {
            pen.stroke((-0.14, 0.24), (0.14, 0.42), 0.07, c);
            for (x, y) in [(-0.17, 0.26), (-0.12, 0.2), (0.17, 0.4), (0.12, 0.46)] {
                pen.oval(x, y, 0.055, 0.055, c);
            }
        }
        Fate::Persuade => heart(pen, 0.0, 0.33, 0.17, c),
    }
}
fn heart(pen: &mut Pen, x: f32, y: f32, r: f32, c: Ink) {
    pen.oval(x - r * 0.45, y + r * 0.25, r * 0.55, r * 0.55, c);
    pen.oval(x + r * 0.45, y + r * 0.25, r * 0.55, r * 0.55, c);
    pen.many(&[(x - r * 0.95, y + r * 0.05), (x, y - r * 1.05), (x + r * 0.95, y + r * 0.05), (x, y + r * 0.5)], c);
}

/// Three letters that rise, grow and pale.
pub fn sleeps(pen: &mut Pen, t: f32) {
    for i in 0..3 {
        let go = (t * 0.42 + i as f32 / 3.0).fract();
        let big = 0.1 + go * 0.13;
        let (x, y) = (0.12 + go * 0.4 + (go * 7.0).sin() * 0.05, go * 0.9);
        let c = faint(ink(0xBFE0FF), (go * 6.0).min(1.0) * (1.0 - go) * 1.3);
        let c = [c[0], c[1], c[2], c[3].min(1.0)];
        pen.stroke((x - big, y + big), (x + big, y + big), 0.055, c);
        pen.stroke((x + big, y + big), (x - big, y - big), 0.055, c);
        pen.stroke((x - big, y - big), (x + big, y - big), 0.055, c);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thought {
    Angry,
    Hungry,
    Unpaid,
    Tired,
    Afraid,
}
/// A bubble with a picture.
pub fn thinks(pen: &mut Pen, what: Thought, t: f32) {
    let sway = (t * 3.0).sin() * 0.03;
    let pen = &mut pen.moved(0.42, 0.42 + sway, 1.0);
    let (paper, line) = (ink(0xF6EEDC), ink(0x2A1F2B));
    pen.many(&[(-0.36, -0.42), (-0.24, -0.2), (-0.02, -0.26)], line);
    pen.oval(0.0, 0.0, 0.41, 0.34, line);
    pen.many(&[(-0.31, -0.35), (-0.2, -0.15), (-0.05, -0.2)], paper);
    pen.oval(0.0, 0.0, 0.37, 0.3, paper);
    match what {
        Thought::Angry => {
            let c = ink(0xD93A2B);
            let hot = 1.0 + (t * 9.0).sin() * 0.08;
            for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let k = 0.2 * hot;
                pen.stroke((sx * k * 0.3, sy * k), (sx * k * 0.38, sy * k * 0.38), 0.055, c);
                pen.stroke((sx * k * 0.38, sy * k * 0.38), (sx * k, sy * k * 0.3), 0.055, c);
            }
        }
        Thought::Hungry => {
            pen.stroke((-0.02, -0.02), (0.18, -0.16), 0.06, ink(0xE8DCC0));
            pen.oval(0.19, -0.14, 0.045, 0.045, ink(0xE8DCC0));
            pen.oval(0.16, -0.19, 0.045, 0.045, ink(0xE8DCC0));
            pen.oval(-0.08, 0.05, 0.17, 0.14, ink(0xA65326));
            pen.oval(-0.11, 0.09, 0.08, 0.05, ink(0xD8854A));
        }
        Thought::Unpaid => {
            pen.oval(0.0, 0.0, 0.2, 0.2, ink(0xA86F14));
            pen.oval(0.0, 0.0, 0.165, 0.165, ink(0xF6C23C));
            pen.bar(-0.03, -0.1, 0.03, 0.1, ink(0xA86F14));
            pen.stroke((-0.26, -0.2), (0.26, 0.2), 0.055, ink(0xD93A2B));
        }
        Thought::Tired => {
            // A bed.
            pen.bar(-0.23, -0.14, -0.18, 0.14, ink(0x7A4E2C));
            pen.bar(-0.2, -0.08, 0.22, 0.0, ink(0x4E86B5));
            pen.bar(0.18, -0.14, 0.23, 0.04, ink(0x7A4E2C));
            pen.oval(-0.1, 0.04, 0.08, 0.05, ink(0xC9D6DF));
        }
        Thought::Afraid => {
            let c = ink(0x6A3FA0);
            pen.many(&[(-0.05, 0.2), (-0.03, -0.06), (0.03, -0.06), (0.05, 0.2)], c);
            pen.oval(0.0, -0.15, 0.045, 0.045, c);
        }
    }
}
/// Hearts and laughter over the one that is being talked round.
pub fn laughs(pen: &mut Pen, t: f32) {
    for i in 0..2 {
        let go = (t * 0.5 + i as f32 * 0.5).fract();
        let c = faint(ink(0xFF8DB8), ((1.0 - go) * 1.6).min(1.0));
        heart(pen, 0.35 - i as f32 * 0.7 + (go * 6.0).sin() * 0.07, 0.35 + go * 0.8, 0.1 + 0.05 * go, c);
    }
}
