//! Sprites in the right places with DirectX 12.

use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};
use std::path::Path;

/// Puts our copy of Bevy's sprite shader in the place of its own, before anything loads it.
///
/// Bevy 0.20.1 keeps the number of the instance in a `let`. For DirectX naga 30 then adds the first instance to it twice: once where
/// it is kept and once more wherever it is used. So the n-th sprite took the place of sprite 2n, or none at all. A `var` is added to
/// once. Look whether this is still needed when Bevy is updated: the copy belongs to exactly this version.
pub fn mend(app: &mut App) {
    let path = Path::new("bevy_sprite_render/sprite_mesh/sprite_material.wesl");
    app.world().resource::<EmbeddedAssetRegistry>().insert_asset(path.into(), path, include_bytes!("sprite_material.wesl").as_slice());
}
