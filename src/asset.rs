use miniquad::*;

use crate::animation::{Animation, NodeData, Skin};
use crate::loader::{load_glb, load_glb_bytes};
use crate::material::GpuMaterial;
use crate::mesh::GpuMesh;
use crate::GlbResult;

pub(crate) struct DrawUnit {
    pub mesh: GpuMesh,
    pub material: GpuMaterial,
    pub skin: Option<usize>,
}

/// モデル1種類ぶんの共有データ（メッシュ・テクスチャ・ボーン・アニメ）。
/// 同じモデルを複数体出すときは、これ1つを複数の [`GlbInstance`](crate::GlbInstance) で共有する。
pub struct GlbAsset {
    pub(crate) units: Vec<DrawUnit>,
    pub(crate) animations: Vec<Animation>,
    pub(crate) skins: Vec<Skin>,
    pub(crate) nodes: Vec<NodeData>,
}

impl GlbAsset {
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
            let ctx =
                ::macroquad::window::get_internal_gl().quad_context as *mut dyn RenderingBackend;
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
        let mut units = Vec::new();
        for prim in loaded.primitives {
            let material = if let Some((w, h, ref rgba)) = prim.texture_img {
                GpuMaterial::from_rgba(ctx, w, h, rgba, prim.base_color)
            } else {
                GpuMaterial::solid(ctx, prim.base_color)
            };

            let texture = material.texture.unwrap();
            let mesh = GpuMesh::new(ctx, prim.vertices, prim.indices, texture);
            units.push(DrawUnit {
                mesh,
                material,
                skin: prim.skin_index,
            });
        }

        Ok(Self {
            units,
            animations: loaded.animations,
            skins: loaded.skins,
            nodes: loaded.nodes,
        })
    }

    pub fn animation_names(&self) -> Vec<&str> {
        self.animations.iter().map(|a| a.name.as_str()).collect()
    }

    pub(crate) fn animation_index(&self, name: &str) -> Option<usize> {
        self.animations.iter().position(|a| a.name == name)
    }
}
