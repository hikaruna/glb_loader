use miniquad::*;

#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [f32; 4],
    pub weights: [f32; 4],
}

#[allow(dead_code)]
pub struct GpuMesh {
    pub vertex_buffer: BufferId,
    pub index_buffer: BufferId,
    pub index_count: i32,
    pub bindings: Bindings,
}

impl GpuMesh {
    pub fn new(
        ctx: &mut dyn RenderingBackend,
        vertices: Vec<Vertex>,
        indices: Vec<u32>,
        _pipeline: &Pipeline,
        texture: TextureId,
    ) -> Self {
        let vertex_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&vertices),
        );
        let index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );
        let index_count = indices.len() as i32;

        let bindings = Bindings {
            vertex_buffers: vec![vertex_buffer],
            index_buffer,
            images: vec![texture],
        };

        Self {
            vertex_buffer,
            index_buffer,
            index_count,
            bindings,
        }
    }

    pub fn pipeline_layout() -> Vec<BufferLayout> {
        vec![BufferLayout::default()]
    }

    pub fn vertex_attributes() -> Vec<VertexAttribute> {
        vec![
            VertexAttribute::new("a_pos", VertexFormat::Float3),
            VertexAttribute::new("a_normal", VertexFormat::Float3),
            VertexAttribute::new("a_uv", VertexFormat::Float2),
            VertexAttribute::new("a_joints", VertexFormat::Float4),
            VertexAttribute::new("a_weights", VertexFormat::Float4),
        ]
    }
}
