// A thing of light: it shines before what is behind it and dims that a little, is brighter at its rims, and
// is drawn in fine lines like an old screen.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> colour: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tones: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var tones_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // how bright it is here: the picture and the colours of its corners, in greys
    var tone = 1.0;
    @if(VERTEX_UVS_A)
    tone *= textureSample(tones, tones_sampler, in.uv).r;
    @if(VERTEX_COLORS)
    tone *= in.color.r;

    let eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let normal = normalize(in.world_normal);
    let rim = pow(1.0 - saturate(abs(dot(normal, eye))), 2.5);
    // a face is nothing without its shadows: as if light fell on it from above and one side
    let form = 0.25 + 0.75 * saturate(dot(normal, normalize(vec3<f32>(0.6, 0.7, 0.5))) * 0.85 + 0.15);

    // lines so many to the height of the picture, whatever its size, that go up slowly
    let high = in.position.y / view.viewport.w;
    let line = 0.86 + 0.14 * sin((high * 260.0 + globals.time * 0.8) * 6.2832);
    // now and then a brighter band runs up through it, and it never burns quite evenly
    let band = 0.22 * smoothstep(0.93, 1.0, sin((in.world_position.y * 0.9 - globals.time * 0.16) * 6.2832));
    let burn = 0.97 + 0.02 * sin(globals.time * 7.3) + 0.01 * sin(globals.time * 23.0);

    let light = (tone * (1.15 * form + band) + rim * (0.2 + 0.6 * tone)) * line * burn * colour.a;
    // where it is brightest it turns to white
    let white = saturate(light - 0.55) * 0.75;
    return vec4<f32>(mix(colour.rgb, vec3<f32>(1.0), white) * light * 1.5, 0.97 * smoothstep(0.02, 0.4, tone) * colour.a);
}
