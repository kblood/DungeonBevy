//! Places. A tile is 2 world units (metres); x is east, z is south, y is up. The models have true size and look along +z.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use ug_contract::{ONE, Pos, Tile};
use ug_shape::Shape;

/// Width of a tile and height of a wall in metres.
pub const TILE: f32 = 2.0;
pub const WALL: f32 = 2.4;

pub fn metres(parts: i32) -> f32 {
    parts as f32 * TILE / ONE as f32
}
pub fn place(p: Pos) -> Vec3 {
    Vec3::new(metres(p.x), 0.0, metres(p.y))
}
/// The middle of a tile, on the floor.
pub fn middle(t: Tile) -> Vec3 {
    place(t.middle())
}
/// The tile under a place; the caller checks it against the map with [`crate::Game::inside`].
pub fn tile_at(p: Vec3) -> Option<(i32, i32)> {
    p.is_finite().then(|| ((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32))
}
pub fn pos_at(p: Vec3) -> Pos {
    Pos { x: (p.x / TILE * ONE as f32) as i32, y: (p.z / TILE * ONE as f32) as i32 }
}
/// The turn that lets a model look the way of `look`.
pub fn facing(look: Pos) -> Quat {
    if look == Pos::default() { Quat::IDENTITY } else { Quat::from_rotation_y((look.x as f32).atan2(look.y as f32)) }
}
/// Between two places of consecutive ticks.
pub fn between(was: Pos, at: Pos, part: f32) -> Vec3 {
    place(was).lerp(place(at), part)
}
/// A mesh with vertex colours; draw it with one of [`crate::Paints`].
pub fn mesh(s: Shape) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, s.colours)
        .with_inserted_indices(Indices::U32(s.corners))
}
