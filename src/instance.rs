use glam::Vec3;

use crate::animation::AnimationState;
use crate::asset::GlbAsset;

/// 画面に出す個体（インスタンス）。アニメ再生状態とライト設定を持つ。
/// データは [`GlbAsset`] を参照で共有するので、生成コストはほぼゼロ。
pub struct GlbInstance<'a> {
    pub(crate) asset: &'a GlbAsset,
    pub state: AnimationState,
    /// 光源の方向（ワールド座標）
    pub light_dir: Vec3,
    /// 環境光の強さ。`Vec3::ONE` でライティング無効（テクスチャそのまま）
    pub ambient: Vec3,
}

impl<'a> GlbInstance<'a> {
    pub fn new(asset: &'a GlbAsset) -> Self {
        Self {
            asset,
            state: AnimationState::new(),
            light_dir: Vec3::new(0.5, -1.0, 0.5).normalize(),
            ambient: Vec3::splat(0.25),
        }
    }

    pub fn play_animation(&mut self, name: &str) {
        if let Some(idx) = self.asset.animation_index(name) {
            self.state.play(idx);
        }
    }

    pub fn play_animation_by_index(&mut self, index: usize) {
        self.state.play(index);
    }

    pub fn animation_names(&self) -> Vec<&str> {
        self.asset.animation_names()
    }

    pub fn update(&mut self, dt: f32) {
        self.state.update(dt, &self.asset.animations);
    }
}
