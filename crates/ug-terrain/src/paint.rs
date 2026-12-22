//! Materials of the terrain, and what moves in them.

use crate::{bits, grain};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use ug_view::{Eye, Options, Paints, Rig};

/// By [`crate::chunks`]' layers; those in [`Paints`] are the same handles.
#[derive(Resource)]
pub struct Stuff {
    /// Earth and stone: like `Paints::solid`, with painted grain.
    pub ground: Handle<StandardMaterial>,
    pub metal: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    pub lava: Handle<StandardMaterial>,
    pub glint: Handle<StandardMaterial>,
    pub marks: Handle<StandardMaterial>,
    pub paper: Handle<StandardMaterial>,
    pub spark: Handle<StandardMaterial>,
    /// Of all torches.
    pub flame: Handle<Mesh>,
    pub halo: Handle<Mesh>,
}

/// The flame of a torch, with a number of its own, and the light round it, which looks at the camera.
#[derive(Component)]
pub struct Flame(pub f32);
#[derive(Component)]
pub struct Halo {
    pub home: Vec3,
    pub seed: f32,
}

fn picture(of: impl Fn(f32, f32) -> [f32; 3]) -> Image {
    let (bytes, levels) = grain::picture(of);
    let size = Extent3d { width: grain::SIZE as u32, height: grain::SIZE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

pub fn mix_paints(
    mut commands: Commands,
    paints: Res<Paints>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Meshes without texture coordinates, such as those of other lanes, stay as they are.
    let (water, lava) = (images.add(picture(grain::water)), images.add(picture(grain::lava)));
    if let Some(mut m) = materials.get_mut(&paints.water) {
        m.base_color_texture = Some(water);
    }
    if let Some(mut m) = materials.get_mut(&paints.lava) {
        m.base_color_texture = Some(lava);
    }
    commands.insert_resource(Stuff {
        ground: materials.add(StandardMaterial {
            base_color_texture: Some(images.add(picture(grain::stone))),
            perceptual_roughness: 0.88,
            reflectance: 0.25,
            ..default()
        }),
        metal: paints.metal.clone(),
        glow: paints.glow.clone(),
        water: paints.water.clone(),
        lava: paints.lava.clone(),
        glint: materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            base_color_texture: Some(images.add(picture(grain::glint))),
            ..default()
        }),
        marks: materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
        paper: materials.add(StandardMaterial { unlit: true, fog_enabled: false, ..default() }),
        spark: paints.spark.clone(),
        flame: meshes.add(ug_view::mesh(bits::flame())),
        halo: meshes.add(ug_view::mesh(bits::halo())),
    });
}

/// Flames lick and lean, each in its own time; from far away they are larger, so that lamps are still seen as lamps.
pub fn burn(
    time: Res<Time>,
    options: Res<Options>,
    rig: Res<Rig>,
    eye: Query<&Transform, (With<Eye>, Without<Flame>, Without<Halo>)>,
    mut flames: Query<(&Flame, &mut Transform), Without<Halo>>,
    mut halos: Query<(&Halo, &GlobalTransform, &mut Transform), Without<Flame>>,
) {
    let Some(eye) = eye.iter().next() else { return };
    let (t, wild) = (time.elapsed_secs_wrapped(), if options.calm { 0.3 } else { 1.0 });
    let wave = |seed: f32, a: f32, b: f32| ((t * a + seed).sin() * 0.6 + (t * b + seed * 2.3).sin() * 0.4) * wild;
    let far = ((rig.far - 24.0) / 60.0).clamp(0.0, 1.0);
    for (flame, mut at) in &mut flames {
        let (high, lean, side) = (wave(flame.0, 11.0, 17.3), wave(flame.0, 5.1, 8.7), wave(flame.0 + 4.0, 4.3, 9.9));
        at.scale = Vec3::new(1.0 - 0.10 * high, 1.0 + 0.22 * high, 1.0 - 0.10 * high) * (0.62 + 0.5 * far);
        at.rotation = Quat::from_euler(EulerRot::XYZ, lean * 0.16, t * 1.3 + flame.0, side * 0.16);
    }
    for (halo, place, mut at) in &mut halos {
        // Drawn a little towards the camera, or the wall would cut it in two.
        let way = (eye.translation - place.translation()).normalize_or(Vec3::Y);
        at.translation = halo.home + Vec3::Y * 0.22 + way * 0.45;
        at.rotation = eye.rotation;
        at.scale = Vec3::splat((0.95 + 1.3 * far) * (1.0 + 0.07 * wave(halo.seed, 9.1, 15.7)));
    }
}

/// Water and lava creep, their light runs the other way, marks breathe.
pub fn flow(
    time: Res<Time>,
    options: Res<Options>,
    stuff: Res<Stuff>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut odd: Local<bool>,
) {
    let t = time.elapsed_secs_wrapped();
    // A changed material is made anew for the card, so each of these slow things moves in every other frame only.
    *odd = !*odd;
    let wanted = |even: bool| even != *odd;
    // Steady turns instead of straight ways: they have no end and no jump.
    let ring = |speed: f32, wide: f32| Affine2::from_translation(Vec2::new((t * speed).sin(), (t * speed * 0.8).cos()) * wide);
    if wanted(true)
        && let Some(mut m) = materials.get_mut(&stuff.water)
    {
        m.uv_transform = ring(0.11, 0.25);
    }
    if wanted(true)
        && let Some(mut m) = materials.get_mut(&stuff.lava)
    {
        let beat = 2.0 + 0.25 * (t * 0.9).sin() + 0.1 * (t * 2.3).sin();
        m.base_color = Color::linear_rgb(beat, beat, beat);
        m.uv_transform = ring(0.05, 0.4);
    }
    if wanted(false)
        && let Some(mut m) = materials.get_mut(&stuff.glint)
    {
        let turn = Affine2::from_angle_translation((t * 0.07).sin() * 0.3, Vec2::new((t * 0.13).cos(), (t * 0.17).sin()) * 0.45);
        m.uv_transform = turn;
    }
    if wanted(false)
        && let Some(mut m) = materials.get_mut(&stuff.marks)
    {
        let (speed, deep) = if options.calm { (1.2, 0.12) } else { (3.2, 0.3) };
        let beat = 1.0 - deep * (0.5 + 0.5 * (t * speed).sin());
        m.base_color = Color::linear_rgba(1.25 * beat, 1.2 * beat, 1.1 * beat, beat);
    }
}
