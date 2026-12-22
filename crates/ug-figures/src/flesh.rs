//! The material of all bodies: Bevy's standard one with a small addition, see `figure.wesl`. Two for all creatures (dull and metal),
//! and what happens to one of them is a number on its meshes; so a hundred and fifty take no more materials than one.

use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type Flesh = ExtendedMaterial<StandardMaterial, Shine>;

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub struct Shine {
    #[uniform(100)]
    rim: Vec4,
    #[uniform(100)]
    own: Vec4,
}
impl MaterialExtension for Shine {
    fn fragment_shader() -> ShaderRef {
        "embedded://ug_figures/figure.wesl".into()
    }
}

/// What a body looks like at this moment, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skin {
    /// Was struck.
    pub flash: f32,
    pub cold: f32,
    /// Withers.
    pub grey: f32,
    /// Under the mouse or in the hand.
    pub lit: f32,
    /// Half see-through.
    pub faint: bool,
}
impl Skin {
    /// For the shader. Few steps, or slow changes would send every mesh anew in each frame.
    pub fn tag(&self) -> u32 {
        let step = |x: f32| ((x.clamp(0.0, 1.0) * 20.0).round() * 12.75) as u32;
        step(self.flash) | step(self.cold) << 8 | step(self.grey) << 16 | step(self.lit) << 24
    }
}

#[derive(Resource)]
pub struct Skins {
    pub dull: Handle<Flesh>,
    pub metal: Handle<Flesh>,
    pub faint: Handle<Flesh>,
    /// For eyes and flames.
    pub faint_glow: Handle<StandardMaterial>,
    pub out: Handle<StandardMaterial>,
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "figure.wesl");
    app.add_plugins(MaterialPlugin::<Flesh>::default()).add_systems(Startup, skins);
}

fn skins(mut commands: Commands, mut flesh: ResMut<Assets<Flesh>>, mut plain: ResMut<Assets<StandardMaterial>>) {
    let base = StandardMaterial { perceptual_roughness: 0.85, reflectance: 0.3, double_sided: true, cull_mode: None, ..default() };
    let shine = Shine { rim: Vec4::new(0.20, 0.25, 0.36, 2.6), own: Vec4::new(0.13, 0.90, 0.004, 0.0) };
    commands.insert_resource(Skins {
        dull: flesh.add(Flesh { base: base.clone(), extension: shine.clone() }),
        // There is no sky down here for metal to mirror: mostly paint, with a gleam.
        metal: flesh.add(Flesh {
            base: StandardMaterial { perceptual_roughness: 0.38, metallic: 0.25, reflectance: 0.6, ..base.clone() },
            extension: shine.clone(),
        }),
        faint: flesh.add(Flesh {
            base: StandardMaterial { base_color: Color::linear_rgba(0.8, 0.9, 1.1, 0.34), alpha_mode: AlphaMode::Blend, ..base },
            extension: Shine { rim: Vec4::new(0.35, 0.5, 0.8, 1.8), ..shine },
        }),
        faint_glow: plain.add(StandardMaterial {
            base_color: Color::linear_rgba(1.0, 1.2, 1.5, 0.3),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        out: plain.add(StandardMaterial { base_color: Color::linear_rgb(0.05, 0.05, 0.055), perceptual_roughness: 0.9, ..default() }),
    });
}
