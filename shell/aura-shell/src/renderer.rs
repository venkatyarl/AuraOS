use std::sync::Arc;
use winit::window::Window;
use crate::TimeUniform;
use crate::text::{FontAtlas, TextVertex, build_text_vertices};
use crate::surface::SurfaceManager;


#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct ShapeInstance {
    center: [f32; 2],      // Pixel center
    half_size: [f32; 2],   // Half-width, half-height
    color: [f32; 4],       // RGBA
    params: [f32; 4],      // x=corner_radius, y=shape_type, z=glow, w=outline
}

pub struct Renderer {
    #[allow(dead_code)]
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    #[allow(dead_code)]
    surface_config: wgpu::SurfaceConfiguration,
    // Background
    bg_pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    // Text
    text_pipeline: wgpu::RenderPipeline,
    text_bind_group_layout: wgpu::BindGroupLayout,
    text_vertex_buffer: wgpu::Buffer,
    text_vertex_capacity: u64,
    font_atlas: Option<FontAtlas>,
    // UI Shapes
    shape_pipeline: wgpu::RenderPipeline,
    shape_vertex_buffer: wgpu::Buffer,
    shape_vertex_capacity: u64,
}

impl Renderer {
    pub async fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        // Create surface from Arc<Window> — wgpu gives 'static lifetime when owned
        let surface = instance.create_surface(window.clone()).expect("Failed to create surface");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find adapter");

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("AuraOS Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .expect("Failed to create device");

        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps.formats.iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        surface.configure(&device, &surface_config);

        // ── Uniform buffer (shared by bg and shapes) ─────────────────────────
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Time Uniform"),
            size: std::mem::size_of::<TimeUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let uniform_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Uniform Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        // ── Background pipeline ──────────────────────────────────────────────
        let bg_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Ambient Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ambient.wgsl").into()),
        });

        let bg_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("BG Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let bg_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("BG Render Pipeline"),
            layout: Some(&bg_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &bg_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        offset: 0,
                        shader_location: 0,
                        format: wgpu::VertexFormat::Float32x2,
                    }],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &bg_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let vertices: &[f32; 12] = &[
            -1.0, -1.0,  1.0, -1.0,  1.0,  1.0,
            -1.0, -1.0,  1.0,  1.0, -1.0,  1.0,
        ];

        use wgpu::util::DeviceExt;
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        // ── Text pipeline ────────────────────────────────────────────────────
        let text_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Text Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/text.wgsl").into()),
        });

        let text_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Text Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let text_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Text Pipeline Layout"),
            bind_group_layouts: &[&text_bind_group_layout],
            push_constant_ranges: &[],
        });

        let text_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Text Render Pipeline"),
            layout: Some(&text_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &text_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<TextVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x2 },
                        wgpu::VertexAttribute { offset: 8, shader_location: 1, format: wgpu::VertexFormat::Float32x2 },
                        wgpu::VertexAttribute { offset: 16, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
                    ],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &text_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let text_vertex_capacity = 4096 * std::mem::size_of::<TextVertex>() as u64;
        let text_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Text Vertex Buffer"),
            size: text_vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // ── Shapes pipeline ──────────────────────────────────────────────────
        let shape_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shape Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shapes.wgsl").into()),
        });

        let shape_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Shape Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let shape_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Shape Render Pipeline"),
            layout: Some(&shape_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shape_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ShapeInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &[
                        wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x2 },
                        wgpu::VertexAttribute { offset: 8, shader_location: 1, format: wgpu::VertexFormat::Float32x2 },
                        wgpu::VertexAttribute { offset: 16, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
                        wgpu::VertexAttribute { offset: 32, shader_location: 3, format: wgpu::VertexFormat::Float32x4 },
                    ],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shape_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let shape_vertex_capacity = 256 * std::mem::size_of::<ShapeInstance>() as u64;
        let shape_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Shape Instance Buffer"),
            size: shape_vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let font_atlas = load_system_font(&device, &queue);

        Self {
            window,
            device,
            queue,
            surface,
            surface_config,
            bg_pipeline,
            uniform_buffer,
            uniform_bind_group,
            vertex_buffer,
            text_pipeline,
            text_bind_group_layout,
            text_vertex_buffer,
            text_vertex_capacity,
            font_atlas,
            shape_pipeline,
            shape_vertex_buffer,
            shape_vertex_capacity,
        }
    }

    pub fn render(&mut self, uniform: TimeUniform, typed_text: &str, response_text: &str, surface_manager: &SurfaceManager, status_bar: &crate::StatusBarState) {
        self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniform]));

        let output = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Surface error: {e}");
                return;
            }
        };
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // ── Background ───────────────────────────────────────────────────────
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("BG Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.02, b: 0.03, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.bg_pipeline);
            pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.draw(0..6, 0..1);
        }

        // ── UI Shapes ────────────────────────────────────────────────────────
        let shapes = self.build_ui_shapes(uniform, surface_manager);
        if !shapes.is_empty() {
            let data = bytemuck::cast_slice(&shapes);
            let data_size = data.len() as u64;
            if data_size <= self.shape_vertex_capacity {
                self.queue.write_buffer(&self.shape_vertex_buffer, 0, data);

                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Shape Pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_pipeline(&self.shape_pipeline);
                pass.set_bind_group(0, &self.uniform_bind_group, &[]);
                pass.set_vertex_buffer(0, self.shape_vertex_buffer.slice(..data_size));
                pass.draw(0..6, 0..shapes.len() as u32);
            }
        }

        // ── Text ─────────────────────────────────────────────────────────────
        if let Some(atlas) = &mut self.font_atlas {
            let text_color = [0.9, 0.92, 0.96, 1.0];
            let response_color = [0.5, 0.8, 1.0, 1.0];
            let label_color = [0.7, 0.75, 0.85, 1.0];
            let highlight_color = [1.0, 1.0, 1.0, 1.0];

            let mut all_vertices = Vec::new();

            // ── Status bar ───────────────────────────────────────────────────────
            if status_bar.show_status_bar {
                let bar_y = 32.0;
                let status_color = [0.85, 0.88, 0.95, 1.0];
                let dim_color = [0.55, 0.60, 0.72, 1.0];

                // Left: active app
                if !status_bar.active_app.is_empty() {
                    let mut v = build_text_vertices(
                        atlas, &self.device, &self.queue,
                        &status_bar.active_app, 24.0, bar_y,
                        uniform.resolution_x, uniform.resolution_y,
                        status_color,
                    );
                    all_vertices.append(&mut v);
                }

                // Center: time
                if !status_bar.time.is_empty() {
                    let tw = atlas.measure_text(&status_bar.time);
                    let mut v = build_text_vertices(
                        atlas, &self.device, &self.queue,
                        &status_bar.time, (uniform.resolution_x - tw) * 0.5, bar_y,
                        uniform.resolution_x, uniform.resolution_y,
                        status_color,
                    );
                    all_vertices.append(&mut v);
                }

                // Right: network, battery, user
                let mut right_text = String::new();
                if status_bar.network_online {
                    right_text.push_str("NET");
                } else {
                    right_text.push('X');
                }
                if let Some(pct) = status_bar.battery_percent {
                    if !right_text.is_empty() { right_text.push_str(" | "); }
                    right_text.push_str(&format!("{}%", pct));
                }
                if !status_bar.user_name.is_empty() {
                    if !right_text.is_empty() { right_text.push_str(" | "); }
                    let initial = status_bar.user_name.chars().next().unwrap_or('?');
                    right_text.push_str(&format!("U:{}", initial));
                }
                if status_bar.wake_word_active {
                    if !right_text.is_empty() { right_text.push_str(" | "); }
                    right_text.push_str("AURA");
                }
                if !right_text.is_empty() {
                    let rw = atlas.measure_text(&right_text);
                    let mut v = build_text_vertices(
                        atlas, &self.device, &self.queue,
                        &right_text, uniform.resolution_x - rw - 24.0, bar_y,
                        uniform.resolution_x, uniform.resolution_y,
                        dim_color,
                    );
                    all_vertices.append(&mut v);
                }
            }

            // Typed text in command bar
            if !typed_text.is_empty() {
                let text_width = atlas.measure_text(typed_text);
                let screen_x = (uniform.resolution_x - text_width) * 0.5;
                let screen_y = uniform.resolution_y * 0.88;
                let mut v = build_text_vertices(
                    atlas, &self.device, &self.queue,
                    typed_text, screen_x, screen_y,
                    uniform.resolution_x, uniform.resolution_y,
                    text_color,
                );
                all_vertices.append(&mut v);
            }

            // Response text
            if !response_text.is_empty() {
                let resp_width = atlas.measure_text(response_text);
                let resp_x = (uniform.resolution_x - resp_width) * 0.5;
                let resp_y = uniform.resolution_y * 0.82;
                let mut v = build_text_vertices(
                    atlas, &self.device, &self.queue,
                    response_text, resp_x, resp_y,
                    uniform.resolution_x, uniform.resolution_y,
                    response_color,
                );
                all_vertices.append(&mut v);
            }

            // App grid labels
            if surface_manager.app_grid_visible {
                let cols = surface_manager.grid_columns();
                let card_w = 160.0;
                let card_h = 140.0;
                let gap = 24.0;
                let total_w = cols as f32 * card_w + (cols as f32 - 1.0) * gap;
                let start_x = (uniform.resolution_x - total_w) * 0.5;
                let start_y = uniform.resolution_y * 0.25;

                for (i, app) in surface_manager.apps.iter().enumerate() {
                    let col = i % cols;
                    let row = i / cols;
                    let cx = start_x + col as f32 * (card_w + gap) + card_w * 0.5;
                    let cy = start_y + row as f32 * (card_h + gap) + card_h * 0.5 + 50.0;

                    // App name
                    let name_w = atlas.measure_text(app.name);
                    let nx = cx - name_w * 0.5;
                    let ny = cy + card_h * 0.3;
                    let color = if i == surface_manager.selected_app_index {
                        highlight_color
                    } else {
                        label_color
                    };
                    let mut v = build_text_vertices(
                        atlas, &self.device, &self.queue,
                        app.name, nx, ny,
                        uniform.resolution_x, uniform.resolution_y,
                        color,
                    );
                    all_vertices.append(&mut v);
                }
            }

            // Surface card titles
            for surface in &surface_manager.surfaces {
                let (x, y, _w, _h) = surface.bounds;
                let _title_w = atlas.measure_text(&surface.title);
                let tx = x + 16.0;
                let ty = y + 28.0;
                let color = if surface.focused {
                    highlight_color
                } else {
                    label_color
                };
                let mut v = build_text_vertices(
                    atlas, &self.device, &self.queue,
                    &surface.title, tx, ty,
                    uniform.resolution_x, uniform.resolution_y,
                    color,
                );
                all_vertices.append(&mut v);
            }

            if !all_vertices.is_empty() {
                let vertex_data = bytemuck::cast_slice(&all_vertices);
                let data_size = vertex_data.len() as u64;
                if data_size <= self.text_vertex_capacity {
                    self.queue.write_buffer(&self.text_vertex_buffer, 0, vertex_data);

                    let text_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("Text Bind Group"),
                        layout: &self.text_bind_group_layout,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::TextureView(&atlas.texture_view),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::Sampler(&atlas.sampler),
                            },
                        ],
                    });

                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Text Pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_pipeline(&self.text_pipeline);
                    pass.set_bind_group(0, &text_bind_group, &[]);
                    pass.set_vertex_buffer(0, self.text_vertex_buffer.slice(..data_size));
                    pass.draw(0..all_vertices.len() as u32, 0..1);
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }

    fn build_ui_shapes(&self, uniform: TimeUniform, sm: &SurfaceManager) -> Vec<ShapeInstance> {
        let mut shapes = Vec::new();
        let w = uniform.resolution_x;
        let h = uniform.resolution_y;
        let companion_state = uniform.companion_state as i32;

        // ── Command bar (bottom center) ──────────────────────────────────────
        let bar_w = 520.0f32;
        let bar_h = 48.0f32;
        let bar_x = w * 0.5;
        let bar_y = h * 0.90;
        // Glass background
        shapes.push(ShapeInstance {
            center: [bar_x, bar_y],
            half_size: [bar_w * 0.5, bar_h * 0.5],
            color: [0.08, 0.10, 0.16, 0.65],
            params: [bar_h * 0.5, 0.0, 0.0, 0.0], // fully rounded
        });
        // Border glow
        shapes.push(ShapeInstance {
            center: [bar_x, bar_y],
            half_size: [bar_w * 0.5 + 2.0, bar_h * 0.5 + 2.0],
            color: [0.3, 0.5, 0.9, 0.3],
            params: [bar_h * 0.5 + 2.0, 0.0, 4.0, 0.0],
        });

        // ── Companion orb (bottom right) ─────────────────────────────────────
        let orb_r = 28.0f32;
        let orb_x = w - 60.0;
        let orb_y = h - 60.0;
        let (orb_r_val, orb_g, orb_b) = match companion_state {
            1 => (0.2, 0.8, 0.4),   // Listening - green
            2 => (0.9, 0.7, 0.2),   // Thinking - amber
            3 => (0.3, 0.6, 1.0),   // Acting - blue
            _ => (0.5, 0.5, 0.6),   // Idle - gray
        };
        // Glow
        shapes.push(ShapeInstance {
            center: [orb_x, orb_y],
            half_size: [orb_r + 12.0, orb_r + 12.0],
            color: [orb_r_val, orb_g, orb_b, 0.25],
            params: [orb_r + 12.0, 1.0, 8.0, 0.0],
        });
        // Core
        shapes.push(ShapeInstance {
            center: [orb_x, orb_y],
            half_size: [orb_r, orb_r],
            color: [orb_r_val, orb_g, orb_b, 0.9],
            params: [orb_r, 1.0, 0.0, 0.0],
        });

        // ── App grid ─────────────────────────────────────────────────────────
        if sm.app_grid_visible {
            // Dim overlay
            shapes.push(ShapeInstance {
                center: [w * 0.5, h * 0.5],
                half_size: [w * 0.5, h * 0.5],
                color: [0.0, 0.0, 0.0, 0.5],
                params: [0.0, 0.0, 0.0, 0.0],
            });

            let cols = sm.grid_columns();
            let card_w = 160.0;
            let card_h = 140.0;
            let gap = 24.0;
            let total_w = cols as f32 * card_w + (cols as f32 - 1.0) * gap;
            let start_x = (w - total_w) * 0.5 + card_w * 0.5;
            let start_y = h * 0.25 + card_h * 0.5;

            for (i, _app) in sm.apps.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let cx = start_x + col as f32 * (card_w + gap);
                let cy = start_y + row as f32 * (card_h + gap);
                let is_selected = i == sm.selected_app_index;

                // Card background
                shapes.push(ShapeInstance {
                    center: [cx, cy],
                    half_size: [card_w * 0.5, card_h * 0.5],
                    color: if is_selected {
                        [0.12, 0.18, 0.35, 0.75]
                    } else {
                        [0.08, 0.10, 0.16, 0.60]
                    },
                    params: [16.0, 0.0, if is_selected { 12.0 } else { 0.0 }, 0.0],
                });

                // Card border
                shapes.push(ShapeInstance {
                    center: [cx, cy],
                    half_size: [card_w * 0.5 + 1.0, card_h * 0.5 + 1.0],
                    color: if is_selected {
                        [0.4, 0.6, 1.0, 0.5]
                    } else {
                        [0.3, 0.35, 0.5, 0.2]
                    },
                    params: [17.0, 0.0, 0.0, 0.0],
                });
            }
        }

        // ── Surface cards ────────────────────────────────────────────────────
        for surface in &sm.surfaces {
            let (sx, sy, sw, sh) = surface.bounds;
            let cx = sx + sw * 0.5;
            let cy = sy + sh * 0.5;
            let is_focused = surface.focused;

            // Card background
            shapes.push(ShapeInstance {
                center: [cx, cy],
                half_size: [sw * 0.5, sh * 0.5],
                color: [0.06, 0.08, 0.14, 0.55],
                params: [12.0, 0.0, 0.0, 0.0],
            });

            // Focus glow
            if is_focused {
                shapes.push(ShapeInstance {
                    center: [cx, cy],
                    half_size: [sw * 0.5 + 3.0, sh * 0.5 + 3.0],
                    color: [0.3, 0.5, 0.9, 0.25],
                    params: [15.0, 0.0, 8.0, 0.0],
                });
            }

            // Border
            shapes.push(ShapeInstance {
                center: [cx, cy],
                half_size: [sw * 0.5 + 0.5, sh * 0.5 + 0.5],
                color: if is_focused {
                    [0.35, 0.5, 0.85, 0.4]
                } else {
                    [0.25, 0.3, 0.45, 0.2]
                },
                params: [12.5, 0.0, 0.0, 0.0],
            });
        }

        shapes
    }

    #[allow(dead_code)]
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
        }
    }
}

fn load_system_font(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<FontAtlas> {
    let font_paths = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/Library/Fonts/Arial.ttf",
    ];

    for path in &font_paths {
        if let Ok(data) = std::fs::read(path) {
            println!("  Font loaded: {path}");
            return Some(FontAtlas::new(device, queue, &data, 24.0));
        }
    }

    eprintln!("  Warning: No system font found. Text rendering disabled.");
    eprintln!("  Install fonts: sudo apt install fonts-dejavu-core");
    None
}
