use glam::{Quat, Vec3};

use crate::instance::GlbInstance;

/// 3Dモデルを2Dスプライトとして扱うためのラッパー。
/// `rotation`/`scale` で「3D的な姿勢（向き・傾き・大きさ）」を保持する。
/// 画面上の配置（xy座標・画面内の傾き）は [`draw_sprite`](crate::draw_sprite) に渡す。
pub struct GlbSprite<'a> {
    pub instance: GlbInstance<'a>,
    /// 3D的な向き（Y軸回転で振り向き、X軸でお辞儀など）
    pub rotation: Quat,
    /// 3D的なスケール（XYZ独立）
    pub scale: Vec3,
}

impl<'a> GlbSprite<'a> {
    pub fn new(mut instance: GlbInstance<'a>) -> Self {
        // 2Dスプライトはフラット表示（テクスチャの色をそのまま出す）
        instance.ambient = Vec3::ONE;
        Self {
            instance,
            rotation: Quat::from_rotation_y(std::f32::consts::PI),
            scale: Vec3::ONE,
        }
    }

    pub fn play(&mut self, name: &str) {
        self.instance.play_animation(name);
    }

    pub fn update(&mut self, dt: f32) {
        self.instance.update(dt);
    }
}
