// Mother-of-pearl: aqua, rose and white by where a face looks and where it is, and they wander slowly. Worn over a
// creature it lets a little of what is below shine through; a jewel is made of nothing else.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};

// the colour of its heart, and how solid it is
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> heart: vec4<f32>;

const WHITE = vec3<f32>(0.88, 0.90, 0.84);
const AQUA = vec3<f32>(0.02, 0.62, 0.74);
const ROSE = vec3<f32>(1.0, 0.10, 0.36);

fn pearl(at: f32) -> vec3<f32> {
    let t = fract(at) * 4.0;
    // (aqua and rose last, white is only on the way from one to the other)
    if t < 1.0 { return mix(WHITE, AQUA, smoothstep(0.1, 0.8, t)); }
    if t < 2.0 { return mix(AQUA, WHITE, smoothstep(0.2, 0.9, t - 1.0)); }
    if t < 3.0 { return mix(WHITE, ROSE, smoothstep(0.1, 0.8, t - 2.0)); }
    return mix(ROSE, WHITE, smoothstep(0.2, 0.9, t - 3.0));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let facing = saturate(dot(normal, eye));
    let solid = heart.a;

    let where_ = dot(in.world_position.xyz, vec3<f32>(0.55, 0.9, 0.35)) * (1.0 - solid);
    var colour = pearl(dot(normal, vec3<f32>(0.42, 0.20, 0.30)) + 0.55 * facing + where_ + globals.time * 0.11);
    // the heart of a jewel shines through the faces that look at us
    // (and it is softer than a shell, or its facets would look like a harlequin's)
    colour = mix(colour, WHITE, solid * 0.35);
    colour = mix(colour, heart.rgb, solid * (0.15 + 0.7 * smoothstep(0.45, 1.0, facing)));

    let sun = normalize(vec3<f32>(-0.45, 0.8, 0.45));
    let light = 0.30 + 0.75 * saturate(dot(normal, sun) * 0.75 + 0.25);
    let gleam = pow(saturate(dot(reflect(-sun, normal), eye)), 24.0) * 0.9;
    let rim = pow(1.0 - facing, 3.0);
    let lit = colour * light * mix(1.25, 1.15, solid) + colour * rim * 0.55 + vec3<f32>(gleam * 0.6);

    // (over a creature thinner where it is seen from straight above, so that its own shape is there)
    let cover = mix(0.72 + 0.25 * rim, 1.0, solid);
    return vec4<f32>(lit * cover, cover);
}
