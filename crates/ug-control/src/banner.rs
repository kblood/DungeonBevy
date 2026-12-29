//! The rally flag of each keeper, where he planted it.

use bevy::{light::NotShadowCaster, prelude::*};
use ug_contract::{COLOURS, Keeper, OWNERS};
use ug_shape::{Shape, ink, shade};
use ug_view::{Game, Glow, Mode, Paints, middle};

#[derive(Component)]
pub(crate) struct Banner(usize);
/// The part that moves in the draught.
#[derive(Component)]
pub(crate) struct Cloth;

fn pole() -> Shape {
    let (wood, gold) = (ink(0x7A4E2A), ink(0xF2C14E));
    let mut s = Shape::default();
    s.taper(Vec3::ZERO, Vec3::Y * 0.14, 0.26, 0.16, 8, ink(0x6E6470));
    s.taper(Vec3::Y * 0.1, Vec3::Y * 2.7, 0.055, 0.04, 7, wood);
    s.ball(Vec3::Y * 2.76, Vec3::splat(0.09), 8, gold);
    s.taper(Vec3::Y * 2.5, Vec3::new(0.0, 2.5, 0.9), 0.025, 0.02, 5, wood);
    s
}
/// Hangs from the cross-bar along +z, both sides visible.
fn cloth(colour: u32) -> Shape {
    let mut s = Shape::default();
    let c = ink(colour);
    let at = |z: f32, y: f32, x: f32| Vec3::new(x, y, z);
    let bulge = |k: f32| (k * std::f32::consts::PI).sin() * 0.09;
    for i in 0..4 {
        let (a, b) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
        let (ya, yb) = (-1.1 * a, -1.1 * b);
        let ink = shade(c, 1.05 - 0.25 * a);
        let front = [at(0.05, ya, bulge(a)), at(0.05, yb, bulge(b)), at(0.85, yb, bulge(b)), at(0.85, ya, bulge(a))];
        let back = [front[3], front[2], front[1], front[0]];
        s.quad(front, ink);
        s.quad(back.map(|p| p - Vec3::X * 0.015), ink);
    }
    // Two tails, and a light stripe under the bar.
    for z in [0.05, 0.45] {
        let tail = [at(z, -1.1, 0.0), at(z + 0.2, -1.4, 0.02), at(z + 0.4, -1.1, 0.0)];
        s.tri(tail, shade(c, 0.78));
        s.tri([tail[2], tail[1], tail[0]].map(|p| p - Vec3::X * 0.015), shade(c, 0.78));
    }
    s
}

pub(crate) fn sew(mut commands: Commands, paints: Res<Paints>, mut meshes: ResMut<Assets<Mesh>>) {
    let pole = meshes.add(ug_view::mesh(pole()));
    // Each of the first four keepers has his banner in his colour.
    for (nr, colour) in COLOURS.into_iter().take(4).enumerate() {
        let cloth = meshes.add(ug_view::mesh(cloth(colour)));
        let glow = Glow { colour: Color::srgb_u8(0xFF, 0xD0, 0x90), reach: 5.0, power: 0.0, flicker: 0.1 };
        commands
            .spawn((Banner(nr), glow, Mesh3d(pole.clone()), MeshMaterial3d(paints.solid.clone()), Visibility::Hidden, NotShadowCaster))
            .with_children(|to| {
                let at = Transform::from_xyz(0.0, 2.48, 0.0);
                to.spawn((Cloth, Mesh3d(cloth), MeshMaterial3d(paints.solid.clone()), at, NotShadowCaster));
            });
    }
}

pub(crate) fn wave(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    mut banners: Query<(&Banner, &mut Transform, &mut Visibility, &mut Glow), Without<Cloth>>,
    mut cloths: Query<&mut Transform, With<Cloth>>,
) {
    for (banner, mut at, mut seen, mut glow) in &mut banners {
        let nr = banner.0.min(OWNERS - 1);
        let flag = game.sim.state(Keeper(nr as u8)).magic.flag.filter(|t| *mode != Mode::Title && game.sees(*t));
        let (show, power) = if flag.is_some() { (Visibility::Inherited, 0.7) } else { (Visibility::Hidden, 0.0) };
        seen.set_if_neq(show);
        if glow.power != power {
            glow.power = power;
        }
        if let Some(t) = flag {
            // The cross-bar points a little towards the camera's usual side, so the cloth is seen.
            let to = Transform::from_translation(middle(t)).with_rotation(Quat::from_rotation_y(1.15));
            at.set_if_neq(to);
        }
    }
    let t = time.elapsed_secs();
    for mut at in &mut cloths {
        at.rotation =
            Quat::from_rotation_z((t * 1.7).sin() * 0.06 + (t * 4.3).sin() * 0.03) * Quat::from_rotation_y((t * 1.1).sin() * 0.05);
    }
}
