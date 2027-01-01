// The ground. It fills the whole picture, so each pixel of it has to be cheap. The engine's own material asks for dozens
// of things that it doesn't have: lamps, mirrors, metal, light from inside. This is what is left of the same formulas
// for a dull stone under the two lights of the field.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{lights, view};
import bevy_pbr::render::mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT;
import bevy_pbr::render::pbr_lighting::F_AB;
import bevy_pbr::render::shadows::fetch_directional_shadow;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var colours: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var repeats: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var relief: texture_2d<f32>;

// how rough it is, squared, and how little of the light it mirrors
const ROUGH = 0.82 * 0.82;
const MIRRORS = 0.16 * 0.3 * 0.3;
// (what it mirrors of the light from everywhere hardly depends on where one looks from)
const MIRRORED = 0.0056;
const PI = 3.14159265;

fn fifth(x: f32) -> f32 {
    let y = x * x;
    return y * y * x;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let stone = in.color.rgb * textureSample(colours, repeats, in.uv).rgb;
    let bump = textureSample(relief, repeats, in.uv).xyz * 2.0 - 1.0;
    let across = in.world_tangent.w * cross(in.world_normal, in.world_tangent.xyz);
    let normal = normalize(bump.x * in.world_tangent.xyz + bump.y * across + bump.z * in.world_normal);
    let eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let facing = max(dot(normal, eye), 0.0001);

    var light = vec3<f32>(0.0);
    var gleam = vec3<f32>(0.0);
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let lamp = &lights.directional_lights[i];
        let to = (*lamp).direction_to_light.xyz;
        let falls = saturate(dot(normal, to));
        let between = normalize(to + eye);
        let half = saturate(dot(to, between));
        let edge = 2.0 * ROUGH * half * half - 0.5;
        let dull = (1.0 + edge * fifth(1.0 - falls)) * (1.0 + edge * fifth(1.0 - facing)) / PI;

        let up = saturate(dot(normal, between));
        let a = up * ROUGH;
        let spread = ROUGH / (1.0 - up * up + a * a);
        let hides = mix(2.0 * falls * facing, falls + facing, ROUGH);
        let mirrored = spread * spread / PI * 0.5 / max(hides, 0.0001) * MIRRORS;

        var shine = falls * (*lamp).color.rgb;
        if ((*lamp).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            let deep = (view.view_from_world * in.world_position).z;
            shine *= fetch_directional_shadow(i, in.world_position, in.world_normal, deep, in.position.xy);
        }
        light += shine * dull;
        gleam += shine * mirrored;
    }
    // and what comes from everywhere
    let soft = F_AB(1.0, facing);
    let around = (stone * soft.x + soft.y + MIRRORED) * lights.ambient_color.rgb;
    return vec4<f32>((stone * light + gleam + around) * view.exposure, 1.0);
}
