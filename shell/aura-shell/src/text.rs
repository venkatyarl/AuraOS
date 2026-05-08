//! Simple text rendering using fontdue + wgpu

use fontdue::Font;
use std::collections::HashMap;

/// A single glyph entry in the atlas
#[derive(Debug, Clone, Copy)]
pub struct GlyphInfo {
    pub uv_x: f32,
    pub uv_y: f32,
    pub uv_w: f32,
    pub uv_h: f32,
    pub width: f32,
    pub height: f32,
    pub bearing_x: f32,
    pub bearing_y: f32,
    pub advance: f32,
}

/// Texture atlas for glyph bitmaps
pub struct FontAtlas {
    pub texture: wgpu::Texture,
    pub texture_view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub glyphs: HashMap<(char, u32), GlyphInfo>,
    pub font: Font,
    pub size: f32,
    atlas_width: u32,
    atlas_height: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
}

impl FontAtlas {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, font_data: &[u8], size: f32) -> Self {
        let font = Font::from_bytes(font_data, fontdue::FontSettings::default())
            .expect("Failed to load font");

        let atlas_width = 512;
        let atlas_height = 512;

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Font Atlas"),
            size: wgpu::Extent3d {
                width: atlas_width,
                height: atlas_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Font Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        // Initialize with white pixel for missing glyphs
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(1),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );

        Self {
            texture,
            texture_view,
            sampler,
            glyphs: HashMap::new(),
            font,
            size,
            atlas_width,
            atlas_height,
            cursor_x: 2,
            cursor_y: 2,
            row_height: 0,
        }
    }

    pub fn get_or_rasterize(
        &mut self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        c: char,
    ) -> Option<GlyphInfo> {
        let key = (c, self.size as u32);
        if let Some(info) = self.glyphs.get(&key) {
            return Some(*info);
        }

        let (metrics, bitmap) = self.font.rasterize(c, self.size);
        if metrics.width == 0 || metrics.height == 0 {
            let info = GlyphInfo {
                uv_x: 0.0,
                uv_y: 0.0,
                uv_w: 0.0,
                uv_h: 0.0,
                width: 0.0,
                height: 0.0,
                bearing_x: 0.0,
                bearing_y: 0.0,
                advance: metrics.advance_width,
            };
            self.glyphs.insert(key, info);
            return Some(info);
        }

        // Check if we need to move to next row
        if self.cursor_x + metrics.width as u32 >= self.atlas_width {
            self.cursor_x = 2;
            self.cursor_y += self.row_height + 2;
            self.row_height = 0;
        }

        if self.cursor_y + metrics.height as u32 >= self.atlas_height {
            // Atlas full - should expand or use multiple atlases
            return None;
        }

        // Upload glyph bitmap to atlas
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: self.cursor_x,
                    y: self.cursor_y,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &bitmap,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(metrics.width as u32),
                rows_per_image: Some(metrics.height as u32),
            },
            wgpu::Extent3d {
                width: metrics.width as u32,
                height: metrics.height as u32,
                depth_or_array_layers: 1,
            },
        );

        let info = GlyphInfo {
            uv_x: self.cursor_x as f32 / self.atlas_width as f32,
            uv_y: self.cursor_y as f32 / self.atlas_height as f32,
            uv_w: metrics.width as f32 / self.atlas_width as f32,
            uv_h: metrics.height as f32 / self.atlas_height as f32,
            width: metrics.width as f32,
            height: metrics.height as f32,
            bearing_x: metrics.xmin as f32,
            bearing_y: metrics.ymin as f32,
            advance: metrics.advance_width,
        };

        self.cursor_x += metrics.width as u32 + 2;
        self.row_height = self.row_height.max(metrics.height as u32);

        self.glyphs.insert(key, info);
        Some(info)
    }

    pub fn measure_text(&self, text: &str) -> f32 {
        let mut width = 0.0;
        for c in text.chars() {
            let key = (c, self.size as u32);
            if let Some(glyph) = self.glyphs.get(&key) {
                width += glyph.advance;
            }
        }
        width
    }
}

/// Vertex for text quads
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TextVertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// Build vertices for rendering a string (output in NDC: -1 to 1)
pub fn build_text_vertices(
    atlas: &mut FontAtlas,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    text: &str,
    screen_x: f32,      // Pixel position on screen
    screen_y: f32,      // Pixel position on screen
    screen_w: f32,      // Screen width in pixels
    screen_h: f32,      // Screen height in pixels
    color: [f32; 4],
) -> Vec<TextVertex> {
    let mut vertices = Vec::new();
    let mut cursor_x = screen_x;

    // Scale factor: pixels → NDC
    let sx = 2.0 / screen_w;
    let sy = 2.0 / screen_h;

    for c in text.chars() {
        if let Some(glyph) = atlas.get_or_rasterize(device, queue, c) {
            if glyph.width == 0.0 {
                cursor_x += glyph.advance;
                continue;
            }

            let x0 = cursor_x + glyph.bearing_x;
            let y0 = screen_y - glyph.bearing_y - glyph.height;
            let x1 = x0 + glyph.width;
            let y1 = y0 + glyph.height;

            // Convert to NDC (flip Y because screen Y is top-down, NDC Y is bottom-up)
            let nx0 = x0 * sx - 1.0;
            let nx1 = x1 * sx - 1.0;
            let ny0 = 1.0 - y0 * sy;
            let ny1 = 1.0 - y1 * sy;

            let u0 = glyph.uv_x;
            let v0 = glyph.uv_y;
            let u1 = u0 + glyph.uv_w;
            let v1 = v0 + glyph.uv_h;

            // First triangle
            vertices.push(TextVertex { position: [nx0, ny0], uv: [u0, v0], color });
            vertices.push(TextVertex { position: [nx1, ny0], uv: [u1, v0], color });
            vertices.push(TextVertex { position: [nx1, ny1], uv: [u1, v1], color });

            // Second triangle
            vertices.push(TextVertex { position: [nx0, ny0], uv: [u0, v0], color });
            vertices.push(TextVertex { position: [nx1, ny1], uv: [u1, v1], color });
            vertices.push(TextVertex { position: [nx0, ny1], uv: [u0, v1], color });

            cursor_x += glyph.advance;
        }
    }

    vertices
}
