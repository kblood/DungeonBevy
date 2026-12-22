//! A model comes with a mesh for each shade of its eyes and flames, nine on average, and each has to be skinned and drawn by itself.
//! Here they become three: cloth and skin, metal, and all that shines, whose light goes into the colours of the corners. And as the
//! first two are alike in every file, all creatures together need three materials.

use bevy::{
    camera::primitives::Aabb,
    gltf::GltfMaterialName,
    mesh::{VertexAttributeValues, skinning::SkinnedMesh},
    prelude::*,
};

/// Body, metal, glow: from the first model on the same for all.
#[derive(Default)]
pub struct Common([Option<Handle<StandardMaterial>>; 3]);

struct Bit {
    entity: Entity,
    mesh: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    group: usize,
}

/// Leaves a model that is made in another way as it is.
pub fn join(world: &mut World, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, common: &mut Common) -> Option<()> {
    let mut bits = Vec::new();
    let mut bones: Option<(Vec<Entity>, Entity)> = None;
    let mut all = world.query::<(Entity, &Mesh3d, &MeshMaterial3d<StandardMaterial>, &GltfMaterialName, &SkinnedMesh, &ChildOf)>();
    for (entity, mesh, paint, name, skin, above) in all.iter(world) {
        let group = match name.0.as_str() {
            "body" => 0,
            "metal" => 1,
            n if n.starts_with("glow") => 2,
            _ => return None,
        };
        let (joints, parent) = bones.get_or_insert_with(|| (skin.joints.clone(), above.parent()));
        if *joints != skin.joints || *parent != above.parent() {
            return None;
        }
        bits.push(Bit { entity, mesh: mesh.0.clone(), paint: paint.0.clone(), group });
    }
    let mut made = Vec::new();
    for group in 0..3 {
        let mut whole: Option<(Mesh, &Bit)> = None;
        for bit in bits.iter().filter(|b| b.group == group) {
            let mut mesh = meshes.get(&bit.mesh)?.clone();
            if group == 2 {
                let paint = materials.get(&bit.paint)?;
                let (light, base) = (paint.emissive, paint.base_color.to_linear() * 0.35);
                let ink = [light.red + base.red, light.green + base.green, light.blue + base.blue];
                let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) else { return None };
                for c in colours {
                    (c[0], c[1], c[2]) = (ink[0], ink[1], ink[2]);
                }
            }
            match &mut whole {
                None => whole = Some((mesh, bit)),
                Some((first, _)) => first.merge(&mesh).ok()?,
            }
        }
        if let Some((mut mesh, first)) = whole {
            mesh.generate_skinned_mesh_bounds().ok()?;
            made.push((mesh, first));
        }
    }
    for (mesh, first) in made {
        let paint = common.0[first.group].get_or_insert_with(|| match first.group {
            2 => materials.add(StandardMaterial { unlit: true, double_sided: true, cull_mode: None, ..default() }),
            _ => first.paint.clone(),
        });
        let around = |e: Entity| world.get::<Aabb>(e).copied();
        let mut boxes = bits.iter().filter(|b| b.group == first.group).filter_map(|b| around(b.entity));
        let one = boxes.next()?;
        let (low, high) = boxes.fold((one.min(), one.max()), |(low, high), b| (low.min(b.min()), high.max(b.max())));
        let whole = Aabb::from_min_max(low.into(), high.into());
        world.entity_mut(first.entity).insert((Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint.clone()), whole));
    }
    let mut had = [false; 3];
    for bit in &bits {
        // The first of each group is the one that stays.
        if std::mem::replace(&mut had[bit.group], true) {
            world.despawn(bit.entity);
        }
    }
    Some(())
}
