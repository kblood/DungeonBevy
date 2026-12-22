// The skin of creatures and heroes: Bevy's own light, and on top a little light of their own and a pale edge, so that they stand out
// from any floor. What happens to a body (a blow, frost, withering) comes in the tag of its mesh, eight bits each, and never hides
// its shape: it only shifts colours that are still lit.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Flesh {
    // Colour of the edge; how sharp it is.
    rim: vec4<f32>,
    // Share of its colour that shines by itself, how far dark colours are lifted, the least light of its own; unused.
    own: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> flesh: Flesh;

fn share(tag: u32, shift: u32) -> f32 {
    return f32((tag >> shift) & 0xffu) / 255.0;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var it = pbr_input_from_standard_material(in, is_front);
    let tag = get_tag(in.instance_index);
    let flash = share(tag, 0u);
    let cold = share(tag, 8u);
    let grey = share(tag, 16u);
    let lit = share(tag, 24u);

    var c = pow(max(it.material.base_color.rgb, vec3<f32>(0.0)), vec3<f32>(flesh.own.y));
    let bright = dot(c, vec3<f32>(0.3, 0.59, 0.11));
    c = mix(c, vec3<f32>(0.30, 0.62, 1.05) * (0.10 + bright), cold * 0.5);
    c = mix(c, vec3<f32>(0.78, 0.80, 0.74) * (0.05 + bright * 0.8), grey * 0.72);
    c = mix(c, vec3<f32>(1.0, 0.86, 0.72), flash * 0.12);
    it.material.base_color = vec4<f32>(c, it.material.base_color.a);

    let seen = clamp(dot(it.N, it.V), 0.0, 1.0);
    let edge = pow(1.0 - seen, flesh.rim.a) * (0.55 + 0.45 * it.N.y);
    let pale = mix(flesh.rim.rgb, vec3<f32>(0.25, 0.55, 1.0) * 0.5, cold * 0.6) * (1.0 - 0.5 * grey) + c * 0.12;
    // Lit from above, or the light of its own would take the shape away.
    let shape = 0.62 + 0.38 * it.N.y;
    let own = (c * flesh.own.x + vec3<f32>(flesh.own.z)) * shape;
    let blow = (c * 0.42 + vec3<f32>(0.045, 0.030, 0.020)) * (0.3 + 0.7 * seen) * shape * flash;
    it.material.emissive = vec4<f32>(own + pale * edge * (1.0 + 1.6 * lit) + blow + c * 0.10 * lit, 0.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(it);
    out.color = main_pass_post_lighting_processing(it, out.color);
    return out;
}
