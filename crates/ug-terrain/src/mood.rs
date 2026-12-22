//! The air of the picture: the light that is everywhere, haze, glow, tones. All of it is aimed at one thing: from the camera of the
//! player floor, wall, earth, gold and every creature are told apart at once; the lamps only add warmth to that.

use bevy::{
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, GlobalAmbientLight},
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};
use ug_view::{Eye, Mode, Options, Rig, TownView};

/// What lies behind everything: the unseen in the distance. A little darker than [`crate::look::DARK`] under its light.
pub const HAZE: Color = Color::linear_rgb(0.0085, 0.0080, 0.0155);

/// Candela for a square metre that lies in no light at all. The exposure of the camera makes 1 of 1000.
const AIR: f32 = 1000.0;
/// Lux of a light from far away that makes 1 on a face that looks at it.
const FULL: f32 = 3140.0;

/// The three lights from far away. The sun of a model table, so to speak: nobody asks where it hangs.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Sky {
    /// Warm, from one corner of the map, with shadows.
    Key,
    /// Comes from where the player looks from: what he looks at is never black.
    Fill,
    /// Cold, from behind what he looks at: outlines.
    Rim,
}

pub fn fill() -> GlobalAmbientLight {
    GlobalAmbientLight { color: Color::linear_rgb(0.80, 0.84, 1.0), brightness: 0.05 * AIR, ..default() }
}
pub fn moon(mut commands: Commands) {
    commands.insert_resource(ClearColor(HAZE));
    let key = Vec3::new(-0.58, 1.30, 0.34);
    for (sky, color, at) in [
        (Sky::Key, Color::linear_rgb(1.0, 0.86, 0.68), key),
        (Sky::Fill, Color::linear_rgb(0.86, 0.90, 1.0), Vec3::Y),
        (Sky::Rim, Color::linear_rgb(0.50, 0.66, 1.0), Vec3::Y),
    ] {
        commands.spawn((
            sky,
            DirectionalLight { color, illuminance: 0.0, shadow_maps_enabled: false, ..default() },
            Transform::from_translation(at).looking_at(Vec3::ZERO, Vec3::X),
        ));
    }
}

/// How strong the far lights are: more from high above, where the lamps are too small to light the picture.
pub fn sky(
    rig: Res<Rig>,
    mode: Res<Mode>,
    options: Res<Options>,
    mut lights: Query<(&Sky, &mut DirectionalLight, &mut Transform, &mut CascadeShadowConfig)>,
    mut air: Query<&mut EnvironmentMapLight, With<Eye>>,
    mut reach: Local<(f32, f32)>,
) {
    let height = ((rig.far - 28.0) / 60.0).clamp(0.0, 1.0);
    let title = *mode == Mode::Title;
    // The stage of the title has lamps of its own.
    let all = if title { 0.35 } else { 1.0 + 0.55 * height };
    let (near, far) = if rig.eyes.is_some() { (0.1, 30.0) } else { (rig.far * 0.35, rig.far * 1.75 + 8.0) };
    let wider = (far - reach.1).abs() > far * 0.06 || (near - reach.0).abs() > far * 0.06;
    for (sky, mut light, mut at, mut cascade) in &mut lights {
        let back = |side: f32, up: f32, behind: f32| {
            let from = Quat::from_rotation_y(rig.yaw + side) * Vec3::new(0.0, up, behind);
            Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y)
        };
        let strength = match sky {
            Sky::Key => 0.68,
            Sky::Fill => {
                *at = back(0.45, 0.62, 1.0);
                0.15
            }
            Sky::Rim => {
                *at = back(-0.5, 0.55, -1.0);
                0.26
            }
        };
        light.illuminance = strength * all * FULL;
        if *sky == Sky::Key {
            light.shadow_maps_enabled = options.quality >= 1 && !title;
            if wider {
                *reach = (near, far);
                *cascade = CascadeShadowConfigBuilder {
                    num_cascades: 1,
                    minimum_distance: near,
                    maximum_distance: far,
                    first_cascade_far_bound: far,
                    ..default()
                }
                .build();
            }
        }
    }
    for mut air in &mut air {
        air.intensity = AIR * all;
    }
}

/// What the camera does with the light, by quality.
pub fn dress(
    mut commands: Commands,
    options: Res<Options>,
    mut images: ResMut<Assets<Image>>,
    eye: Query<Entity, With<Eye>>,
    new: Query<(), Added<Eye>>,
) {
    if !options.is_changed() && new.is_empty() {
        return;
    }
    commands.insert_resource(DirectionalLightShadowMap { size: if options.quality >= 2 { 4096 } else { 2048 } });
    // Only what is truly bright gets a halo: the edges of everything else stay sharp.
    let bloom = Bloom {
        intensity: [0.05, 0.07, 0.085][usize::from(options.quality).min(2)],
        max_mip_dimension: if options.quality == 0 { 256 } else { 512 },
        ..Bloom::NATURAL
    };
    let grading = ColorGrading {
        global: ColorGradingGlobal { exposure: 0.1, temperature: 0.02, post_saturation: 1.04, ..default() },
        shadows: ColorGradingSection::default(),
        midtones: ColorGradingSection { contrast: 1.05, ..default() },
        highlights: ColorGradingSection::default(),
    };
    for entity in &eye {
        commands.entity(entity).insert((
            bloom.clone(),
            grading.clone(),
            // Keeps the hue of what is painted. The other good curves need tables that this program does not carry.
            Tonemapping::SomewhatBoringDisplayTransform,
            DebandDither::Enabled,
            // The eye goes to the middle; the corners belong to the dark.
            Vignette {
                intensity: if options.quality == 0 { 0.0 } else { 0.5 },
                radius: 1.1,
                smoothness: 1.0,
                color: HAZE,
                ..default()
            },
            if options.quality == 0 { Msaa::Off } else { Msaa::Sample4 },
            DistanceFog { color: HAZE, falloff: FogFalloff::Linear { start: 30.0, end: 90.0 }, ..default() },
            // Cool from above, warm from the floor: also what lies in no light has a shape, and metal has something to reflect.
            EnvironmentMapLight::hemispherical_gradient(
                &mut images,
                Color::linear_rgb(0.29, 0.33, 0.52),
                Color::linear_rgb(0.24, 0.24, 0.36),
                Color::linear_rgb(0.20, 0.15, 0.14),
            ),
        ));
    }
}

/// The dark begins behind what the player looks at, however far away he is.
pub fn haze(rig: Res<Rig>, town: Res<TownView>, mut fog: Query<&mut DistanceFog, With<Eye>>) {
    let (start, end) = if town.0 {
        (500.0, 1000.0)
    } else if rig.eyes.is_some() {
        (9.0, 44.0)
    } else {
        (rig.far * 1.35 + 8.0, rig.far * 3.4 + 40.0)
    };
    for mut fog in &mut fog {
        let same = matches!(fog.falloff, FogFalloff::Linear { start: s, end: e } if (s - start).abs() + (e - end).abs() < 0.01);
        if !same {
            fog.falloff = FogFalloff::Linear { start, end };
        }
    }
}
