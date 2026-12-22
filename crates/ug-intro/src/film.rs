//! The film itself, by the second: who is where and does what, from where it is seen, what gives light, what is heard.
//! Everything is a function of the time, so it may be looked at in any order and with any step.
//!
//! A knight comes for the dungeon, map in hand; she stays. Her squire, who saw it from outside the gate, gets home with the map.

use crate::{
    sets::{FIRES, Set, path, smooth, v},
    shapes::{self, FLAME},
};
use bevy::math::Vec3;
use ug_contract::DoorKind;
use ug_effects::Kind;
use ug_figures::Clip;
use ug_props::{Model, Parts};
use ug_shape::chance;
use ug_sound::{Cue, Throat};

/// Fades to black from here, and the start screen comes up.
pub const DARK: f32 = 58.9;
pub const END: f32 = 59.7;

pub struct Shot {
    pub from: f32,
    pub set: Set,
    pub eye: [Vec3; 2],
    pub look: [Vec3; 2],
    /// Radians from the lower to the upper edge.
    pub lens: [f32; 2],
}
fn shot(from: f32, set: Set, eye: [(f32, f32, f32); 2], look: [(f32, f32, f32); 2], lens: [f32; 2]) -> Shot {
    let v = |p: (f32, f32, f32)| Vec3::from(p);
    Shot { from, set, eye: eye.map(v), look: look.map(v), lens }
}

pub fn shots() -> Vec<Shot> {
    use Set::*;
    vec![
        // The hill, the moon, the door; two small people.
        shot(0.0, Hill, [(-3.6, 1.1, 18.6), (-2.6, 1.3, 15.4)], [(0.7, 2.9, 0.0), (0.4, 2.3, 0.0)], [0.76, 0.68]),
        // Over her shoulder: the map.
        shot(5.2, Hill, [(0.98, 2.2, 5.4), (0.84, 2.1, 5.25)], [(0.12, 1.42, 4.4), (0.14, 1.42, 4.4)], [0.7, 0.6]),
        // The sign says it all. The door opens by itself.
        shot(7.7, Hill, [(-0.45, 1.25, 6.3), (-0.65, 1.4, 5.6)], [(-0.75, 1.35, 0.4), (-0.62, 1.4, 0.0)], [0.68, 0.66]),
        // Before her, down the corridor.
        shot(10.7, Corridor, [(0.55, 1.2, -2.9), (0.3, 1.45, 1.0)], [(-0.05, 1.32, -6.4), (0.0, 1.35, -2.4)], [0.72, 0.64]),
        // Gold.
        shot(14.6, Corridor, [(2.45, 1.45, 5.75), (2.5, 1.35, 5.6)], [(3.9, 0.95, 3.0), (3.75, 1.15, 3.1)], [0.86, 0.78]),
        // Somebody saw that.
        shot(17.8, Corridor, [(-0.75, 0.75, 0.6), (-0.6, 0.8, 0.0)], [(0.75, 0.62, -3.4), (0.35, 0.6, -5.0)], [0.6, 0.6]),
        // The hall; the gate comes down behind her.
        shot(20.4, Hall, [(-2.5, 0.8, 2.7), (-1.7, 1.0, 2.1)], [(0.0, 1.5, 9.0), (0.0, 1.35, 7.4)], [0.76, 0.68]),
        // Eyes.
        shot(23.4, Hall, [(1.15, 1.8, 7.6), (0.95, 1.75, 6.7)], [(-0.3, 1.35, -3.0), (-0.2, 1.4, -3.0)], [0.78, 0.7]),
        // Light: that many.
        shot(27.0, Hall, [(-3.7, 2.4, 7.9), (-3.1, 2.1, 7.2)], [(0.5, 0.9, 0.0), (0.4, 0.95, 0.4)], [0.86, 0.8]),
        // Bones.
        shot(28.8, Hall, [(3.5, 1.15, 4.0), (2.7, 1.2, 3.6)], [(0.1, 1.0, 2.2), (0.1, 0.85, 2.1)], [0.7, 0.66]),
        // Goblin and slime, from where they stand: the one flies past, the other is cut.
        shot(30.8, Hall, [(-0.5, 1.0, -1.8), (-0.6, 1.1, -1.5)], [(0.6, 1.05, 3.0), (-0.1, 1.0, 3.0)], [0.78, 0.74]),
        // Three heads, from the side: the fire crosses the picture.
        shot(33.4, Hall, [(3.5, 1.25, 3.2), (3.3, 1.1, 3.7)], [(0.0, 1.0, 1.2), (-0.1, 0.95, 1.7)], [0.96, 0.92]),
        // Stone.
        shot(36.4, Hall, [(2.3, 0.5, 1.0), (2.2, 0.6, 1.3)], [(-0.75, 1.5, 3.1), (-0.3, 1.25, 3.4)], [0.98, 0.92]),
        // And whoever they all make way for.
        shot(38.4, Hall, [(0.75, 0.55, 3.0), (0.55, 0.45, 2.5)], [(-0.1, 1.35, -4.0), (0.0, 1.65, -2.0)], [0.72, 0.72]),
        // From up there.
        shot(41.0, Hall, [(-1.35, 3.0, 0.0), (-1.15, 2.95, 0.4)], [(0.35, 0.9, 4.4), (0.25, 0.9, 4.4)], [0.66, 0.6]),
        // The fall, the sword, the torch.
        shot(42.15, Hall, [(-2.7, 0.35, 6.5), (-2.35, 0.42, 6.3)], [(0.1, 0.65, 4.2), (0.1, 0.45, 4.4)], [0.74, 0.7]),
        // The map finds the only one left.
        shot(45.0, Hall, [(1.5, 0.42, 5.4), (1.25, 0.5, 5.9)], [(-0.1, 0.5, 8.6), (0.0, 0.75, 9.4)], [0.7, 0.62]),
        // Well. Who takes her?
        shot(47.4, Hall, [(0.5, 2.5, 8.1), (0.3, 2.2, 7.4)], [(0.0, 0.75, 2.8), (0.0, 0.72, 2.3)], [0.92, 0.86]),
        // Some time later.
        shot(50.9, Cells, [(0.95, 1.25, 3.4), (0.6, 1.2, 2.8)], [(0.15, 0.85, -0.4), (0.25, 0.95, -0.4)], [0.76, 0.7]),
        // Morning.
        shot(55.0, Dawn, [(2.9, 1.5, -1.1), (1.9, 3.0, 2.2)], [(-0.4, 1.1, 5.5), (-0.6, 0.9, 20.0)], [0.8, 0.72]),
    ]
}

pub enum Do {
    /// Walks or runs as fast as the way asks for; stands otherwise.
    Go,
    Round(Clip, f32),
    /// Once, from this second of the clip, so many times as fast; 0 holds it, below 0 goes back.
    Play(Clip, f32, f32),
}
use Do::*;

/// One stay of a figure in the picture.
pub struct Scene {
    pub who: usize,
    pub from: f32,
    pub to: f32,
    /// Second, x, z, and where it looks: degrees from +z towards +x.
    pub way: Vec<(f32, f32, f32, f32)>,
    /// Second, metres above the floor.
    pub up: Vec<(f32, f32)>,
    pub acts: Vec<(f32, Do)>,
}

pub const CAST: [&str; 9] =
    ["oathguard", "levyman", "boneguard", "gloop", "goblin", "cinderhound", "gravelback", "graveknight", "moldling"];
pub const HERO: usize = 0;
pub const SQUIRE: usize = 1;
pub const BONEGUARD: usize = 2;
pub const GLOOP: usize = 3;
pub const GOBLIN: usize = 4;
pub const HOUND: usize = 5;
pub const GRAVEL: usize = 6;
pub const KNIGHT: usize = 7;
pub const MOLD: usize = 8;

/// Bones out of sight: whose, which, from and to.
pub const HIDDEN: [(usize, &str, f32, f32); 10] = [
    // The shields of light: they stand between the camera and everybody.
    (HERO, "wall", 0.0, 100.0),
    (HERO, "shield", 0.0, 27.0),
    (HERO, "sword", 0.0, 23.0),
    (HERO, "bread", 0.0, 100.0),
    (SQUIRE, "bread", 0.0, 100.0),
    (SQUIRE, "spear", 45.0, 100.0),
    (SQUIRE, "shield", 0.0, 100.0),
    (BONEGUARD, "helmet", 50.0, 100.0),
    (BONEGUARD, "sword", 50.0, 100.0),
    (BONEGUARD, "shield", 50.0, 100.0),
];

fn scene(who: usize, from: f32, to: f32, way: &[(f32, f32, f32, f32)], acts: Vec<(f32, Do)>) -> Scene {
    Scene { who, from, to, way: way.to_vec(), up: Vec::new(), acts }
}
/// Along the path on the hill.
fn along(keys: &[(f32, f32, f32)], side: f32) -> Vec<(f32, f32, f32, f32)> {
    let mut out = Vec::new();
    for w in keys.windows(2) {
        for i in 0..8 {
            let s = i as f32 / 8.0;
            let (t, z) = (w[0].0 + (w[1].0 - w[0].0) * s, w[0].1 + (w[1].1 - w[0].1) * s);
            out.push((t, path(z) + side, z, w[0].2));
        }
    }
    let last = keys[keys.len() - 1];
    out.push((last.0, path(last.1) + side, last.1, last.2));
    out
}

pub fn scenes() -> Vec<Scene> {
    use Clip::*;
    let mut all = vec![
        // 1. The hill.
        Scene {
            up: Vec::new(),
            ..scene(HERO, 0.0, 5.2, &along(&[(0.0, 11.6, 180.0), (5.2, 6.1, 180.0)], 0.0), vec![(0.0, Go)])
        },
        scene(HERO, 5.2, 7.7, &[(5.2, 0.0, 4.9, 180.0)], vec![(5.2, Play(Eat, 0.62, 0.12)), (6.9, Play(Eat, 0.82, 0.5))]),
        scene(HERO, 7.7, 10.7, &[(7.7, 0.1, 2.3, 180.0), (8.7, 0.05, 1.25, 180.0), (9.4, 0.05, 1.25, 180.0), (10.7, 0.0, -0.35, 180.0)], vec![(7.7, Go)]),
        scene(SQUIRE, 0.0, 5.2, &along(&[(0.0, 13.3, 180.0), (5.2, 8.0, 180.0)], 0.9), vec![(0.0, Go)]),
        scene(SQUIRE, 7.7, 10.7, &[(7.7, 1.35, 3.6, 190.0), (8.9, 0.95, 2.6, 190.0), (9.2, 0.95, 2.6, 250.0), (10.0, 0.95, 2.6, 250.0), (10.3, 0.95, 2.6, 190.0)], vec![(7.7, Go), (9.3, Round(Idle, 1.6))]),
        // 2. The corridor.
        scene(HERO, 10.7, 14.6, &[(10.7, 0.0, -6.6, 0.0), (14.6, 0.0, -2.45, 0.0)], vec![(10.7, Go)]),
        scene(SQUIRE, 10.7, 14.6, &[(10.7, 0.55, -9.4, 0.0), (12.6, 0.5, -7.5, 0.0), (13.2, 0.5, -7.3, -150.0), (13.8, 0.5, -7.2, -10.0), (14.6, 0.45, -6.2, 0.0)], vec![(10.7, Go)]),
        scene(HERO, 14.6, 17.8, &[(14.6, 1.9, 3.95, 100.0), (15.9, 3.2, 3.35, 110.0), (16.2, 3.2, 3.35, 75.0)], vec![(14.6, Go), (16.0, Play(Eat, 0.1, 0.75))]),
        scene(MOLD, 17.8, 20.4, &[(17.8, 1.72, -3.35, -60.0), (18.3, 1.72, -3.35, -40.0), (18.6, 1.12, -3.1, -20.0), (19.25, 1.12, -3.1, -10.0), (19.4, 0.9, -3.3, 170.0), (20.4, 0.3, -7.0, 186.0)], vec![(17.8, Round(Idle, 1.5)), (18.3, Go), (18.62, Round(Idle, 2.0)), (19.3, Go)]),
        // 3. The hall.
        scene(HERO, 20.4, 23.4, &[(20.4, 0.0, 9.9, 180.0), (22.7, 0.0, 7.45, 180.0), (22.95, 0.0, 7.45, 180.0), (23.2, 0.0, 7.4, 40.0)], vec![(20.4, Go), (22.75, Round(Idle, 1.4))]),
        scene(SQUIRE, 20.4, 23.4, &[(20.4, 0.2, 11.9, 180.0), (22.6, -0.6, 9.9, 180.0)], vec![(20.4, Go), (22.6, Play(Hit, 0.0, 0.8)), (23.1, Round(Idle, 2.0))]),
        scene(HERO, 23.4, 27.0, &[(23.4, 0.0, 5.3, 180.0), (24.4, 0.0, 5.3, 180.0), (24.9, 0.0, 5.3, 205.0), (25.6, 0.0, 5.3, 150.0), (26.6, 0.0, 5.3, 180.0)], vec![(23.4, Round(Idle, 1.0))]),
        scene(HERO, 27.0, 28.8, &[(27.0, 0.0, 4.3, 180.0), (28.0, 0.0, 4.3, 180.0), (28.8, 0.0, 3.6, 180.0)], vec![(27.0, Play(Cheer, 0.1, 0.8)), (28.1, Go)]),
        scene(HERO, 28.8, 30.8, &[(28.8, 0.0, 3.2, 180.0), (30.2, 0.0, 3.2, 180.0), (30.6, 0.0, 3.2, 150.0)], vec![(28.8, Round(Idle, 1.4)), (29.2, Play(AttackA, 0.05, 1.0)), (30.2, Round(Idle, 1.4))]),
        scene(HERO, 30.8, 33.4, &[(30.8, 0.0, 3.2, 150.0), (31.9, 0.0, 3.2, 150.0), (32.2, 0.0, 3.2, 232.0)], vec![(30.8, Round(Idle, 1.4)), (31.0, Play(AttackB, 0.0, 1.0)), (31.95, Play(AttackA, 0.0, 1.0)), (32.95, Round(Idle, 1.4))]),
        scene(HERO, 33.4, 36.4, &[(33.4, 0.0, 3.5, 230.0), (33.7, 0.0, 3.5, 180.0), (34.7, 0.0, 3.5, 180.0), (36.4, 0.0, 3.95, 180.0)], vec![(33.4, Round(Idle, 1.4)), (34.0, Play(Special, 0.0, 1.0)), (34.75, Play(Special, 0.75, 0.25))]),
        scene(HERO, 36.4, 38.4, &[(36.4, 0.1, 3.95, 200.0), (37.45, 0.1, 3.95, 230.0), (37.95, 0.75, 4.55, 230.0)], vec![(36.4, Round(Idle, 1.4)), (36.7, Play(Special, 0.1, 1.0)), (37.45, Play(Hit, 0.0, 0.5))]),
        scene(HERO, 38.4, 45.0, &[(38.4, 0.2, 4.4, 180.0)], vec![(38.4, Round(Idle, 1.3)), (42.1, Play(Death, 0.0, 0.8))]),
        scene(HERO, 47.4, 50.9, &[(47.4, 0.2, 4.4, 180.0), (49.3, 0.2, 4.4, 180.0), (50.9, 0.5, 2.7, 186.0)], vec![(47.4, Play(Death, 1.9, 0.0))]),
        // Those who live here.
        scene(BONEGUARD, 27.0, 28.8, &[(27.0, -0.9, -0.3, 0.0), (28.8, 0.0, 0.8, 0.0)], vec![(27.0, Go)]),
        scene(BONEGUARD, 28.8, 30.8, &[(28.8, 0.05, 1.75, 0.0)], vec![(28.8, Play(AttackA, 0.05, 1.0)), (29.62, Play(Death, 0.0, 1.0))]),
        scene(BONEGUARD, 30.8, 33.4, &[(30.8, 0.05, 1.75, 0.0)], vec![(30.8, Play(Death, 2.2, 0.0))]),
        scene(BONEGUARD, 38.4, 42.0, &[(38.4, -2.6, -0.6, 60.0)], vec![(38.4, Round(Idle, 1.0))]),
        scene(BONEGUARD, 47.4, 50.9, &[(47.4, -1.55, 3.1, 60.0), (48.0, -1.55, 3.1, 60.0), (48.4, -1.55, 3.1, 120.0), (49.4, -1.55, 3.1, 60.0)], vec![(47.4, Round(Idle, 1.0))]),
        scene(GOBLIN, 27.0, 28.8, &[(27.0, 2.0, 0.6, -10.0), (28.8, 1.8, 0.9, -20.0)], vec![(27.0, Round(Cheer, 1.0))]),
        Scene {
            up: vec![(31.43, 0.0), (31.65, 0.5), (31.95, 0.8), (32.25, 0.6), (32.5, 0.0)],
            ..scene(GOBLIN, 30.8, 33.4, &[(30.8, 2.6, -0.2, -30.0), (31.4, 0.75, 2.3, -35.0), (31.43, 0.75, 2.3, -35.0), (31.9, 1.2, 0.6, 140.0), (32.5, 1.7, -1.1, 325.0)], vec![(30.8, Go), (31.43, Play(Death, 0.1, 1.3))])
        },
        scene(GOBLIN, 38.4, 42.0, &[(38.4, 2.3, -0.4, -50.0)], vec![(38.4, Round(Idle, 1.3))]),
        scene(GOBLIN, 47.4, 50.9, &[(47.4, 1.9, 3.0, -50.0), (48.3, 1.9, 3.0, -50.0), (48.6, 1.9, 3.0, -110.0), (49.5, 1.9, 3.0, -50.0)], vec![(47.4, Round(Idle, 1.2))]),
        scene(GLOOP, 27.0, 28.8, &[(27.0, -2.4, 1.0, 40.0)], vec![(27.0, Round(Idle, 1.0))]),
        scene(GLOOP, 30.8, 33.4, &[(30.8, -2.1, 1.4, 50.0), (31.8, -1.25, 2.2, 50.0)], vec![(30.8, Go), (31.8, Play(AttackA, 0.0, 0.8)), (32.47, Play(Death, 0.0, 1.1))]),
        scene(GLOOP, 47.4, 50.9, &[(47.4, -2.3, 4.6, 95.0)], vec![(47.4, Round(Idle, 1.0))]),
        scene(HOUND, 27.0, 28.8, &[(27.0, 0.9, -2.0, -8.0)], vec![(27.0, Round(Idle, 1.2))]),
        scene(HOUND, 33.4, 36.4, &[(33.4, 0.5, -3.2, 0.0), (34.0, 0.2, -0.7, 0.0)], vec![(33.4, Go), (34.0, Play(Special, 0.0, 1.0))]),
        scene(HOUND, 47.4, 50.9, &[(47.4, 0.9, 1.2, -6.0)], vec![(47.4, Round(Idle, 1.0))]),
        scene(GRAVEL, 27.0, 28.8, &[(27.0, -2.0, -2.4, 15.0)], vec![(27.0, Round(Idle, 1.0))]),
        scene(GRAVEL, 36.4, 38.4, &[(36.4, -1.35, 2.35, 45.0)], vec![(36.4, Play(Special, 0.15, 1.0))]),
        scene(GRAVEL, 47.4, 50.9, &[(47.4, -1.3, 1.1, 22.0)], vec![(47.4, Round(Idle, 1.0))]),
        scene(KNIGHT, 38.4, 41.0, &[(38.4, 0.0, -4.7, 0.0), (41.0, 0.0, -2.3, 0.0)], vec![(38.4, Go)]),
        scene(KNIGHT, 41.0, 42.15, &[(41.0, -0.3, 1.75, 8.0)], vec![(41.0, Play(AttackA, 0.0, 1.0))]),
        scene(KNIGHT, 42.15, 45.0, &[(42.15, -0.3, 1.75, 8.0)], vec![(42.15, Play(AttackA, 1.15, 0.6))]),
        scene(KNIGHT, 47.4, 50.9, &[(47.4, 0.15, -0.5, 0.0)], vec![(47.4, Round(Idle, 1.0))]),
        scene(MOLD, 47.4, 50.9, &[(47.4, 4.2, 3.4, -90.0), (48.9, 0.35, 3.3, -80.0), (49.2, 0.25, 3.15, 10.0), (49.3, 0.25, 3.15, 10.0), (50.9, 0.5, 1.45, 6.0)], vec![(47.4, Go), (49.3, Round(Work, 1.0))]),
        // He sees all of it, through the bars.
        scene(SQUIRE, 30.8, 33.4, &[(30.8, -0.75, 9.8, 180.0)], vec![(30.8, Round(Idle, 2.0))]),
        scene(SQUIRE, 45.0, 47.4, &[(45.0, 0.1, 9.75, 180.0), (46.6, 0.1, 9.7, 180.0), (46.8, 0.1, 9.7, 10.0), (47.4, 0.2, 11.9, 0.0)], vec![(45.0, Round(Idle, 1.6)), (45.9, Play(Work, 0.0, 1.0)), (46.65, Go)]),
        // 4. The cells.
        scene(BONEGUARD, 50.9, 55.0, &[(50.9, 0.0, -0.4, 10.0), (52.9, 0.0, -0.4, 20.0), (53.3, 0.0, -0.4, 62.0), (54.2, 0.0, -0.4, 20.0)], vec![(50.9, Play(Spawn, 0.0, 1.0)), (53.0, Round(Idle, 1.0))]),
        scene(MOLD, 50.9, 55.0, &[(50.9, 3.0, 1.0, -110.0), (51.9, 3.0, 1.0, -110.0), (53.1, 0.95, 0.0, -115.0)], vec![(50.9, Round(Idle, 1.0)), (51.9, Go), (53.1, Round(Idle, 1.4)), (54.1, Round(Cheer, 1.2))]),
        // 5. Out.
        scene(SQUIRE, 55.0, END + 1.0, &along(&[(55.0, -2.6, 0.0), (55.7, 0.0, 0.0), (END + 1.0, 17.6, 0.0)], 0.0), vec![(55.0, Go)]),
    ];
    all.sort_by_key(|s| s.who);
    all
}

/// Where a thing or a light is.
#[derive(Clone, Copy, Debug)]
pub enum Where {
    /// In the set, turned by degrees round y, x and z, and so large.
    At(Vec3, Vec3, f32),
    /// With a bone; `at` is measured along the figure and not along the bone, unless it is `fixed` to it.
    On { who: usize, bone: &'static str, at: Vec3, turn: Vec3, size: f32, fixed: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Torch,
    Flame,
    Map,
    Coin,
    LeafLeft,
    LeafRight,
    LeafLeftDawn,
    LeafRightDawn,
    Gate,
    Eyes(u8),
    Fire(u8),
    Helmet,
    Cape,
    Pick,
}
/// Where the eyes are, their colour, and when they open.
const EYES: [(Vec3, u32, f32, f32); 9] = [
    (Vec3::new(-1.7, 1.0, -0.4), 0xFFD83A, 23.8, 0.95),
    (Vec3::new(2.2, 0.8, 0.4), 0x7CFF6A, 24.5, 0.9),
    (Vec3::new(-0.75, 1.42, -1.5), 0xFF4A30, 25.1, 1.0),
    (Vec3::new(1.05, 1.2, -1.8), 0xFF9A2A, 25.6, 1.15),
    (Vec3::new(0.4, 0.98, -1.95), 0xFF9A2A, 25.75, 1.05),
    (Vec3::new(1.7, 1.02, -1.95), 0xFF9A2A, 25.9, 1.05),
    (Vec3::new(-2.9, 2.2, -3.0), 0x8AD0FF, 26.2, 1.7),
    (Vec3::new(3.6, 1.5, -3.4), 0xFF4A30, 26.4, 1.1),
    (Vec3::new(-0.1, 2.5, -6.2), 0x5CFF9A, 26.6, 1.7),
];
pub fn things() -> Vec<Thing> {
    use Thing::*;
    let mut all = vec![Torch, Flame, Map, Coin, LeafLeft, LeafRight, LeafLeftDawn, LeafRightDawn, Gate, Helmet, Cape, Pick];
    all.extend((0..EYES.len() as u8).map(Eyes));
    all.extend((0..4).map(Fire));
    all
}

/// Her torch goes out here.
const OUT: f32 = 44.1;
const LYING: Vec3 = Vec3::new(-0.95, 0.07, 5.15);
const HAND: Vec3 = Vec3::new(0.02, 0.12, 0.1);

fn door(t: f32) -> f32 {
    104.0 * smooth((t - 8.2) / 1.5) + 2.5 * (t * 5.0).sin() * (-(t - 9.6).max(0.0)).exp() * smooth((t - 9.2) / 0.4)
}
/// Falls, slides under the gate, and is gone with the squire.
fn sheet(t: f32) -> Vec3 {
    if t < 45.0 {
        let s = ((t - 42.5) / 2.3).clamp(0.0, 1.0);
        let swing = (1.0 - s) * 0.42 * (t * 5.2).sin();
        v(0.55 + swing, 2.1 * (1.0 - s).powf(0.8) + 0.03, 4.9 + 0.7 * s)
    } else {
        let s = smooth((t - 45.0) / 0.95);
        v(0.45 - 0.35 * s, 0.04 + 0.1 * (s * 3.1).sin(), 6.6 + 2.65 * s)
    }
}

impl Thing {
    pub fn build(self) -> Parts {
        use Thing::*;
        match self {
            Torch => shapes::torch(),
            Flame | Fire(_) => shapes::flame(),
            Map => shapes::map(),
            Coin => shapes::coin(),
            LeafLeft | LeafRight | LeafLeftDawn | LeafRightDawn => Model::DoorLeaf(DoorKind::Wood).build(),
            Gate => shapes::portcullis(),
            Eyes(i) => shapes::eyes(EYES[usize::from(i)].1),
            Helmet => shapes::helmet(),
            Cape => shapes::cape(),
            Pick => shapes::pick(),
        }
    }

    /// `None`: not in the picture.
    pub fn place(self, t: f32) -> Option<Where> {
        use Thing::*;
        let still = Vec3::ZERO;
        let hero = |bone, at, turn, size| Some(Where::On { who: HERO, bone, at, turn, size, fixed: false });
        match self {
            Torch if t < 27.0 => hero("hand_l", HAND, v(0.0, 8.0, -6.0), 1.0),
            Torch if t < 50.9 => Some(Where::At(LYING, v(55.0, 90.0, 0.0), 1.0)),
            Flame if t < 27.0 => hero("hand_l", HAND + FLAME, still, 0.55 * lick(t, 0)),
            Flame if t < OUT => Some(Where::At(LYING + v(0.34, 0.02, 0.24), still, 0.6 * lick(t, 0) * (1.0 - 0.85 * smooth((t - 42.8) / 1.2)))),
            Map if (3.0..7.7).contains(&t) => hero("hand_r", v(-0.02, 0.12, 0.14), v(202.0, -42.0, 4.0), 1.25),
            Map if (42.5..46.35).contains(&t) => {
                let flat = if t < 44.8 { v(t * 130.0, -90.0 + 34.0 * (t * 5.2).cos(), 0.0) } else { v(200.0, -88.0, 0.0) };
                Some(Where::At(sheet(t), flat, 1.05))
            }
            Map if (46.35..47.4).contains(&t) || t >= 55.0 => {
                Some(Where::On { who: SQUIRE, bone: "hand_r", at: v(0.0, 0.04, 0.12), turn: v(200.0, -20.0 + 14.0 * (t * 19.0).sin(), 12.0), size: 1.15, fixed: false })
            }
            Coin if (16.05..17.5).contains(&t) => hero("hand_r", v(0.03, 0.08, 0.05), v(30.0, 70.0, 0.0), 1.0),
            LeafLeft if t < 10.7 => Some(Where::At(v(-0.81, 0.05, -0.15), v(door(t), 0.0, 0.0), 1.04)),
            LeafRight if t < 10.7 => Some(Where::At(v(0.81, 0.05, -0.15), v(180.0 - 0.94 * door(t), 0.0, 0.0), 1.04)),
            LeafLeftDawn if t >= 55.0 => Some(Where::At(v(-0.81, 0.05, -0.15), v(112.0, 0.0, 0.0), 1.04)),
            LeafRightDawn if t >= 55.0 => Some(Where::At(v(0.81, 0.05, -0.15), v(66.0, 0.0, 0.0), 1.04)),
            Gate if (20.4..50.9).contains(&t) => {
                let fall = ((t - 22.35) / 0.3).clamp(0.0, 1.0);
                let hop = 0.09 * (-(t - 22.65) * 9.0).exp() * ((t - 22.65) * 22.0).sin().abs() * f32::from(t > 22.65);
                Some(Where::At(v(0.0, 2.75 * (1.0 - fall * fall) + hop, 8.75), still, 1.0))
            }
            Eyes(i) if (23.4..27.0).contains(&t) => {
                let (at, _, opens, size) = EYES[usize::from(i)];
                let nr = u32::from(i);
                // They open, and blink now and then.
                let open = smooth((t - opens) / 0.12);
                let blink = (t * 0.7 + 3.0 * chance(11, nr)).fract();
                let wide = open * if t > opens + 0.5 && blink < 0.06 { 0.08 } else { 1.0 };
                let at = at + v(0.03 * (t * 1.3 + i as f32).sin(), 0.02 * (t * 1.7 + i as f32).cos(), 0.0);
                (wide > 0.02).then_some(Where::At(at, v(0.0, 0.0, 4.0 * (i as f32).sin()), size * wide))
            }
            Fire(i) if (27.0..50.9).contains(&t) => {
                let (x, z) = FIRES[usize::from(i)];
                let up = smooth((t - 27.0) / 0.25);
                Some(Where::At(v(x, 1.05, z), v(f32::from(i) * 70.0, 0.0, 0.0), 1.9 * up * lick(t, u32::from(i) + 1)))
            }
            Helmet if (50.9..55.0).contains(&t) => {
                Some(Where::On { who: BONEGUARD, bone: "head", at: v(0.0, 0.03, 0.0), turn: still, size: 1.0, fixed: true })
            }
            Cape if (50.9..55.0).contains(&t) => {
                Some(Where::On { who: BONEGUARD, bone: "chest", at: v(0.0, 0.24, 0.0), turn: still, size: 1.0, fixed: true })
            }
            Pick if (51.8..53.6).contains(&t) => {
                Some(Where::On { who: MOLD, bone: "hand_r", at: v(0.0, 0.16, 0.1), turn: v(0.0, 14.0, 0.0), size: 0.95, fixed: false })
            }
            Pick if (53.6..55.0).contains(&t) => {
                Some(Where::On { who: BONEGUARD, bone: "hand_r", at: v(0.0, 0.1, 0.06), turn: v(0.0, 10.0, 8.0), size: 1.0, fixed: false })
            }
            _ => None,
        }
    }
}
/// A flame's size from moment to moment.
fn lick(t: f32, nr: u32) -> f32 {
    let p = nr as f32 * 2.1;
    1.0 + 0.09 * (t * 13.0 + p).sin() + 0.07 * (t * 21.0 + p * 1.7).sin()
}

pub struct Lamp {
    pub at: Where,
    pub ink: [f32; 3],
    /// Thousands of lumens.
    pub power: f32,
    pub range: f32,
    /// Looks at this point of the set, with this half angle.
    pub cone: Option<(Vec3, f32)>,
}
const WARM: [f32; 3] = [1.0, 0.56, 0.22];
const COLD: [f32; 3] = [0.42, 0.6, 1.0];
const GREEN: [f32; 3] = [0.24, 1.0, 0.5];

pub fn lamps(t: f32, calm: bool) -> Vec<Lamp> {
    let still = Vec3::ZERO;
    let flicker = |nr: u32| if calm { 1.0 } else { lick(t, nr) };
    let at = |p: Vec3| Where::At(p, still, 1.0);
    let point = |p: Vec3, ink: [f32; 3], power: f32, range: f32| Lamp { at: at(p), ink, power, range, cone: None };
    let spot = |from: Vec3, to: Vec3, half: f32, ink: [f32; 3], power: f32| Lamp { at: at(from), ink, power, range: 30.0, cone: Some((to, half)) };
    let mut all = Vec::new();
    let torch = |power: f32| Lamp {
        at: Where::On { who: HERO, bone: "hand_l", at: HAND + FLAME + v(0.0, 0.18, 0.12), turn: still, size: 1.0, fixed: false },
        ink: WARM,
        power: power * flicker(0),
        range: 13.0,
        cone: None,
    };
    if t < 10.7 {
        all.push(torch(78.0));
        all.push(point(v(1.02, 1.85, 0.75), WARM, 34.0 * flicker(3), 7.0));
        // From inside, when the door opens.
        all.push(point(v(0.0, 1.5, -1.9), [1.0, 0.42, 0.16], 210.0 * smooth((t - 8.3) / 1.2) * flicker(2), 10.0));
        if t >= 5.2 {
            all.push(point(v(-1.4, 2.6, 3.0), COLD, 60.0, 7.0));
        }
    } else if t < 20.4 {
        all.push(torch(135.0));
        if t < 14.6 {
            all.push(point(v(-0.9, 2.3, 7.5), COLD, 40.0, 12.0));
            all.push(point(v(0.0, 1.8, -13.0), [0.4, 0.5, 1.0], 90.0, 9.0));
        } else if t < 17.8 {
            all.push(point(v(4.6, 1.9, 3.4), [1.0, 0.72, 0.26], 110.0, 6.0));
            all.push(point(v(5.6, 0.9, 5.3), [1.0, 0.72, 0.26], 40.0, 4.0));
        } else {
            all.push(point(v(-0.7, 1.9, -2.2), [1.0, 0.66, 0.34], 95.0 * flicker(1), 8.0));
            all.push(point(v(0.2, 2.0, -9.0), [0.4, 0.5, 1.0], 90.0, 9.0));
        }
    } else if t < 50.9 {
        if t < 27.0 {
            all.push(torch(110.0));
            // What little falls through the gate.
            all.push(point(v(0.0, 2.2, 11.4), COLD, 120.0, 9.0));
        } else {
            let left = 1.0 - smooth((t - 42.8) / 1.3);
            all.push(point(LYING + v(0.3, 0.45, 0.2), WARM, 60.0 * flicker(0) * left, 9.0));
            let up = smooth((t - 27.0) / 0.3);
            // They sink while she lies there.
            let low = 1.0 - 0.72 * smooth((t - 42.4) / 1.6) * (1.0 - smooth((t - 47.2) / 0.3));
            // And shrink from him.
            let low = low * (1.0 - 0.75 * smooth((t - 38.2) / 0.3) * (1.0 - smooth((t - 41.0) / 0.2)));
            for (nr, (x, z)) in FIRES.into_iter().enumerate() {
                all.push(point(v(x * 0.94, 1.9, z), WARM, 260.0 * up * low * flicker(nr as u32 + 1), 15.0));
            }
            if t < 47.4 && t > 42.15 {
                all.push(spot(v(1.2, 6.0, 8.4), v(0.0, 0.2, 4.6), 0.42, [0.7, 0.8, 1.0], 900.0));
            } else {
                all.push(spot(v(-3.5, 5.6, 8.0), v(0.0, 0.8, 1.6), 0.6, [1.0, 0.86, 0.7], 1300.0 * up * low));
            }
        }
        if (30.8..33.4).contains(&t) {
            all.push(spot(v(1.8, 4.6, -3.4), v(0.0, 1.0, 3.2), 0.5, [1.0, 0.84, 0.66], 900.0));
            all.push(point(v(-0.4, 2.3, 10.4), COLD, 150.0, 9.0));
        }
        if (34.9..36.4).contains(&t) {
            all.push(point(v(0.4, 1.4, 1.7), [1.0, 0.45, 0.12], 420.0 * flicker(5) * smooth((t - 34.9) / 0.15), 12.0));
        }
        if (38.4..42.15).contains(&t) {
            all.push(point(v(0.0, 0.5, if t < 41.0 { -3.6 + (t - 38.4) * 0.9 } else { 1.9 }), GREEN, 190.0, 8.0));
            all.push(spot(v(0.6, 5.5, -9.0), v(0.0, 1.4, -4.0), 0.5, GREEN, 1700.0));
        }
        if t >= 45.0 && t < 47.4 {
            all.push(point(v(0.4, 2.3, 10.6), COLD, 190.0, 9.0));
        }
    } else if t < 55.0 {
        all.push(spot(v(-1.6, 3.2, 3.6), v(0.0, 0.7, -0.4), 0.5, [1.0, 0.8, 0.56], 420.0));
        all.push(point(v(-2.5, 1.3, -1.4), WARM, 75.0 * flicker(1), 8.0));
        all.push(spot(v(-0.9, 3.2, -2.2), v(0.1, 0.4, -0.2), 0.6, COLD, 520.0));
        all.push(point(v(2.8, 1.9, 2.4), WARM, 80.0 * flicker(2), 8.0));
        // The Ember has a hand in it.
        let glow = smooth((t - 51.0) / 0.4) * (1.0 - smooth((t - 52.6) / 0.8));
        all.push(point(v(0.0, 0.5, 0.1), GREEN, 110.0 * glow, 5.0));
    } else {
        all.push(point(v(0.0, 1.4, -1.9), WARM, 60.0 * flicker(1), 6.0));
    }
    all
}

/// Moon or sun, haze, and the light that comes from nowhere.
pub struct Air {
    pub haze: [f32; 3],
    pub near: f32,
    pub far: f32,
    pub fill: f32,
    /// From where, colour, lux.
    pub sky: (Vec3, [f32; 3], f32),
}
pub fn air(t: f32, set: Set) -> Air {
    match set {
        Set::Hill => Air {
            haze: [0.02, 0.026, 0.06],
            near: 14.0,
            far: 330.0,
            fill: 320.0,
            sky: (v(1.0, 1.15, -1.0), [0.55, 0.7, 1.0], 2100.0),
        },
        Set::Dawn => Air {
            haze: [0.62, 0.36, 0.3],
            near: 10.0,
            far: 420.0,
            fill: 980.0,
            sky: (v(0.35, 0.42, 1.0), [1.0, 0.66, 0.42], 5600.0),
        },
        Set::Corridor => Air { haze: [0.006, 0.005, 0.01], near: 4.0, far: 17.0, fill: 130.0, sky: (Vec3::Y, [1.0; 3], 0.0) },
        Set::Hall => {
            let lit = smooth((t - 27.0) / 0.3);
            Air { haze: [0.005, 0.004, 0.009], near: 7.0, far: 20.0 + 14.0 * lit, fill: 40.0 + 230.0 * lit * if (38.4..41.0).contains(&t) { 0.4 } else { 1.0 }, sky: (Vec3::Y, [1.0; 3], 0.0) }
        }
        Set::Cells => Air { haze: [0.006, 0.007, 0.012], near: 6.0, far: 26.0, fill: 320.0, sky: (Vec3::Y, [1.0; 3], 0.0) },
    }
}

/// Key of a text, from and to.
pub const LINES: [(&str, f32, f32); 5] = [
    ("film.hero", 1.0, 4.9),
    ("film.coin", 16.2, 18.6),
    ("film.form", 48.0, 50.7),
    ("film.stayed", 52.3, 54.9),
    ("film.home", 55.7, 58.9),
];

/// Second, how much the camera is shaken.
pub const JOLTS: [(f32, f32); 6] = [(22.65, 0.05), (29.66, 0.03), (31.43, 0.04), (37.4, 0.13), (42.05, 0.1), (43.0, 0.02)];
/// A blow that is not shown.
pub const BLINK: (f32, f32) = (42.0, 42.15);

/// Second, what, where in the set, which way, how large.
pub fn puffs() -> Vec<(f32, Kind, Vec3, Vec3, f32)> {
    let up = Vec3::Y;
    let mut all = vec![
        (8.3, Kind::Dust, v(0.0, 0.1, 0.0), up, 0.5),
        (16.35, Kind::Glitter, v(3.35, 1.0, 4.2), up, 0.5),
        (22.65, Kind::Dust, v(0.0, 0.1, 8.75), up, 1.3),
        (22.66, Kind::Sparks, v(0.6, 0.15, 8.6), up, 0.6),
        (29.22, Kind::Sparks, v(0.05, 1.2, 2.6), v(0.3, 0.5, 0.0), 0.7),
        (29.66, Kind::Bones, v(0.05, 1.0, 1.8), up, 1.1),
        (31.43, Kind::Sparks, v(0.6, 1.0, 2.5), v(0.6, 0.4, -0.6), 0.9),
        (32.5, Kind::Dust, v(1.7, 0.1, -1.1), up, 0.8),
        (32.47, Kind::Slime, v(-1.0, 0.7, 2.4), v(-0.7, 0.4, -0.3), 1.2),
        (37.4, Kind::Shock, v(-0.35, 0.05, 3.35), up, 1.0),
        (42.93, Kind::Sparks, v(0.95, 0.1, 4.1), up, 0.35),
        (43.3, Kind::Dust, v(0.2, 0.1, 5.2), up, 1.0),
        (49.35, Kind::Dust, v(0.3, 0.1, 3.6), up, 0.5),
        (51.0, Kind::Straw, v(0.0, 0.25, -0.4), up, 0.7),
        (51.9, Kind::Straw, v(0.0, 0.3, -0.4), up, 1.2),
        (52.0, Kind::Ghost, v(0.0, 0.1, -0.4), up, 0.8),
        (52.4, Kind::Dust, v(0.0, 0.1, -0.4), up, 0.7),
        (53.6, Kind::Glitter, v(0.4, 1.0, -0.2), up, 0.5),
    ];
    for (x, z) in FIRES {
        all.push((27.02, Kind::Flare, v(x, 1.1, z), up, 1.0));
    }
    for i in 0..6 {
        all.push((OUT + 0.22 * i as f32, Kind::Smoke, LYING + v(0.34, 0.08, 0.24), up, 1.0));
        all.push((38.5 + 0.45 * i as f32, Kind::Ghost, v(0.0, 0.05, -6.0 + 0.5 * i as f32), up, 1.2));
    }
    // Feet that are glad to be out.
    for i in 0..9 {
        let t = 55.7 + 0.33 * i as f32;
        let z = 17.6 * (t - 55.7) / (END + 1.0 - 55.7);
        all.push((t, Kind::Dust, v(path(z), 0.05, z), up, 0.35));
    }
    all
}

/// What is sent in every frame: fire from three mouths, embers from a torch.
pub fn streams(t: f32) -> Vec<(Kind, Where, Vec3, f32)> {
    let still = Vec3::ZERO;
    let mut all = Vec::new();
    if (34.95..36.35).contains(&t) {
        for (nr, x, y) in [(0u32, 0.0, 1.16), (1, -0.66, 0.94), (2, 0.66, 0.98)] {
            if t < 34.95 + 0.14 * nr as f32 {
                continue;
            }
            let from = v(0.2 + x, y, 0.35);
            all.push((Kind::Breath, Where::At(from, still, 1.0), (v(0.0, 0.5, 3.5) - from).normalize(), 4.1));
        }
    }
    if t < 27.0 {
        all.push((Kind::Embers, Where::On { who: HERO, bone: "hand_l", at: HAND + FLAME + v(0.0, 0.1, 0.0), turn: still, size: 1.0, fixed: false }, Vec3::Y, 0.7));
    } else if t < 42.8 {
        all.push((Kind::Embers, Where::At(LYING + v(0.34, 0.15, 0.24), still, 1.0), Vec3::Y, 0.6));
    }
    all
}

/// Second, sound, loudness, pitch.
pub fn noises() -> Vec<(f32, Cue, f32, f32)> {
    use Throat::*;
    let mut all = vec![
        (0.3, Cue::Horn, 0.35, 0.7),
        (5.4, Cue::Page, 0.8, 1.0),
        (6.9, Cue::Page, 0.5, 1.2),
        (8.2, Cue::Creak, 1.0, 0.8),
        (9.6, Cue::Rumble, 0.35, 1.0),
        (11.8, Cue::Drip, 0.5, 1.0),
        (13.3, Cue::Drip, 0.4, 0.8),
        (16.1, Cue::Coins, 0.8, 1.1),
        (17.0, Cue::Chime, 0.5, 1.2),
        (18.5, Cue::Say(Squeak), 0.6, 1.1),
        (19.3, Cue::Giggle, 0.6, 1.1),
        (22.35, Cue::Bars, 1.0, 0.8),
        (22.65, Cue::Thud, 1.0, 0.7),
        (22.9, Cue::Rumble, 0.5, 0.8),
        (26.8, Cue::Hiss, 0.5, 0.7),
        (27.0, Cue::Fire, 1.0, 0.9),
        (27.3, Cue::Say(Roar), 0.7, 0.9),
        (28.9, Cue::Swing, 0.6, 1.0),
        (29.22, Cue::Clang, 0.9, 1.0),
        (29.45, Cue::Swing, 0.8, 0.9),
        (29.66, Cue::Bones, 1.0, 1.0),
        (31.2, Cue::Say(Chitter), 0.7, 1.1),
        (31.43, Cue::Clang, 1.0, 0.8),
        (31.5, Cue::Say(Squeak), 0.8, 1.2),
        (32.2, Cue::Swing, 0.8, 1.0),
        (32.47, Cue::Splat, 1.0, 0.9),
        (32.5, Cue::Thud, 0.6, 1.1),
        (33.5, Cue::Say(Roar), 1.0, 0.8),
        (34.95, Cue::Fire, 1.0, 0.8),
        (35.6, Cue::Fire, 0.9, 0.7),
        (36.6, Cue::Heave, 0.9, 0.7),
        (37.4, Cue::Blast, 1.0, 0.8),
        (37.42, Cue::Say(Stone), 0.8, 0.8),
        (38.6, Cue::Gong, 0.8, 0.6),
        (39.0, Cue::Thud, 0.6, 0.5),
        (40.2, Cue::Thud, 0.7, 0.5),
        (41.6, Cue::Swing, 1.0, 0.6),
        (42.02, Cue::Clang, 1.0, 0.6),
        (42.93, Cue::Clang, 0.7, 1.5),
        (43.15, Cue::Clang, 0.35, 1.8),
        (43.3, Cue::Thud, 0.8, 0.8),
        (44.1, Cue::Hiss, 0.7, 1.0),
        (45.1, Cue::Page, 0.6, 0.9),
        (46.35, Cue::Page, 0.9, 1.2),
        (48.1, Cue::Say(Grumble), 0.6, 1.0),
        (48.6, Cue::Say(Squeak), 0.6, 0.9),
        (49.4, Cue::Heave, 0.6, 1.3),
        (51.0, Cue::Heart, 0.7, 0.8),
        (51.9, Cue::Bones, 0.9, 1.1),
        (53.6, Cue::Pick, 0.7, 1.0),
        (54.15, Cue::Giggle, 0.7, 1.0),
        (55.1, Cue::Creak, 0.7, 1.3),
        (56.2, Cue::Page, 0.6, 1.2),
        (57.2, Cue::Won, 0.6, 1.0),
    ];
    // Each pair of eyes a drop of a bell, lower and lower.
    for (nr, (_, _, opens, _)) in EYES.iter().enumerate() {
        all.push((*opens, Cue::Chime, 0.4, 0.9 - 0.06 * nr as f32));
    }
    all
}
