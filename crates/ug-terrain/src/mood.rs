//! The air of the picture: a little cool light everywhere, haze, glow, tones.

use bevy::{
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::GlobalAmbientLight,
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};
use ug_view::{Eye, Options, Rig, TownView};

const HAZE: Color = Color::linear_rgb(0.006, 0.009, 0.020);

/// The same everywhere: cold and weak, so that lamps are warm.
pub fn fill() -> GlobalAmbientLight {
    GlobalAmbientLight { color: Color::srgb(0.58, 0.68, 1.0), brightness: 170.0, ..default() }
}
/// From one side, without shadows: it only gives the faces of a stone different tones.
pub fn moon(mut commands: Commands) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.60, 0.72, 1.0), illuminance: 420.0, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(-6.0, 14.0, -7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// What the camera does with the light, by quality.
pub fn dress(mut commands: Commands, options: Res<Options>, eye: Query<Entity, With<Eye>>, new: Query<(), Added<Eye>>) {
    if !options.is_changed() && new.is_empty() {
        return;
    }
    let bloom = Bloom {
        intensity: [0.14, 0.19, 0.22][usize::from(options.quality).min(2)],
        max_mip_dimension: if options.quality == 0 { 256 } else { 512 },
        ..Bloom::NATURAL
    };
    let grading = ColorGrading {
        global: ColorGradingGlobal { exposure: 0.55, temperature: 0.04, post_saturation: 1.08, ..default() },
        shadows: ColorGradingSection { saturation: 1.05, lift: 0.002, ..default() },
        midtones: ColorGradingSection { saturation: 1.12, ..default() },
        highlights: ColorGradingSection { saturation: 1.02, ..default() },
    };
    for entity in &eye {
        commands.entity(entity).insert((
            bloom.clone(),
            grading.clone(),
            // The other good curves need tables that this program does not carry.
            Tonemapping::AcesFitted,
            DebandDither::Enabled,
            if options.quality == 0 { Msaa::Off } else { Msaa::Sample4 },
            DistanceFog { color: HAZE, falloff: FogFalloff::Linear { start: 30.0, end: 90.0 }, ..default() },
        ));
    }
}

/// The dark begins behind what the player looks at, however far away he is.
pub fn haze(rig: Res<Rig>, town: Res<TownView>, mut fog: Query<&mut DistanceFog, With<Eye>>) {
    let (start, end) = if town.0 {
        (500.0, 1000.0)
    } else if rig.eyes.is_some() {
        (5.0, 34.0)
    } else {
        (rig.far * 1.05 + 4.0, rig.far * 2.6 + 26.0)
    };
    for mut fog in &mut fog {
        fog.falloff = FogFalloff::Linear { start, end };
    }
}
