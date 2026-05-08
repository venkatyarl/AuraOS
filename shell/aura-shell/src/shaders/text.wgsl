// AuraOS Text Shader — SDF text rendering from font atlas

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@group(0) @binding(0)
var font_texture: texture_2d<f32>;
@group(0) @binding(1)
var font_sampler: sampler;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = vec4(in.position, 0.0, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Sample the font atlas (R8 texture)
    let sample = textureSample(font_texture, font_sampler, in.uv).r;
    
    // Use smoothstep for anti-aliased edges
    let alpha = smoothstep(0.2, 0.8, sample);
    
    return vec4(in.color.rgb, in.color.a * alpha);
}
