use miniquad::*;

pub const MAX_BONES: usize = 64;

pub const VERTEX_SRC: &str = r#"#version 100
attribute vec3 a_pos;
attribute vec3 a_normal;
attribute vec2 a_uv;
attribute vec4 a_joints;
attribute vec4 a_weights;

uniform mat4 u_model;
uniform mat4 u_view_proj;
uniform mat4 u_bone_matrices[64];
uniform bool u_skinned;

varying vec3 v_normal;
varying vec2 v_uv;

void main() {
    vec4 pos = vec4(a_pos, 1.0);
    vec4 norm = vec4(a_normal, 0.0);

    if (u_skinned) {
        mat4 skin =
            a_weights.x * u_bone_matrices[int(a_joints.x)] +
            a_weights.y * u_bone_matrices[int(a_joints.y)] +
            a_weights.z * u_bone_matrices[int(a_joints.z)] +
            a_weights.w * u_bone_matrices[int(a_joints.w)];
        pos  = skin * pos;
        norm = skin * norm;
    }

    gl_Position = u_view_proj * u_model * pos;
    v_normal    = mat3(u_model) * norm.xyz;
    v_uv        = a_uv;
}
"#;

pub const FRAGMENT_SRC: &str = r#"#version 100
precision mediump float;

varying vec3 v_normal;
varying vec2 v_uv;

uniform sampler2D u_texture;
uniform vec4 u_base_color;
uniform vec3 u_light_dir;
uniform vec3 u_ambient;
uniform bool u_has_texture;

void main() {
    vec4 albedo = u_has_texture
        ? texture2D(u_texture, v_uv) * u_base_color
        : u_base_color;

    vec3 n = normalize(v_normal);
    float diff = max(dot(n, normalize(-u_light_dir)), 0.0);
    vec3 color = albedo.rgb * (u_ambient + diff);
    gl_FragColor = vec4(color, albedo.a);
}
"#;

pub fn meta() -> ShaderMeta {
    ShaderMeta {
        images: vec!["u_texture".to_string()],
        uniforms: UniformBlockLayout {
            uniforms: vec![
                UniformDesc::new("u_model",        UniformType::Mat4),
                UniformDesc::new("u_view_proj",    UniformType::Mat4),
                UniformDesc {
                    name: "u_bone_matrices".to_string(),
                    uniform_type: UniformType::Mat4,
                    array_count: MAX_BONES,
                },
                UniformDesc::new("u_skinned",      UniformType::Int1),
                UniformDesc::new("u_base_color",   UniformType::Float4),
                UniformDesc::new("u_light_dir",    UniformType::Float3),
                UniformDesc::new("u_ambient",      UniformType::Float3),
                UniformDesc::new("u_has_texture",  UniformType::Int1),
            ],
        },
    }
}

/// uniforms はSIMDパディングによるアライメント問題を避けるため
/// glam型ではなく生のf32配列を使う。
#[repr(C)]
pub struct Uniforms {
    pub model:        [f32; 16],
    pub view_proj:    [f32; 16],
    pub bone_matrices: [[f32; 16]; MAX_BONES],
    pub skinned:      i32,
    pub base_color:   [f32; 4],
    pub light_dir:    [f32; 3],
    pub ambient:      [f32; 3],
    pub has_texture:  i32,
}
