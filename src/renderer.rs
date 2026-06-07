use miniquad::*;

use crate::mesh::GpuMesh;
use crate::shader;

/// 共通の描画インフラ（シェーダー + Pipeline）。
/// アプリ起動時に一度だけ生成し、すべての描画で使い回す。
pub struct GlbRenderer {
    pub(crate) pipeline: Pipeline,
}

#[cfg(feature = "macroquad")]
impl Default for GlbRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl GlbRenderer {
    #[cfg(feature = "macroquad")]
    pub fn new() -> Self {
        unsafe {
            let ctx =
                ::macroquad::window::get_internal_gl().quad_context as *mut dyn RenderingBackend;
            Self::with_ctx(&mut *ctx)
        }
    }

    #[cfg(not(feature = "macroquad"))]
    pub fn new(ctx: &mut dyn RenderingBackend) -> Self {
        Self::with_ctx(ctx)
    }

    fn with_ctx(ctx: &mut dyn RenderingBackend) -> Self {
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: shader::VERTEX_SRC,
                    fragment: shader::FRAGMENT_SRC,
                },
                shader::meta(),
            )
            .expect("シェーダーのコンパイルに失敗しました");

        let pipeline = ctx.new_pipeline(
            &GpuMesh::pipeline_layout(),
            &GpuMesh::vertex_attributes(),
            shader,
            PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );

        Self { pipeline }
    }
}
