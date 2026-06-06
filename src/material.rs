use glam::Vec4;
use miniquad::*;

pub struct GpuMaterial {
    pub texture: Option<TextureId>,
    pub base_color: Vec4,
}

impl GpuMaterial {
    pub fn from_rgba(
        ctx: &mut dyn RenderingBackend,
        width: u32,
        height: u32,
        rgba: &[u8],
        base_color: Vec4,
    ) -> Self {
        let texture = ctx.new_texture_from_rgba8(width as u16, height as u16, rgba);
        Self {
            texture: Some(texture),
            base_color,
        }
    }

    pub fn solid(ctx: &mut dyn RenderingBackend, base_color: Vec4) -> Self {
        // 1x1 白テクスチャ（base_colorをそのまま使う）
        let white = [255u8; 4];
        let texture = ctx.new_texture_from_rgba8(1, 1, &white);
        Self {
            texture: Some(texture),
            base_color,
        }
    }
}
