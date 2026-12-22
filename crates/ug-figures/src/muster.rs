//! For looking: all kinds in rows on a lit floor far from the map, everybody doing the same. `--shots muster:<what>:<part>:<row>` of
//! the program asks for it; in the game nobody does.

use crate::{
    actor::{Actor, enter},
    cast::{Cast, Role},
    choice::{CLIPS, Clip, Want},
    flesh::Skin,
};
use bevy::prelude::*;
use ug_contract::KindId;
use ug_shape::{Shape, ink, shade};
use ug_view::{Game, Mode, Paints};

/// `what`: a clip, or `struck`, `cold`, `grey`, `faint`, `lit`. `part`: how far into the clip, 0 to 1. `row`: 1 to 4 for only nine of them, close.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Muster {
    pub what: Option<String>,
    pub part: f32,
    pub row: usize,
}
#[derive(Component)]
pub struct Stands(pub KindId);
#[derive(Component)]
pub struct Floor;

const PLACE: Vec3 = Vec3::new(0.0, 0.0, -400.0);
const IN_ROW: usize = 9;
const STEP: Vec2 = Vec2::new(2.7, 3.6);

impl Muster {
    /// Where the camera stands for it: focus, metres, yaw, pitch. The lower third of the picture is under the panels.
    pub fn stand(&self) -> (Vec3, f32, f32, f32) {
        if self.row == 0 { (PLACE + Vec3::new(0.0, 0.0, 2.6), 21.5, 0.0, 0.62) } else { (PLACE + Vec3::new(0.0, -0.3, 1.6), 11.5, 0.0, 0.42) }
    }
    fn place(&self, nr: usize) -> Option<Vec3> {
        if self.row == 0 {
            return Some(Vec3::new((nr % IN_ROW) as f32 - 4.0, 0.0, (nr / IN_ROW) as f32 - 1.5) * Vec3::new(STEP.x, 0.0, STEP.y));
        }
        let i = nr.checked_sub((self.row - 1) * IN_ROW).filter(|i| *i < IN_ROW)?;
        Some(if i < 5 { Vec3::new((i as f32 - 2.0) * 3.1, 0.0, -2.0) } else { Vec3::new((i as f32 - 6.5) * 3.1, 0.0, 1.4) })
    }
}

pub fn stand(
    mut commands: Commands,
    muster: Res<Muster>,
    game: Res<Game>,
    mode: Res<Mode>,
    cast: Res<Cast>,
    paints: Res<Paints>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut there: Query<(&Stands, &mut Actor, &mut Visibility, &mut Transform), Without<Floor>>,
    mut floor: Query<&mut Visibility, With<Floor>>,
) {
    let what = muster.what.as_deref().filter(|_| *mode != Mode::Title);
    let wish = if what.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut floor {
        v.set_if_neq(wish);
    }
    for (stands, mut actor, mut v, mut at) in &mut there {
        let place = muster.place(usize::from(stands.0.0)).filter(|_| what.is_some());
        v.set_if_neq(if place.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        actor.awake = place.is_some();
        if let Some(place) = place {
            at.translation = PLACE + place;
        }
    }
    let Some(what) = what else { return };
    if floor.is_empty() {
        commands.spawn((Floor, Transform::from_translation(PLACE), Visibility::default())).with_children(|s| {
            s.spawn((Mesh3d(meshes.add(ug_view::mesh(slabs()))), MeshMaterial3d(paints.solid.clone()), Transform::default()));
            for x in [-9.0, 0.0, 9.0] {
                s.spawn((
                    PointLight { color: Color::srgb(1.0, 0.72, 0.42), intensity: 90_000.0, range: 13.0, radius: 0.1, ..default() },
                    Transform::from_xyz(x, 3.4, 1.0),
                ));
            }
        });
    }
    for nr in 0..game.rules.kinds.len() {
        let kind = KindId(nr as u8);
        if there.iter().any(|(s, ..)| s.0 == kind) {
            continue;
        }
        if cast.part(kind).is_some_and(|p| !matches!(p.role, Role::Missing))
            && let Some(e) = enter(&mut commands, &cast, &paints, kind, nr as u32 * 13, Transform::from_translation(PLACE))
        {
            commands.entity(e).insert(Stands(kind));
        }
    }
    let clip = CLIPS.iter().position(|c| *c == what).map_or(Clip::Idle, |i| ALL[i]);
    let skin = match what {
        "struck" => Skin { flash: 0.8, ..default() },
        "cold" => Skin { cold: 1.0, ..default() },
        "grey" => Skin { grey: 0.9, ..default() },
        "faint" => Skin { faint: true, ..default() },
        "lit" => Skin { lit: 1.0, ..default() },
        _ => Skin::default(),
    };
    for (stands, mut actor, ..) in &mut there {
        let long = cast.part(stands.0).map_or(1.0, |p| p.gait.long(clip));
        actor.want = match clip {
            Clip::Idle | Clip::Walk | Clip::Run | Clip::Sleep | Clip::Eat | Clip::Work | Clip::Carried | Clip::Cheer => Want::round(clip, 1.0),
            _ => Want::at(clip, 1, muster.part * long),
        };
        actor.skin = skin;
    }
}
const ALL: [Clip; 14] = [
    Clip::Idle,
    Clip::Walk,
    Clip::Run,
    Clip::AttackA,
    Clip::AttackB,
    Clip::Special,
    Clip::Hit,
    Clip::Death,
    Clip::Sleep,
    Clip::Eat,
    Clip::Work,
    Clip::Carried,
    Clip::Cheer,
    Clip::Spawn,
];

/// Slabs of a metre, so that sizes can be read.
fn slabs() -> Shape {
    let mut s = Shape::default();
    for x in -15..15 {
        for z in -9..10 {
            let (x0, z0) = (x as f32 + 0.02, z as f32 + 0.02);
            let c = shade(ink(0x6E6272), if (x + z) % 2 == 0 { 0.85 } else { 0.7 });
            let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            s.quad([p(x0, z0 + 0.96), p(x0 + 0.96, z0 + 0.96), p(x0 + 0.96, z0), p(x0, z0)], c);
        }
    }
    s
}
