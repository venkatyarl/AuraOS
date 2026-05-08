// AuraOS Ambient Background Shader
// Deep space with luminous accents, fluid motion, and UI overlays

struct Uniforms {
    time: f32,
    resolution_x: f32,
    resolution_y: f32,
    mouse_x: f32,
    mouse_y: f32,
    companion_state: f32,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

// ── Utilities ───────────────────────────────────────────────────────────────

fn hash(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let a = hash(i);
    let b = hash(i + vec2(1.0, 0.0));
    let c = hash(i + vec2(0.0, 1.0));
    let d = hash(i + vec2(1.0, 1.0));
    let u = f * f * (3.0 - 2.0 * f);
    return mix(a, b, u.x) + (c - a) * u.y * (1.0 - u.x) + (d - b) * u.x * u.y;
}

fn fbm(p: vec2<f32>) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var freq = 1.0;
    for (var i = 0; i < 5; i++) {
        value += amplitude * noise(p * freq);
        freq *= 2.0;
        amplitude *= 0.5;
    }
    return value;
}

// ── SDF Primitives ──────────────────────────────────────────────────────────

fn sd_circle(p: vec2<f32>, r: f32) -> f32 {
    return length(p) - r;
}

fn sd_rounded_rect(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let d = abs(p) - b + r;
    return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r;
}

// ── Color Palette ───────────────────────────────────────────────────────────

fn palette(t: f32) -> vec3<f32> {
    // Nebula palette: deep purples, cyans, subtle magentas
    let a = vec3(0.5, 0.5, 0.5);
    let b = vec3(0.5, 0.5, 0.5);
    let c = vec3(1.0, 1.0, 1.0);
    let d = vec3(0.60, 0.55, 0.75);
    return a + b * cos(6.28318 * (c * t + d));
}

// ── Vertex Shader ───────────────────────────────────────────────────────────

@vertex
fn vs_main(@location(0) position: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4(position, 0.0, 1.0);
}

// ── Fragment Shader ─────────────────────────────────────────────────────────

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = vec2(u.resolution_x, u.resolution_y);
    let uv = frag_coord.xy / resolution;
    let aspect = resolution.x / resolution.y;
    let p = (frag_coord.xy - resolution * 0.5) / min(resolution.x, resolution.y);
    let t = u.time;

    // ── Ambient Background ──────────────────────────────────────────────────

    // Deep dark base
    var col = vec3(0.02, 0.02, 0.035);

    // Animated gradient blobs
    let blob1 = sd_circle(p - vec2(sin(t * 0.13) * 0.4, cos(t * 0.11) * 0.3), 0.35);
    let blob2 = sd_circle(p - vec2(cos(t * 0.09) * 0.3, sin(t * 0.15) * 0.4), 0.25);
    let blob3 = sd_circle(p - vec2(sin(t * 0.07 + 2.0) * 0.5, cos(t * 0.12 + 1.0) * 0.2), 0.30);

    let glow1 = smoothstep(0.0, 0.8, -blob1) * 0.15;
    let glow2 = smoothstep(0.0, 0.6, -blob2) * 0.10;
    let glow3 = smoothstep(0.0, 0.7, -blob3) * 0.12;

    col += palette(t * 0.02 + 0.0) * glow1 * vec3(0.4, 0.3, 0.6);
    col += palette(t * 0.03 + 0.3) * glow2 * vec3(0.3, 0.5, 0.6);
    col += palette(t * 0.025 + 0.6) * glow3 * vec3(0.5, 0.3, 0.5);

    // Subtle noise texture
    let n = fbm(p * 3.0 + t * 0.05);
    col += n * 0.03;

    // Mouse-reactive glow
    let mouse_uv = vec2(u.mouse_x, u.mouse_y);
    let mouse_p = (mouse_uv - 0.5) * vec2(aspect, 1.0);
    let mouse_dist = length(p - mouse_p);
    let mouse_glow = smoothstep(0.5, 0.0, mouse_dist) * 0.08;
    col += vec3(0.3, 0.6, 0.8) * mouse_glow;

    // Subtle grid lines
    let grid = abs(fract(p * 8.0) - 0.5);
    let grid_lines = smoothstep(0.02, 0.0, min(grid.x, grid.y));
    col += vec3(0.1, 0.15, 0.25) * grid_lines * 0.04;

    // ── Command Bar ─────────────────────────────────────────────────────────

    // Command bar at bottom center
    let bar_size = vec2(0.35, 0.025);
    let bar_pos = vec2(0.0, -0.42);
    let bar_p = p - bar_pos;
    let bar_d = sd_rounded_rect(bar_p, bar_size, 0.02);

    // Glassmorphism effect for command bar
    let bar_alpha = smoothstep(0.005, -0.005, bar_d);
    let bar_glow = smoothstep(0.03, 0.0, bar_d) * 0.15;

    // Subtle pulse when active
    let pulse = sin(t * 2.0) * 0.02 + 0.08;
    let bar_border = smoothstep(0.01, 0.0, abs(bar_d)) * pulse;

    // Inside the bar: slightly lighter, blurred-looking
    let bar_col = vec3(0.08, 0.08, 0.12);
    let bar_border_col = vec3(0.3, 0.6, 0.9);

    col = mix(col, bar_col, bar_alpha * 0.85);
    col += bar_border_col * bar_border;
    col += bar_border_col * bar_glow * 0.3;

    // Placeholder text hint (subtle glow dots)
    let dot_p = bar_p - vec2(-0.15, 0.0);
    let dot1 = sd_circle(dot_p, 0.003);
    let dot2 = sd_circle(dot_p + vec2(0.012, 0.0), 0.003);
    let dot3 = sd_circle(dot_p + vec2(0.024, 0.0), 0.003);
    let dots = smoothstep(0.005, 0.0, min(min(dot1, dot2), dot3));
    col += vec3(0.5, 0.5, 0.6) * dots * 0.3;

    // ── Companion Orb ───────────────────────────────────────────────────────

    // Floating orb near command bar
    let orb_pos = vec2(0.0, -0.35);
    let orb_p = p - orb_pos;
    let orb_d = sd_circle(orb_p, 0.018);

    // State-based animation
    let state = u.companion_state;

    // Pulse speed based on state
    var pulse_freq = 3.0;
    var pulse_amp = 0.003;
    var glow_intensity = 0.4;
    var core_col = vec3(0.8, 0.95, 1.0); // white-cyan
    var glow_col = vec3(0.2, 0.6, 0.9);  // cyan

    if state > 0.5 && state < 1.5 {
        // Listening: bright cyan, expanding ring
        pulse_freq = 6.0;
        pulse_amp = 0.006;
        glow_intensity = 0.8;
        core_col = vec3(0.6, 0.9, 1.0);
        glow_col = vec3(0.1, 0.7, 1.0);
    } else if state > 1.5 && state < 2.5 {
        // Thinking: amber, rotating feel
        pulse_freq = 8.0;
        pulse_amp = 0.004;
        glow_intensity = 0.6;
        core_col = vec3(1.0, 0.8, 0.4);
        glow_col = vec3(0.9, 0.5, 0.1);
    } else if state > 2.5 {
        // Acting: green, rapid pulse
        pulse_freq = 12.0;
        pulse_amp = 0.005;
        glow_intensity = 0.7;
        core_col = vec3(0.6, 1.0, 0.7);
        glow_col = vec3(0.2, 0.9, 0.4);
    }

    let orb_pulse = sin(t * pulse_freq) * pulse_amp;
    let orb_glow = smoothstep(0.02 + orb_pulse, 0.0, orb_d);
    let orb_core = smoothstep(0.005, 0.0, orb_d);

    // Additional ring effect for listening/thinking
    if state > 0.5 {
        let ring_d = abs(orb_d - 0.008);
        let ring = smoothstep(0.003, 0.0, ring_d) * 0.3 * sin(t * pulse_freq * 0.5);
        col += glow_col * ring;
    }

    col += glow_col * orb_glow * glow_intensity;
    col = mix(col, core_col, orb_core * 0.9);

    // ── Vignette ────────────────────────────────────────────────────────────

    let vig = 1.0 - dot(uv - 0.5, uv - 0.5) * 1.5;
    col *= smoothstep(0.0, 0.7, vig);

    // ── Film grain ──────────────────────────────────────────────────────────

    let grain = hash(frag_coord.xy + t * 100.0) * 0.015;
    col += grain;

    // Tone mapping and output
    col = pow(col, vec3(0.95)); // slight gamma adjustment
    return vec4(col, 1.0);
}
