//! The models: one entry for each kind, loaded once, shared by all of that kind.

use crate::{
    choice::{CLIPS, Gait},
    fewer::{self, Common},
    models_by_hand,
};
use bevy::{prelude::*, world_serialization::WorldAsset};
use ug_contract::KindId;
use ug_view::Game;

pub struct Player {
    pub scene: Handle<WorldAsset>,
    pub graph: Handle<AnimationGraph>,
    /// By [`crate::choice::Clip`]; a clip the file has not is `idle`.
    pub nodes: [AnimationNodeIndex; 14],
}
pub enum Role {
    Loading(Handle<Gltf>),
    Ready(Player),
    /// No file, or a broken one: the stand-in.
    Missing,
}
pub struct Part {
    pub role: Role,
    pub gait: Gait,
    pub height: f32,
    pub hero: bool,
}
#[derive(Resource)]
pub struct Cast {
    pub parts: Vec<Part>,
    /// Stand-ins, one metre high: dungeon, hero.
    pub plain: [Handle<Mesh>; 2],
}
impl Cast {
    pub fn part(&self, kind: KindId) -> Option<&Part> {
        self.parts.get(usize::from(kind.0))
    }
}

pub fn load(mut commands: Commands, game: Res<Game>, server: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>) {
    let parts = game
        .rules
        .kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| {
            let sheet = game.sheets.get(i).and_then(|s| s.as_ref());
            let mut gait = Gait::default();
            if let Some(sheet) = sheet {
                for (seconds, name) in gait.seconds.iter_mut().zip(CLIPS) {
                    *seconds = sheet.clips.get(name).map_or(1.0, |c| c.seconds);
                }
                let speed = |name: &str, or: f32| sheet.clips.get(name).and_then(|c| c.speed).unwrap_or(or);
                (gait.walk, gait.run) = (speed("walk", 1.0), speed("run", 3.0));
            }
            Part {
                role: match sheet {
                    Some(_) => Role::Loading(server.load(format!("creatures/{}.glb", kind.id))),
                    None => Role::Missing,
                },
                gait,
                height: sheet.map_or(1.4, |s| s.height),
                hero: kind.hero,
            }
        })
        .collect();
    let plain = [false, true].map(|hero| meshes.add(ug_view::mesh(models_by_hand::stand_in(hero))));
    commands.insert_resource(Cast { parts, plain });
}

/// Files that have come in: takes the scene and the clips out of them.
pub fn arrive(
    mut cast: ResMut<Cast>,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut scenes: ResMut<Assets<WorldAsset>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut common: Local<Common>,
) {
    if !cast.parts.iter().any(|p| matches!(p.role, Role::Loading(_))) {
        return;
    }
    for part in &mut cast.parts {
        let Role::Loading(handle) = &part.role else { continue };
        if let Some(gltf) = gltfs.get(handle) {
            let role = match (gltf.scenes.first(), gltf.named_animations.get("idle")) {
                (Some(scene), Some(idle)) => {
                    if let Some(mut model) = scenes.get_mut(scene)
                        && fewer::join(&mut model.world, &mut meshes, &mut materials, &mut common).is_none()
                    {
                        warn!("a model keeps all its pieces");
                    }
                    let mut graph = AnimationGraph::new();
                    let root = graph.root;
                    let nodes = CLIPS.map(|name| {
                        let clip = gltf.named_animations.get(name).unwrap_or(idle);
                        graph.add_clip(clip.clone(), 1.0, root)
                    });
                    Role::Ready(Player { scene: scene.clone(), graph: graphs.add(graph), nodes })
                }
                _ => Role::Missing,
            };
            part.role = role;
        } else if server.load_state(handle).is_failed() {
            part.role = Role::Missing;
        }
    }
}
