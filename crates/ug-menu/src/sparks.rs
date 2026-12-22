//! Embers that rise over the start screen: a few small squares of light, nothing to work out for anybody.

use bevy::prelude::*;
use ug_view::{Film, Mode, Options, Screen};

const COUNT: u32 = 46;

#[derive(Component)]
pub(crate) struct Ember(u32);

/// Something between 0 and 1 for each ember and each question about it.
fn luck(nr: u32, about: u32) -> f32 {
    let n = (nr.wrapping_mul(0x9E37_79B9) ^ about.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35);
    ((n ^ (n >> 15)) & 0xFFFF) as f32 / 65_536.0
}

pub(crate) fn rise(
    mut commands: Commands,
    mode: Res<Mode>,
    film: Res<Film>,
    options: Res<Options>,
    screen: Res<Screen>,
    time: Res<Time<Real>>,
    mut embers: Query<(Entity, &Ember, &mut Transform, &mut Sprite)>,
) {
    if *mode != Mode::Title || film.0 || options.calm {
        for (e, ..) in &embers {
            commands.entity(e).despawn();
        }
        return;
    }
    if embers.is_empty() {
        for nr in 0..COUNT {
            commands.spawn((Ember(nr), Sprite::from_color(Color::NONE, Vec2::ONE), Transform::from_xyz(0.0, 0.0, 19.0)));
        }
        return;
    }
    let (size, now) = (screen.size.as_vec2(), time.elapsed_secs());
    for (_, Ember(nr), mut at, mut sprite) in &mut embers {
        let pace = 0.035 + 0.07 * luck(*nr, 1);
        let way = (now * pace + luck(*nr, 2)).fract();
        let sway = (now * (0.4 + luck(*nr, 3)) + luck(*nr, 4) * 6.3).sin() * 0.018;
        let x = (luck(*nr, 5) + sway + 0.05 * way - 0.5) * size.x;
        at.translation = Vec3::new(x.round(), ((way * 1.1 - 0.55) * size.y).round(), 19.0);
        // Bright as it leaves the fire, out before it reaches the top; it flickers.
        let flicker = 0.75 + 0.25 * (now * (7.0 + 9.0 * luck(*nr, 6))).sin();
        let light = (way * 8.0).min(1.0) * (1.0 - way).powi(2) * flicker;
        sprite.color = Color::srgba(1.0, 0.72 - 0.4 * way, 0.24 - 0.16 * way, light * 0.85);
        sprite.custom_size = Some(Vec2::splat(((1.0 + 2.2 * luck(*nr, 7)) * size.y / 540.0).round().max(1.0)));
    }
}
