// Simple tint shader for Bevy 0.15 Material2d.
// Place at: assets/shaders/tint.wgsl
//
// This multiplies the texture color by a uniform tint color.

#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(2) @binding(0) var<uniform> tint: vec4<f32>;
@group(2) @binding(1) var base_texture: texture_2d<f32>;
@group(2) @binding(2) var base_sampler: sampler;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(base_texture, base_sampler, mesh.uv);
    return tex_color * tint;
}
