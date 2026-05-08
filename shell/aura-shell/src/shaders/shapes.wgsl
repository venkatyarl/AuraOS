// shapes.wgsl — SDF-based UI shape rendering
// Draws rounded rectangles, circles, and rings in a single instanced pass.

struct TimeUniform {
    time: f32,
    resolution_x: f32,
    resolution_y: f32,
    mouse_x: f32,
    mouse_y: f32,
    companion_state: f32,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> u: TimeUniform;

struct ShapeInstance {
    @location(0) center: vec2<f32>,     // Pixel center position
    @location(1) half_size: vec2<f32>,  // Half-width, half-height
    @location(2) color: vec4<f32>,      // RGBA
    @location(3) params: vec4<f32>,     // x=corner_radius, y=shape_type, z=blur/glow, w=outline
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) params: vec4<f32>,
    @location(3) half_size: vec2<f32>,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    instance: ShapeInstance,
) -> VertexOutput {
    var pos = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );

    let p = pos[vi];
    let pixel_pos = instance.center + p * instance.half_size;

    var out: VertexOutput;
    out.clip_pos = vec4<f32>(
        (pixel_pos.x / u.resolution_x) * 2.0 - 1.0,
        1.0 - (pixel_pos.y / u.resolution_y) * 2.0,
        0.0, 1.0
    );
    out.local_pos = p * instance.half_size;
    out.color = instance.color;
    out.params = instance.params;
    out.half_size = instance.half_size;
    return out;
}

// Signed distance to a rounded rectangle
fn sd_rounded_rect(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let d = abs(p) - b + vec2<f32>(r, r);
    return length(max(d, vec2<f32>(0.0, 0.0))) + min(max(d.x, d.y), 0.0) - r;
}

// Signed distance to a circle
fn sd_circle(p: vec2<f32>, r: f32) -> f32 {
    return length(p) - r;
}

// Signed distance to a ring
fn sd_ring(p: vec2<f32>, r: f32, thickness: f32) -> f32 {
    let d = length(p) - r;
    return abs(d) - thickness * 0.5;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let shape_type = in.params.y;
    let radius = in.params.x;
    let glow = in.params.z;
    let outline = in.params.w;

    var d: f32;

    if (shape_type < 0.5) {
        // Rounded rectangle
        d = sd_rounded_rect(in.local_pos, in.half_size, radius);
    } else if (shape_type < 1.5) {
        // Circle
        d = sd_circle(in.local_pos, radius);
    } else {
        // Ring
        d = sd_ring(in.local_pos, radius, outline);
    }

    // Smooth antialiased edge
    let aa = 1.5;
    let alpha = 1.0 - smoothstep(-aa, aa, d);

    // Glow effect for focused/animated elements
    var glow_alpha = 0.0;
    if (glow > 0.0) {
        let glow_dist = d + glow;
        glow_alpha = (1.0 - smoothstep(-glow, 0.0, glow_dist)) * 0.4;
    }

    let final_alpha = max(alpha, glow_alpha);
    return vec4<f32>(in.color.rgb, in.color.a * final_alpha);
}
