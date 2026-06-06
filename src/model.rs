use glam::{Mat4, Quat, Vec3};
use miniquad::*;

use crate::animation::{
    compute_bone_matrices, sample_node_transforms, Animation, AnimationState, Skin,
    NodeData,
};
use crate::loader::{load_glb, load_glb_bytes};
use crate::material::GpuMaterial;
use crate::mesh::GpuMesh;
use crate::shader::{self, Uniforms, MAX_BONES};
use crate::GlbResult;

struct DrawUnit {
    mesh:     GpuMesh,
    material: GpuMaterial,
    skin:     Option<usize>,
}

pub struct GlbModel {
    pipeline:   Pipeline,
    units:      Vec<DrawUnit>,
    animations: Vec<Animation>,
    skins:      Vec<Skin>,
    nodes:      Vec<NodeData>,
    pub state:  AnimationState,
    pub light_dir: Vec3,
    pub ambient:   Vec3,
}

impl GlbModel {
    #[cfg(feature = "macroquad")]
    pub fn load(path: &str) -> GlbResult<Self> {
        let loaded = load_glb(path)?;
        Self::from_loaded_macroquad(loaded)
    }

    #[cfg(feature = "macroquad")]
    pub fn load_bytes(data: &[u8]) -> GlbResult<Self> {
        let loaded = load_glb_bytes(data)?;
        Self::from_loaded_macroquad(loaded)
    }

    #[cfg(feature = "macroquad")]
    fn from_loaded_macroquad(loaded: crate::loader::LoadedModel) -> GlbResult<Self> {
        unsafe {
            let ctx = ::macroquad::window::get_internal_gl()
                .quad_context as *mut dyn RenderingBackend;
            Self::from_loaded(&mut *ctx, loaded)
        }
    }

    #[cfg(not(feature = "macroquad"))]
    pub fn load(ctx: &mut dyn RenderingBackend, path: &str) -> GlbResult<Self> {
        let loaded = load_glb(path)?;
        Self::from_loaded(ctx, loaded)
    }

    #[cfg(not(feature = "macroquad"))]
    pub fn load_bytes(ctx: &mut dyn RenderingBackend, data: &[u8]) -> GlbResult<Self> {
        let loaded = load_glb_bytes(data)?;
        Self::from_loaded(ctx, loaded)
    }

    fn from_loaded(
        ctx: &mut dyn RenderingBackend,
        loaded: crate::loader::LoadedModel,
    ) -> GlbResult<Self> {
        let shader = ctx.new_shader(
            ShaderSource::Glsl {
                vertex:   shader::VERTEX_SRC,
                fragment: shader::FRAGMENT_SRC,
            },
            shader::meta(),
        )?;

        let pipeline = ctx.new_pipeline(
            &GpuMesh::pipeline_layout(),
            &GpuMesh::vertex_attributes(),
            shader,
            PipelineParams {
                depth_test:  Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );

        let mut units = Vec::new();
        for prim in loaded.primitives {
            let material = if let Some((w, h, ref rgba)) = prim.texture_img {
                GpuMaterial::from_rgba(ctx, w, h, rgba, prim.base_color)
            } else {
                GpuMaterial::solid(ctx, prim.base_color)
            };

            let texture = material.texture.unwrap();
            let mesh = GpuMesh::new(ctx, prim.vertices, prim.indices, &pipeline, texture);
            units.push(DrawUnit { mesh, material, skin: prim.skin_index });
        }

        Ok(Self {
            pipeline,
            units,
            animations: loaded.animations,
            skins:      loaded.skins,
            nodes:      loaded.nodes,
            state:      AnimationState::new(),
            light_dir:  Vec3::new(0.5, -1.0, 0.5).normalize(),
            ambient:    Vec3::splat(0.25),
        })
    }

    pub fn play_animation(&mut self, name: &str) {
        if let Some(idx) = self.animations.iter().position(|a| a.name == name) {
            self.state.play(idx);
        }
    }

    pub fn play_animation_by_index(&mut self, index: usize) {
        self.state.play(index);
    }

    pub fn animation_names(&self) -> Vec<&str> {
        self.animations.iter().map(|a| a.as_str()).collect()
    }

    pub fn update(&mut self, dt: f32) {
        self.state.update(dt, &self.animations);
    }

    pub fn draw(
        &self,
        ctx:       &mut dyn RenderingBackend,
        position:  Vec3,
        rotation:  Quat,
        scale:     f32,
        view_proj: Mat4,
    ) {
        let model_mat = Mat4::from_scale_rotation_translation(
            Vec3::splat(scale),
            rotation,
            position,
        );
        self.draw_with_matrices(ctx, model_mat, view_proj, self.light_dir, self.ambient);
    }

    /// 2Dスプライトとして描画する。
    /// - `x`, `y`  : 画面ピクセル座標（左上原点、Y下向き）
    /// - `rotation`: 3軸クォータニオン（向きは `Quat::from_rotation_y(angle)` で指定）
    /// - `scale`   : XYZ独立スケール（ピクセル/ワールド単位。`Vec3::splat(200.)` で等倍200px）
    pub fn draw_sprite(
        &self,
        ctx:      &mut dyn RenderingBackend,
        x:        f32,
        y:        f32,
        rotation: Quat,
        scale:    Vec3,
        screen_w: f32,
        screen_h: f32,
    ) {
        // 正射影: top/bottom を入れ替えてY軸を上向きにする（ノーマルを壊さないため）
        // left=0, right=w, bottom=h, top=0 → Y軸が下向きのピクセル座標系と一致
        let view_proj = Mat4::orthographic_rh_gl(0., screen_w, 0., screen_h, -1000., 1000.);

        // Y位置はピクセル座標（下向き）からワールド座標（上向き）に変換
        let model_mat = Mat4::from_scale_rotation_translation(
            scale,
            rotation,
            Vec3::new(x, screen_h - y, 0.),
        );

        // ambient=1.0 でライティングを無効化。テクスチャの色をそのまま表示する
        self.draw_with_matrices(ctx, model_mat, view_proj, self.light_dir, Vec3::ONE);
    }

    fn draw_with_matrices(
        &self,
        ctx:       &mut dyn RenderingBackend,
        model_mat: Mat4,
        view_proj: Mat4,
        light_dir: Vec3,
        ambient:   Vec3,
    ) {
        let anim_ref = self.state.playing
            .map(|i| (&self.animations[i], self.state.time));
        let node_transforms = sample_node_transforms(&self.nodes, anim_ref);

        ctx.begin_default_pass(PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);

        for unit in &self.units {
            let (bone_matrices, skinned) = if let Some(skin_idx) = unit.skin {
                let skin = &self.skins[skin_idx];
                let mut mats = [Mat4::IDENTITY; MAX_BONES];
                let computed = compute_bone_matrices(skin, &node_transforms);
                for (i, m) in computed.iter().enumerate().take(MAX_BONES) {
                    mats[i] = *m;
                }
                (mats, 1i32)
            } else {
                ([Mat4::IDENTITY; MAX_BONES], 0i32)
            };

            let bone_mats_raw: [[f32; 16]; MAX_BONES] = {
                let mut arr = [[0f32; 16]; MAX_BONES];
                for (i, m) in bone_matrices.iter().enumerate() {
                    arr[i] = m.to_cols_array();
                }
                arr
            };
            let uniforms = Uniforms {
                model:        model_mat.to_cols_array(),
                view_proj:    view_proj.to_cols_array(),
                bone_matrices: bone_mats_raw,
                skinned,
                base_color:   unit.material.base_color.to_array(),
                light_dir:    light_dir.to_array(),
                ambient:      ambient.to_array(),
                has_texture:  unit.material.texture.is_some() as i32,
            };

            ctx.apply_bindings(&unit.mesh.bindings);
            ctx.apply_uniforms(UniformsSource::table(&uniforms));
            ctx.draw(0, unit.mesh.index_count, 1);
        }

        ctx.end_render_pass();
    }
}

impl Animation {
    fn as_str(&self) -> &str {
        &self.name
    }
}
