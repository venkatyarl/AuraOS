# AuraOS Design System 2.0 — Implementation Guide
## For the Shell Development Team

> **Document:** `DESIGN_SYSTEM_2_IMPLEMENTATION.md`  
> **Companion to:** `DESIGN_SYSTEM_2.md` (Visual Specification)  
> **Audience:** Rust/wgpu developers working on `shell/aura-shell/`  
> **Status:** Ready for implementation

---

## 1. Architecture Overview

The current shell architecture needs to be **evolved, not rewritten**. Most of the existing pipeline is solid — we add new shaders, expand the renderer, and add new UI components.

```
Current Architecture (working):
┌─────────────────────────────────────────────────┐
│  winit Window → wgpu Surface → Render Loop     │
│  ├── ambient.wgsl (fullscreen background)      │
│  ├── shapes.wgsl (SDF UI shapes)                 │
│  └── text.wgsl (fontdue atlas text)             │
└─────────────────────────────────────────────────┘

New Architecture (evolved):
┌─────────────────────────────────────────────────┐
│  winit Window → wgpu Surface → Render Loop     │
│  ├── deep-field.wgsl (background, replaces       │
│  │   ambient.wgsl)                               │
│  ├── glass.wgsl (liquid glass surfaces)          │
│  ├── orb.wgsl (companion orb states)            │
│  ├── shapes.wgsl (SDF shapes, expanded)        │
│  └── text.wgsl (fontdue text, kinetic)         │
└─────────────────────────────────────────────────┘
```

---

## 2. Shader Implementation Roadmap

### 2.1 Phase 1: `deep-field.wgsl` (Replaces `ambient.wgsl`)

**File:** `shell/aura-shell/src/shaders/deep-field.wgsl`
**Status:** 🆕 New shader, replaces `ambient.wgsl`

This is the fullscreen background. It must run at **60fps, < 2ms/frame** on integrated GPU.

#### Key Changes from Current `ambient.wgsl`:

| Feature | Current (ambient.wgsl) | New (deep-field.wgsl) |
|---------|------------------------|----------------------|
| Gradient blobs | 3 simple circles | 4+ flow-field ribbons |
| Noise | Simple fbm | Curl noise + reaction-diffusion |
| Color palette | Static cosine | Time-of-day + mood shifting |
| Mouse reactivity | Simple glow | Flow-field disturbance |
| Audio | None | Spectrum reactivity (optional) |
| Companion state | Color tint | Full palette shift + particle intensity |

#### Implementation Steps:

1. **Copy `ambient.wgsl` → `deep-field.wgsl`** (keep as starting point)
2. **Add curl noise function** for flow fields:

```wgsl
// 2D curl noise — creates divergence-free flow
fn curlNoise(p: vec2<f32>) -> vec2<f32> {
    let eps = 0.01;
    let n1 = noise(p + vec2(eps, 0.0));
    let n2 = noise(p - vec2(eps, 0.0));
    let n3 = noise(p + vec2(0.0, eps));
    let n4 = noise(p - vec2(0.0, eps));
    let dx = (n2 - n1) / (2.0 * eps);
    let dy = (n4 - n3) / (2.0 * eps);
    return vec2(dy, -dx); // Perpendicular gradient
}
```

3. **Add particle trail system**: Thousands of particles advected by curl noise, leaving luminous trails. Use a **ping-pong buffer** (two textures, swap each frame) to accumulate trails.

4. **Add reaction-diffusion**: Slow Turing pattern for organic texture overlay. Run at **quarter resolution** (e.g., 480x270 for 1920x1080) and upscale with bilinear filtering for performance.

5. **Add time-of-day modulation**: Pass `time_of_day` uniform (0=dawn, 1=noon, 2=dusk, 3=night). Shift hue of palette by ±30° based on this value.

#### Uniform Buffer Expansion:

```wgsl
struct Uniforms {
    time: f32,
    resolution_x: f32,
    resolution_y: f32,
    mouse_x: f32,
    mouse_y: f32,
    companion_state: f32,
    mood_hue: f32,        // NEW: base hue shift (0-360)
    time_of_day: f32,     // NEW: 0.0-1.0
    audio_spectrum_16: array<f32, 16>, // NEW: optional
    _pad: vec2<f32>,
}
```

#### Performance Budget:
- Background: 1.5ms
- Trail accumulation (ping-pong): 0.5ms
- Total: **2.0ms max**

If slower, reduce particle count or trail resolution.

---

### 2.2 Phase 2: `glass.wgsl` (New Shader)

**File:** `shell/aura-shell/src/shaders/glass.wgsl`
**Status:** 🆕 New shader

Renders liquid glass surfaces with realistic refraction, blur, and chromatic aberration.

#### Technique: Screen-Space Blur + Refraction

Since true glass refraction requires ray tracing or rendering the scene twice, we use **screen-space approximations**:

```wgsl
// 1. Render the "behind" content to a texture (already done — it's the background)
// 2. In glass shader, sample the background texture with UV distortion
// 3. Apply Gaussian blur based on depth
// 4. Add chromatic aberration at edges
// 5. Add Fresnel edge brightening

// UV distortion based on surface curvature (faked with SDF gradient)
fn glass_refraction(uv: vec2<f32>, distortion: f32) -> vec2<f32> {
    return uv + (noise(uv * 10.0) - 0.5) * distortion;
}

// Variable-radius blur (gaussian with radius based on depth)
fn glass_blur(tex: texture_2d<f32>, uv: vec2<f32>, radius: f32) -> vec3<f32> {
    var col = vec3(0.0);
    var weight = 0.0;
    for (var i = -3; i <= 3; i++) {
        for (var j = -3; j <= 3; j++) {
            let w = exp(-0.5 * (f32(i*i + j*j)) / (radius * radius));
            let sample_uv = uv + vec2(f32(i), f32(j)) * radius / resolution;
            col += textureSample(tex, sampler, sample_uv).rgb * w;
            weight += w;
        }
    }
    return col / weight;
}

// Chromatic aberration: separate RGB channels
fn glass_chromatic(tex: texture_2d<f32>, uv: vec2<f32>, strength: f32) -> vec3<f32> {
    let r = textureSample(tex, sampler, uv + vec2(strength, 0.0)).r;
    let g = textureSample(tex, sampler, uv).g;
    let b = textureSample(tex, sampler, uv - vec2(strength, 0.0)).b;
    return vec3(r, g, b);
}

// Fresnel: edge = more reflection, center = more refraction
fn fresnel(view_dir: vec3<f32>, normal: vec3<f32>, power: f32) -> f32 {
    return pow(1.0 - max(dot(view_dir, normal), 0.0), power);
}
```

#### Implementation Steps:

1. **Create an off-screen render target** for the background (before UI)
2. **Pass this texture** to the glass shader
3. **For each glass surface**: Compute its screen-space rectangle, sample the background texture with distortion, apply blur, add Fresnel edge glow
4. **Optimization**: Only blur the region underneath the glass surface, not the entire screen

#### Performance Budget:
- Glass surfaces (all combined): **1.0ms max**

---

### 2.3 Phase 3: `orb.wgsl` (New Shader)

**File:** `shell/aura-shell/src/shaders/orb.wgsl`
**Status:** 🆕 New shader

Dedicated shader for the companion orb with state-based visual effects.

#### Vertex Shader:

```wgsl
// Render a billboard quad that always faces the camera
// Position is in screen-space pixels (2D)

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) world_pos: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VertexOutput {
    var pos = array<vec2<f32>, 6>(...); // standard quad
    var out: VertexOutput;
    out.uv = pos[vi] * 0.5 + 0.5;
    out.clip_pos = vec4(orb_position + pos[vi] * orb_size, 0.0, 1.0);
    out.world_pos = orb_position + pos[vi] * orb_size;
    return out;
}
```

#### Fragment Shader — State-Based Rendering:

```wgsl
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv - 0.5; // Centered UV
    let dist = length(uv);
    let state = u.companion_state;
    
    var col: vec3<f32>;
    var alpha: f32 = 0.0;
    
    if (state < 0.5) {
        // Idle: gentle cyan glow, slow pulse
        col = orb_idle(uv, dist, u.time);
    } else if (state < 1.5) {
        // Listening: amber, expanding rings, sonar
        col = orb_listening(uv, dist, u.time);
    } else if (state < 2.5) {
        // Thinking: violet, churning particles, sparks
        col = orb_thinking(uv, dist, u.time);
    } else if (state < 3.5) {
        // Acting: emerald, rapid confident pulse
        col = orb_acting(uv, dist, u.time);
    } else {
        // Speaking: large cyan, waveform visualization
        col = orb_speaking(uv, dist, u.time, u.audio_spectrum);
    }
    
    return vec4(col, alpha);
}
```

#### Implementation Steps:

1. **Create a separate render pass** for the orb (after background, before UI)
2. **Use additive blending** (`BlendState::ALPHA_BLENDING` or custom additive)
3. **For the "speaking" state**: Pass audio spectrum data (16 bands) from the TTS engine or audio pipeline
4. **For the "thinking" state**: Use a small particle system (64-128 particles) orbiting the center

#### Performance Budget:
- Orb (all states): **0.5ms max**

---

### 2.4 Phase 4: Update `shapes.wgsl`

**File:** `shell/aura-shell/src/shaders/shapes.wgsl`
**Status:** 🔧 Existing, expand

#### Additions:

1. **Variable border radius**: Add a `corner_radius` parameter that can change per-instance (already partially there, but make it dynamic)

2. **Glow system**: Add `glow_color` and `glow_intensity` to `ShapeInstance`:

```wgsl
struct ShapeInstance {
    center: vec2<f32>,
    half_size: vec2<f32>,
    color: vec4<f32>,
    params: vec4<f32>,      // x=corner_radius, y=shape_type, z=glow_radius, w=outline
    glow_color: vec4<f32>,    // NEW
    glow_intensity: f32,      // NEW (passed via padding or extra vec4)
}
```

3. **Shape types expanded**:
   - `0.0`: Rounded rectangle
   - `1.0`: Circle
   - `2.0`: Ring
   - `3.0`: Pill (capsule) — NEW
   - `4.0`: Diamond — NEW (for notification icons, etc.)

4. **Hover state handling**: The CPU will update `glow_intensity` and `corner_radius` when mouse is over a shape, creating the "breathing" effect.

---

### 2.5 Phase 5: Update `text.wgsl`

**File:** `shell/aura-shell/src/shaders/text.wgsl`
**Status:** 🔧 Existing, expand

#### Additions for Kinetic Typography:

1. **Per-glyph weight animation**: Pass a `weight_offset` per glyph instance:

```wgsl
struct GlyphInstance {
    position: vec2<f32>,
    tex_coords: vec2<f32>,
    size: vec2<f32>,
    color: vec4<f32>,
    weight_offset: f32,     // NEW: -1.0 to +1.0, animates for kinetic effect
}
```

2. **Implementation**: The CPU updates `weight_offset` based on:
   - Which word the companion is currently speaking (if TTS active)
   - Cursor position (nearby glyphs get subtle weight boost)
   - Important keywords (AI-detected, gets weight boost)

3. **Visual effect**: In the fragment shader, sample the font atlas with a slight offset based on `weight_offset` to simulate bold/thin:

```wgsl
// Simplified: offset texture sample to create bold/thin illusion
let bold_uv = in.tex_coords + weight_offset * 0.01;
let alpha = textureSample(font_atlas, sampler, bold_uv).r;
```

---

## 3. Renderer Architecture Changes

### 3.1 Current Render Loop (`renderer.rs`)

```rust
// Current (simplified):
fn render(&mut self) {
    // 1. Background pass (ambient.wgsl)
    // 2. Shape pass (shapes.wgsl)
    // 3. Text pass (text.wgsl)
}
```

### 3.2 New Render Loop

```rust
// New (simplified):
fn render(&mut self) {
    // 1. Background pass (deep-field.wgsl)
    //    Output: background_texture (for glass refraction)
    
    // 2. Orb pass (orb.wgsl)
    //    Blend: additive, writes to same framebuffer
    
    // 3. Glass surfaces pass (glass.wgsl)
    //    Input: background_texture
    //    Output: glass_composite (windows, rail, command bar, etc.)
    
    // 4. Solid shapes pass (shapes.wgsl)
    //    Non-glass UI elements, progress bars, indicators
    
    // 5. Text pass (text.wgsl)
    //    All text rendering, with kinetic support
    
    // 6. Post-processing (optional)
    //    Vignette, chromatic aberration, film grain
}
```

### 3.3 New Render Pipeline Objects

Add to `Renderer` struct in `renderer.rs`:

```rust
pub struct Renderer {
    // ... existing fields ...
    
    // NEW: Background texture for glass refraction
    background_texture: wgpu::Texture,
    background_view: wgpu::TextureView,
    
    // NEW: Glass pipeline
    glass_pipeline: wgpu::RenderPipeline,
    glass_bind_group: wgpu::BindGroup,
    
    // NEW: Orb pipeline
    orb_pipeline: wgpu::RenderPipeline,
    orb_uniform_buffer: wgpu::Buffer,
    orb_vertex_buffer: wgpu::Buffer,
    
    // NEW: Post-processing (optional)
    post_pipeline: wgpu::RenderPipeline,
    post_bind_group: wgpu::BindGroup,
}
```

### 3.4 Texture Management

**Background Texture** (for glass refraction):
- Format: `Rgba8UnormSrgb` or `Rgba16Float` (for HDR glass)
- Size: Same as screen resolution
- Usage: `RENDER_ATTACHMENT | TEXTURE_BINDING`
- Updated every frame before glass pass

**Implementation**:

```rust
// After background pass, copy framebuffer to background_texture
// OR: render background to background_texture directly, then composite

// Preferred approach: render background to offscreen texture
let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });

// Pass 1: Background → background_texture
{
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &background_view,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    });
    pass.set_pipeline(&self.bg_pipeline);
    // ... draw fullscreen quad
}

// Pass 2: Glass surfaces (read background_texture)
{
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &frame_view, // main framebuffer
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    });
    pass.set_pipeline(&self.glass_pipeline);
    pass.set_bind_group(0, &self.glass_bind_group, &[]);
    // ... draw glass surfaces
}
```

---

## 4. UI Component Implementation

### 4.1 Glass Rail (`shell/aura-shell/src/rail.rs` — NEW FILE)

**Component:** Floating sidebar with glass effect, expandable on hover

```rust
// Rail.rs — new module

pub struct GlassRail {
    pub expanded: bool,
    pub hover_time: Instant,
    pub width: f32,           // 64.0 (collapsed) → 200.0 (expanded)
    pub items: Vec<RailItem>,
    pub active_app: Option<String>,
}

pub struct RailItem {
    pub icon: GlyphId,        // from font atlas
    pub label: String,
    pub app_id: String,
    pub notification_count: u32,
    pub hover_state: f32,     // 0.0-1.0, animated
}

impl GlassRail {
    pub fn update(&mut self, mouse_pos: Vec2, dt: f32) {
        // Check if mouse is near left edge
        let near_rail = mouse_pos.x < 100.0;
        
        if near_rail {
            self.hover_time += dt;
            self.expanded = self.hover_time > 0.3; // 300ms delay
        } else {
            self.hover_time = 0.0;
            self.expanded = false;
        }
        
        // Animate width with spring physics
        let target_width = if self.expanded { 200.0 } else { 64.0 };
        self.width = lerp_spring(self.width, target_width, dt, 12.0, 0.8);
    }
    
    pub fn render(&self, renderer: &mut Renderer) {
        // Render as glass surface (using glass.wgsl)
        let rail_rect = Rect {
            x: 12.0,
            y: screen_height * 0.5 - 350.0,
            width: self.width,
            height: 700.0.min(screen_height - 48.0),
        };
        
        renderer.draw_glass_surface(rail_rect, GlassParams {
            blur_radius: 40.0,
            tint: Color::rgba(10, 10, 30, 0.6),
            border_radius: 24.0,
            glow: if self.expanded { Some(Glow::cyan(0.3)) } else { None },
        });
        
        // Render icons
        for (i, item) in self.items.iter().enumerate() {
            let icon_pos = Vec2::new(32.0, rail_rect.y + 40.0 + i as f32 * 56.0);
            renderer.draw_icon(item.icon, icon_pos, 24.0, item.hover_state);
            
            // Render label if expanded
            if self.width > 100.0 {
                let label_opacity = (self.width - 100.0) / 100.0; // fade in
                let label_pos = Vec2::new(64.0, icon_pos.y);
                renderer.draw_text(&item.label, label_pos, 13.0, Color::secondary(), label_opacity);
            }
        }
        
        // Active indicator dot
        if let Some(active) = &self.active_app {
            if let Some(idx) = self.items.iter().position(|i| i.app_id == *active) {
                let dot_pos = Vec2::new(18.0, rail_rect.y + 40.0 + idx as f32 * 56.0);
                renderer.draw_glowing_dot(dot_pos, 3.0, Color::cyan(), 0.6);
            }
        }
    }
}
```

### 4.2 Command Bar (`shell/aura-shell/src/command_bar.rs` — NEW FILE)

**Component:** Bottom-center floating command bar with expandable states

```rust
pub struct CommandBar {
    pub state: CommandBarState,
    pub width: f32,           // 400.0 (rest) → 600.0 (active)
    pub text: String,
    pub cursor_position: usize,
    pub suggestions: Vec<String>,
    pub conversation_history: Vec<ConversationMessage>,
    pub companion_orb_offset: Vec2, // Where the orb floats when active
}

pub enum CommandBarState {
    Rest,           // Small, subtle, placeholder text
    Active,         // Expanded, typing
    VoiceListening, // Shrunk to orb, waveform
    VoiceSimulate,  // Text input as speech
}

impl CommandBar {
    pub fn update(&mut self, dt: f32, input: &InputState) {
        match self.state {
            Rest => {
                if input.mouse_clicked_on_bar || input.key_pressed(Key::Super) {
                    self.state = Active;
                }
                self.width = lerp_spring(self.width, 400.0, dt, 10.0, 0.9);
            }
            Active => {
                if input.key_pressed(Key::Escape) || input.lost_focus {
                    self.state = Rest;
                }
                self.width = lerp_spring(self.width, 600.0, dt, 10.0, 0.9);
                
                // Handle text input
                self.text.push_str(&input.text_input);
                if input.key_pressed(Key::Return) && !self.text.is_empty() {
                    // Send to companion
                    self.send_to_companion();
                }
            }
            VoiceListening => {
                self.width = lerp_spring(self.width, 200.0, dt, 15.0, 0.9);
                // Get audio waveform from microphone
            }
            VoiceSimulate => {
                // Text typed is treated as speech input
                self.width = lerp_spring(self.width, 400.0, dt, 10.0, 0.9);
            }
        }
    }
    
    pub fn render(&self, renderer: &mut Renderer) {
        let bar_rect = Rect::centered_at(
            Vec2::new(screen_width * 0.5, screen_height - 64.0),
            self.width, 48.0
        );
        
        // Render glass surface
        renderer.draw_glass_surface(bar_rect, GlassParams {
            blur_radius: 24.0,
            tint: Color::rgba(18, 18, 44, 0.85),
            border_radius: 999.0, // Full capsule
            glow: match self.state {
                Rest => Some(Glow::cyan(0.05)),
                Active => Some(Glow::cyan(0.15)),
                VoiceListening => Some(Glow::amber(0.2)),
                VoiceSimulate => Some(Glow::cyan(0.1)),
            },
            border_color: match self.state {
                Active => Some(Color::rgba(0, 210, 255, 0.2)),
                VoiceListening => Some(Color::rgba(255, 184, 0, 0.3)),
                _ => None,
            },
        });
        
        // Render text or placeholder
        match self.state {
            Rest => {
                renderer.draw_text("Ask Aura or type a command...", bar_rect.center(), 14.0, Color::muted(), 0.5);
            }
            Active => {
                renderer.draw_text(&self.text, bar_rect.position + Vec2::new(56.0, 0.0), 14.0, Color::primary(), 1.0);
                // Draw cursor
                let cursor_x = text_width(&self.text[..self.cursor_position], 14.0);
                renderer.draw_rect(
                    Rect::new(bar_rect.x + 56.0 + cursor_x, bar_rect.y + 12.0, 2.0, 24.0),
                    Color::cyan(), 0.0
                );
                
                // Draw suggestions above
                if !self.suggestions.is_empty() {
                    self.render_suggestions(renderer, bar_rect);
                }
                
                // Draw conversation history above
                if !self.conversation_history.is_empty() {
                    self.render_conversation(renderer, bar_rect);
                }
            }
            VoiceListening => {
                // Draw waveform visualization
                renderer.draw_waveform(bar_rect, &self.audio_waveform);
            }
            _ => {}
        }
        
        // Draw companion icon on left
        let icon_pos = Vec2::new(bar_rect.x + 24.0, bar_rect.center_y());
        renderer.draw_orb_icon(icon_pos, 10.0, match self.state {
            VoiceListening => Color::amber(),
            _ => Color::cyan(),
        });
    }
    
    fn render_suggestions(&self, renderer: &mut Renderer, bar_rect: &Rect) {
        let suggestion_rect = Rect::new(
            bar_rect.x, bar_rect.y - 40.0 * self.suggestions.len() as f32 - 8.0,
            bar_rect.width, 40.0 * self.suggestions.len() as f32
        );
        renderer.draw_glass_surface(suggestion_rect, GlassParams {
            blur_radius: 20.0,
            tint: Color::rgba(18, 18, 44, 0.9),
            border_radius: 16.0,
            glow: None,
        });
        
        for (i, suggestion) in self.suggestions.iter().enumerate() {
            let y = suggestion_rect.y + 20.0 + i as f32 * 40.0;
            renderer.draw_text(suggestion, Vec2::new(suggestion_rect.x + 16.0, y), 13.0, Color::secondary(), 0.8);
        }
    }
    
    fn render_conversation(&self, renderer: &mut Renderer, bar_rect: &Rect) {
        // Render conversation history as floating translucent cards above the bar
        let card_height = 48.0;
        let total_height = card_height * self.conversation_history.len() as f32 + 8.0 * (self.conversation_history.len() - 1) as f32;
        let start_y = bar_rect.y - total_height - 16.0;
        
        for (i, msg) in self.conversation_history.iter().enumerate().rev() {
            let card_rect = Rect::new(
                bar_rect.x + if msg.from_user { 0.0 } else { 40.0 },
                start_y + i as f32 * (card_height + 8.0),
                bar_rect.width - 40.0, card_height
            );
            
            renderer.draw_glass_surface(card_rect, GlassParams {
                blur_radius: 16.0,
                tint: if msg.from_user { Color::rgba(0, 210, 255, 0.08) } else { Color::rgba(255, 255, 255, 0.05) },
                border_radius: 16.0,
                glow: None,
            });
            
            renderer.draw_text(&msg.text, card_rect.position + Vec2::new(16.0, 0.0), 13.0, Color::primary(), 0.9);
        }
    }
}
```

### 4.3 Companion Orb (`shell/aura-shell/src/orb.rs` — NEW FILE)

**Component:** Stateful AI companion visual

```rust
pub struct CompanionOrb {
    pub state: OrbState,
    pub position: Vec2,       // Current position (screen-space)
    pub target_position: Vec2,
    pub size: f32,            // 24.0 (idle) to 64.0 (speaking)
    pub color: Color,
    pub glow_intensity: f32,
    pub trail: Vec<OrbTrailPoint>, // Fading trail
}

pub enum OrbState {
    Idle,
    Listening,
    Thinking,
    Acting,
    Speaking,
}

impl CompanionOrb {
    pub fn update(&mut self, dt: f32, companion_state: CompanionState) {
        // Map companion state to orb state
        self.state = match companion_state {
            CompanionState::Idle => OrbState::Idle,
            CompanionState::Listening => OrbState::Listening,
            CompanionState::Thinking => OrbState::Thinking,
            CompanionState::Acting => OrbState::Acting,
            CompanionState::Speaking => OrbState::Speaking,
        };
        
        // Animate size based on state
        let target_size = match self.state {
            OrbState::Idle => 24.0,
            OrbState::Listening => 48.0,
            OrbState::Thinking => 36.0,
            OrbState::Acting => 32.0,
            OrbState::Speaking => 64.0,
        };
        self.size = lerp_spring(self.size, target_size, dt, 15.0, 0.8);
        
        // Animate color
        self.color = match self.state {
            OrbState::Idle => Color::cyan(),
            OrbState::Listening => Color::amber(),
            OrbState::Thinking => Color::violet(),
            OrbState::Acting => Color::emerald(),
            OrbState::Speaking => Color::cyan(),
        };
        
        // Smooth movement to target
        self.position = lerp_spring(self.position, self.target_position, dt, 10.0, 0.9);
        
        // Add trail point
        self.trail.push(OrbTrailPoint {
            position: self.position,
            time: Instant::now(),
            color: self.color,
        });
        
        // Remove old trail points (> 5s)
        self.trail.retain(|p| p.time.elapsed().as_secs_f32() < 5.0);
    }
    
    pub fn render(&self, renderer: &mut Renderer) {
        // Render trail (fading arcs)
        for (i, point) in self.trail.iter().enumerate() {
            let age = point.time.elapsed().as_secs_f32();
            let opacity = 1.0 - age / 5.0;
            let trail_size = self.size * (1.0 - age / 5.0) * 0.5;
            renderer.draw_glowing_circle(point.position, trail_size, point.color, opacity * 0.3);
        }
        
        // Render orb using dedicated shader
        renderer.draw_orb(self.position, self.size, self.state, self.color);
    }
    
    pub fn move_to(&mut self, target: Vec2) {
        self.target_position = target;
    }
    
    pub fn attach_to_window(&mut self, window_id: WindowId) {
        // Float near the active window
        self.target_position = window_position(window_id) + Vec2::new(-40.0, 40.0);
    }
}
```

### 4.4 Liquid Windows (`shell/aura-shell/src/window.rs` — EVOLVE EXISTING)

**Component:** App windows with glass chrome, physics-based movement

```rust
pub struct LiquidWindow {
    pub id: WindowId,
    pub rect: Rect,           // Current position/size
    pub target_rect: Rect,    // Where it wants to be
    pub velocity: Vec2,      // Physics velocity
    pub state: WindowState,
    pub content: WindowContent,
    pub chrome: WindowChrome,
    pub focus_level: f32,     // 0.0 (unfocused) to 1.0 (focused)
    pub elevation: f32,       // Shadow depth
}

pub enum WindowState {
    Normal,
    Minimized,     // Flowed to rail
    Maximized,     // Fullscreen with liquid expansion
    Dragging,      // Being moved by user
    Closing,       // Shrinking animation
}

impl LiquidWindow {
    pub fn update(&mut self, dt: f32) {
        match self.state {
            WindowState::Normal => {
                // Spring physics to target position
                let force = (self.target_rect.position - self.rect.position) * 100.0;
                self.velocity += force * dt;
                self.velocity *= 0.9; // Damping
                self.rect.position += self.velocity * dt;
                
                // Size spring
                self.rect.size = lerp_spring(self.rect.size, self.target_rect.size, dt, 8.0, 0.9);
                
                // Focus glow
                let target_focus = if self.is_focused { 1.0 } else { 0.0 };
                self.focus_level = lerp(self.focus_level, target_focus, dt * 5.0);
            }
            WindowState::Minimized => {
                // Animate to rail position
                let rail_target = rail_position_for_app(self.content.app_id);
                self.rect.position = lerp_spring(self.rect.position, rail_target, dt, 15.0, 0.9);
                self.rect.size = lerp_spring(self.rect.size, Vec2::new(0.0, 0.0), dt, 15.0, 0.9);
            }
            WindowState::Maximized => {
                self.rect = Rect::full_screen();
            }
            WindowState::Closing => {
                self.rect.size *= 0.95; // Shrink
                self.rect.position += (self.rect.center() - self.rect.position) * 0.1; // Collapse to center
                if self.rect.size.x < 10.0 {
                    self.should_destroy = true;
                }
            }
            _ => {}
        }
        
        // Elevation based on focus
        self.elevation = lerp(self.elevation, self.focus_level * 4.0, dt * 3.0);
    }
    
    pub fn render(&self, renderer: &mut Renderer) {
        if self.state == WindowState::Minimized && self.rect.size.x < 10.0 {
            return; // Too small to render
        }
        
        // Glass surface
        renderer.draw_glass_surface(self.rect, GlassParams {
            blur_radius: 28.0 + self.elevation * 4.0,
            tint: Color::rgba(18, 18, 44, 0.85 + self.focus_level * 0.1),
            border_radius: 20.0,
            glow: if self.focus_level > 0.5 {
                Some(Glow::cyan(0.1 * self.focus_level))
            } else { None },
            border_color: if self.focus_level > 0.5 {
                Some(Color::rgba(0, 210, 255, 0.15 * self.focus_level))
            } else { None },
        });
        
        // Window content (opaque area)
        let content_rect = self.rect.inset(1.0); // 1px inset for border
        content_rect = content_rect.with_height(content_rect.height - 32.0); // chrome area
        content_rect = content_rect.with_position(content_rect.position + Vec2::new(0.0, 32.0));
        renderer.draw_rounded_rect(content_rect, Color::rgba(6, 6, 20, 0.6), 16.0);
        
        // Chrome (invisible grab area, visible on hover)
        if self.hover_state > 0.0 {
            let title_rect = self.rect.with_height(32.0);
            renderer.draw_text(&self.content.title, title_rect.position + Vec2::new(16.0, 0.0), 13.0, Color::secondary(), self.hover_state);
            
            // Window controls (top-right)
            let controls_x = self.rect.right() - 48.0;
            renderer.draw_circle(Vec2::new(controls_x, title_rect.center_y()), 6.0, Color::rose(), self.hover_state);
            renderer.draw_circle(Vec2::new(controls_x + 16.0, title_rect.center_y()), 6.0, Color::amber(), self.hover_state);
            renderer.draw_circle(Vec2::new(controls_x + 32.0, title_rect.center_y()), 6.0, Color::emerald(), self.hover_state);
        }
        
        // Shadow
        renderer.draw_shadow(self.rect, self.elevation);
    }
    
    pub fn minimize(&mut self) {
        self.state = WindowState::Minimized;
        // Create a "flow" animation — the window stretches toward the rail
    }
    
    pub fn maximize(&mut self) {
        self.state = WindowState::Maximized;
        // Liquid ripple effect from center
    }
    
    pub fn close(&mut self) {
        self.state = WindowState::Closing;
        // Shrink to center with blur increase
    }
}
```

### 4.5 Notifications (`shell/aura-shell/src/notification.rs` — NEW FILE)

```rust
pub struct NotificationSystem {
    pub active: Vec<Notification>,
    pub queue: Vec<Notification>,
}

pub struct Notification {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub icon: NotificationIcon,
    pub urgency: Urgency,
    pub created_at: Instant,
    pub auto_dismiss: bool,
    pub rect: Rect,
    pub opacity: f32,
    pub offset_x: f32, // For slide-in animation
}

pub enum Urgency {
    Low,      // Subtle edge glow, no sound
    Normal,   // Standard notification
    High,     // Full companion attention, persistent
    Critical, // Full screen tint, requires explicit dismissal
}

impl NotificationSystem {
    pub fn update(&mut self, dt: f32) {
        for notif in &mut self.active {
            // Slide-in animation
            notif.offset_x = lerp_spring(notif.offset_x, 0.0, dt, 15.0, 0.9);
            notif.opacity = lerp_spring(notif.opacity, 1.0, dt, 10.0, 0.9);
            
            // Auto-dismiss
            if notif.auto_dismiss && notif.created_at.elapsed().as_secs() > 5 {
                notif.opacity = lerp(notif.opacity, 0.0, dt * 3.0);
                notif.offset_x += 100.0 * dt; // Slide out
            }
        }
        
        // Remove faded notifications
        self.active.retain(|n| n.opacity > 0.01);
    }
    
    pub fn render(&self, renderer: &mut Renderer) {
        for (i, notif) in self.active.iter().enumerate() {
            let y_offset = i as f32 * 100.0; // Stack offset
            let rect = Rect::new(
                screen_width - 340.0 + notif.offset_x,
                20.0 + y_offset,
                320.0, 80.0
            );
            
            // Glass card
            renderer.draw_glass_surface(rect, GlassParams {
                blur_radius: 24.0,
                tint: Color::rgba(18, 18, 44, 0.92),
                border_radius: 16.0,
                glow: match notif.urgency {
                    Urgency::High => Some(Glow::rose(0.2)),
                    Urgency::Critical => Some(Glow::rose(0.4)),
                    _ => None,
                },
            });
            
            // Icon
            let icon_pos = rect.position + Vec2::new(16.0, 20.0);
            renderer.draw_notification_icon(icon_pos, notif.icon);
            
            // Title
            renderer.draw_text(&notif.title, rect.position + Vec2::new(48.0, 8.0), 13.0, Color::primary(), notif.opacity);
            
            // Body
            renderer.draw_text(&notif.body, rect.position + Vec2::new(48.0, 28.0), 12.0, Color::secondary(), notif.opacity * 0.8);
            
            // Urgency indicator
            match notif.urgency {
                Urgency::Critical => {
                    renderer.draw_rect_border(rect, Color::rose(), 2.0);
                }
                Urgency::High => {
                    renderer.draw_rect_border(rect, Color::rgba(255, 94, 138, 0.5), 1.0);
                }
                _ => {}
            }
        }
    }
}
```

---

## 5. Animation System

### 5.1 Spring Physics

All animations should use **spring physics** instead of simple lerp for a more organic feel:

```rust
/// Spring-damper system for smooth, bouncy animations
pub struct Spring {
    pub stiffness: f32,      // Higher = faster (10-20 for UI)
    pub damping: f32,        // 0.0 = oscillates forever, 1.0 = no oscillation (0.7-0.9 for UI)
    pub velocity: f32,
}

impl Spring {
    pub fn update(&mut self, current: f32, target: f32, dt: f32) -> f32 {
        let force = (target - current) * self.stiffness;
        self.velocity += force * dt;
        self.velocity *= self.damping;
        current + self.velocity * dt
    }
}

/// Simplified helper for common case
pub fn lerp_spring(current: f32, target: f32, dt: f32, stiffness: f32, damping: f32) -> f32 {
    let force = (target - current) * stiffness;
    let velocity = force * dt; // Simplified — in real impl, store velocity in component
    current + velocity * damping
}

/// For Vec2
pub fn lerp_spring_vec2(current: Vec2, target: Vec2, dt: f32, stiffness: f32, damping: f32) -> Vec2 {
    Vec2::new(
        lerp_spring(current.x, target.x, dt, stiffness, damping),
        lerp_spring(current.y, target.y, dt, stiffness, damping),
    )
}
```

### 5.2 Animation Manager

```rust
pub struct AnimationManager {
    pub animations: Vec<Animation>,
}

pub struct Animation {
    pub id: u64,
    pub target: AnimationTarget,
    pub property: AnimatedProperty,
    pub from: f32,
    pub to: f32,
    pub duration: f32,        // seconds
    pub elapsed: f32,
    pub easing: EasingFunction,
    pub on_complete: Option<Box<dyn FnOnce()>>,
}

pub enum AnimationTarget {
    Window(WindowId),
    Rail,
    CommandBar,
    Orb,
    Notification(u64),
}

pub enum AnimatedProperty {
    PositionX, PositionY,
    Width, Height,
    Opacity,
    GlowIntensity,
    BorderRadius,
    Scale,
}

pub enum EasingFunction {
    Standard,    // cubic-bezier(0.4, 0.0, 0.2, 1)
    Spring,      // cubic-bezier(0.34, 1.56, 0.64, 1)
    Glide,       // cubic-bezier(0.0, 0.0, 0.2, 1)
    Snap,        // cubic-bezier(0.4, 0.0, 1, 1)
    Liquid,      // cubic-bezier(0.23, 1, 0.32, 1)
}

impl AnimationManager {
    pub fn update(&mut self, dt: f32) {
        for anim in &mut self.animations {
            anim.elapsed += dt;
            let progress = (anim.elapsed / anim.duration).min(1.0);
            let eased = apply_easing(progress, anim.easing);
            let value = lerp(anim.from, anim.to, eased);
            
            // Apply to target
            match &anim.target {
                AnimationTarget::Window(id) => {
                    // Update window property
                }
                // ... other targets
            }
        }
        
        // Remove completed animations
        self.animations.retain(|a| {
            if a.elapsed >= a.duration {
                if let Some(callback) = a.on_complete.take() {
                    callback();
                }
                false
            } else {
                true
            }
        });
    }
}
```

---

## 6. Theme System Integration

### 6.1 Dynamic Theme Updates

The existing theme system in `shell/themes/src/lib.rs` needs to support **real-time updates**:

```rust
// In themes/src/lib.rs

pub struct ThemeEngine {
    pub current: Theme,
    pub target: Theme,        // For smooth transitions
    pub transition_progress: f32,
    pub transition_duration: f32,
}

impl ThemeEngine {
    /// Update theme based on time of day, companion state, and user preference
    pub fn update(&mut self, context: &UIContext, dt: f32) {
        // Compute target theme
        let mut target = self.current.clone();
        
        // Time-of-day shift
        let hour = context.time.hour();
        let time_shift = (hour as f32 / 24.0) * 2.0 * PI;
        let hue_shift = sin(time_shift) * 30.0; // ±30 degrees
        target.colors.accent = shift_hue(target.colors.accent, hue_shift);
        
        // Companion state override
        match context.companion_state {
            CompanionState::Listening => {
                target.colors.accent = Color::amber();
            }
            CompanionState::Thinking => {
                target.colors.accent = Color::violet();
            }
            CompanionState::Acting => {
                target.colors.accent = Color::emerald();
            }
            _ => {}
        }
        
        // Smooth transition
        if self.current != target {
            self.target = target;
            self.transition_progress += dt / self.transition_duration;
            if self.transition_progress >= 1.0 {
                self.current = self.target.clone();
                self.transition_progress = 0.0;
            }
        }
    }
    
    /// Get interpolated color between current and target
    pub fn accent_color(&self) -> Color {
        if self.transition_progress == 0.0 {
            self.current.colors.accent
        } else {
            lerp_color(self.current.colors.accent, self.target.colors.accent, self.transition_progress)
        }
    }
}
```

### 6.2 Shader Uniform Updates

The renderer must pass theme data to shaders every frame:

```rust
// In renderer.rs

fn update_uniforms(&mut self, theme: &ThemeEngine, context: &UIContext) {
    let uniforms = Uniforms {
        time: context.elapsed_time,
        resolution_x: self.width as f32,
        resolution_y: self.height as f32,
        mouse_x: context.mouse.x,
        mouse_y: context.mouse.y,
        companion_state: context.companion_state as f32,
        mood_hue: theme.accent_color().hue(),
        time_of_day: context.time_of_day,
        audio_spectrum: context.audio_spectrum,
        ..Default::default()
    };
    
    self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));
}
```

---

## 7. Performance Budgets

### 7.1 Frame Time Budget (16.67ms for 60fps)

| Pass | Budget | Notes |
|------|--------|-------|
| Background (deep-field.wgsl) | 2.0ms | Particle trails are expensive — reduce count if needed |
| Orb (orb.wgsl) | 0.5ms | Keep particle count low |
| Glass surfaces (glass.wgsl) | 1.0ms | Blur is expensive — use mipmaps or reduced resolution |
| Solid shapes (shapes.wgsl) | 1.0ms | SDF is fast, but many instances add up |
| Text (text.wgsl) | 1.0ms | Font atlas is efficient, but many glyphs add up |
| Post-processing | 0.5ms | Vignette, grain, optional |
| **Total GPU** | **6.0ms** | Leaves 10ms for CPU + safety margin |
| CPU (input, animation, physics) | 4.0ms | Spring physics, mouse tracking, state updates |
| **Total** | **10.0ms** | **~6ms safety margin** |

### 7.2 Optimization Strategies

1. **Background at reduced resolution**: Render background at 0.5x or 0.75x resolution and upscale. The blur of the glass effect hides the lower resolution.

2. **Glass blur with mipmaps**: Instead of computing Gaussian blur per pixel, pre-compute mipmaps of the background texture and sample from the appropriate mipmap level based on blur radius.

3. **Instanced rendering**: All shapes, text glyphs, and particles should use instanced rendering (single draw call per type).

4. **Occlusion culling**: Don't render windows or widgets that are fully occluded by other windows.

5. **LOD for particles**: When many particles are on screen, reduce their complexity (fewer trail segments, simpler shading).

6. **Adaptive quality**: If frame time exceeds 14ms, reduce background quality, disable glass refraction, or reduce particle count.

---

## 8. Testing & Validation

### 8.1 Visual Regression Tests

Create reference images for:
- Default desktop state (all components at rest)
- Companion in each state (idle, listening, thinking, acting, speaking)
- Window open/close/minimize animations (keyframes at 0%, 50%, 100%)
- Notification at different urgency levels
- Theme transitions (capture mid-transition)

### 8.2 Performance Tests

- Frame time histogram over 60 seconds
- GPU memory usage
- CPU usage during active use (typing, dragging, voice)
- Battery impact on laptops (power profiling)

### 8.3 Accessibility Tests

- Color contrast ratios for all text on all backgrounds
- Animation disable option (reduce motion)
- Screen reader compatibility (semantic labels for all UI elements)
- Keyboard-only navigation (all features accessible without mouse)
- Voice control (all actions can be triggered by voice)

---

## 9. File Structure

```
shell/aura-shell/src/
├── main.rs              # Event loop, window creation, top-level orchestration
├── renderer.rs          # wgpu pipeline setup, render loop, resource management
├── text.rs              # Font atlas, text layout, kinetic typography (expanded)
├── surface.rs           # Window/surface management (evolved → LiquidWindow)
├── shaders/
│   ├── deep-field.wgsl  # NEW: Background (replaces ambient.wgsl)
│   ├── glass.wgsl       # NEW: Liquid glass surfaces
│   ├── orb.wgsl         # NEW: Companion orb states
│   ├── shapes.wgsl      # UPDATED: SDF shapes with glow and variable radius
│   └── text.wgsl        # UPDATED: Kinetic typography support
├── rail.rs              # NEW: Glass rail sidebar
├── command_bar.rs       # NEW: Command bar with conversation stream
├── orb.rs               # NEW: Companion orb component
├── window.rs            # EVOLVED: Liquid window with physics
├── notification.rs      # NEW: Notification system
├── animation.rs         # NEW: Animation manager and spring physics
├── theme_engine.rs      # NEW: Dynamic theme interpolation
├── input.rs             # NEW: Unified input handling (mouse, keyboard, voice, gesture)
└── ui/                  # (existing, may contain layout helpers)
```

---

## 10. Dependencies

Add to `shell/aura-shell/Cargo.toml`:

```toml
[dependencies]
# Existing (keep all)
winit = { version = "0.30", features = ["rwh_06"] }
wgpu = { version = "24", features = ["glsl"] }
# ... etc ...

# NEW: Audio analysis for waveform visualization
# (optional, can be implemented later)
# spectrum-analyzer = "1.5"

# NEW: Color space conversions for HSL interpolation
# palette = "0.7"  # or implement manually to keep dependencies minimal

# NEW: Easing functions (or implement manually)
# easer = "0.3"
```

**Philosophy:** Keep dependencies minimal. Most animation/easing/color math can be implemented in ~100 lines each. Only add crates if they significantly reduce complexity.

---

## 11. Milestones & Delivery

### Sprint 1 (Week 1-2): Foundation
- [ ] Create `deep-field.wgsl` (background evolution)
- [ ] Update `shapes.wgsl` (variable radius, glow)
- [ ] Add spring physics to `animation.rs`
- [ ] Update theme system for dynamic accents
- [ ] **Demo:** New background with time-of-day shifting, spring-animated rail

### Sprint 2 (Week 3-4): Core Components
- [ ] Implement `glass.wgsl` and glass rendering pipeline
- [ ] Create `rail.rs` with hover expansion
- [ ] Evolve `command_bar.rs` with active state and conversation stream
- [ ] Create `orb.rs` with state machine
- [ ] **Demo:** Full desktop with rail, command bar, orb, all states

### Sprint 3 (Week 5-6): Windows & Polish
- [ ] Evolve `window.rs` with liquid animations
- [ ] Create `notification.rs` with whisper system
- [ ] Add window physics (inertia, spring)
- [ ] Implement kinetic typography
- [ ] **Demo:** Windows open/close/minimize with liquid effects, notifications, full interaction

### Sprint 4 (Week 7-8): Advanced & Integration
- [ ] Eye tracking integration (if hardware available)
- [ ] Gesture recognition (mouse as proxy)
- [ ] Performance optimization and adaptive quality
- [ ] Accessibility audit and fixes
- [ ] **Demo:** Full system, all features, performance profiling, accessibility test

---

## 12. Resources & References

### Design Inspiration
- [Apple Liquid Glass](https://developer.apple.com/design/human-interface-guidelines/liquid-glass) (spatial design)
- [Windows 11 Acrylic/Mica](https://docs.microsoft.com/en-us/windows/apps/design/style/acrylic) (materials)
- [Material Design 3](https://m3.material.io/) (motion, color)
- [Rive](https://rive.app/) (interactive animations)
- [Spline](https://spline.design/) (3D web design)

### Technical References
- [wgpu Best Practices](https://github.com/gfx-rs/wgpu/wiki/Performance-Tips)
- [WebGPU Shaders](https://www.w3.org/TR/WGSL/) (WGSL spec)
- [GPU Gems: Fluid Simulation](https://developer.nvidia.com/gpugems/gpugems/part-v-fluid-simulation)
- [The Book of Shaders](https://thebookofshaders.com/) (shader fundamentals)

### Shader Examples
- [Inigo Quilez's SDFs](https://iquilezles.org/articles/distfunctions2d/) (2D distance functions)
- [Shadertoy: Flow Fields](https://www.shadertoy.com/view/llXGzH) (curl noise)
- [Shadertoy: Reaction Diffusion](https://www.shadertoy.com/view/XsG3z1) (Turing patterns)

---

**End of Implementation Guide**

For questions, refer to `DESIGN_SYSTEM_2.md` for visual specifications, or contact the design team.

**Ready to build the future of computing.** 🚀
