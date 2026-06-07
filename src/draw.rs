use glam::{Mat4, Quat, Vec2, Vec3};
use miniquad::*;

use crate::animation::{compute_bone_matrices, sample_node_transforms};
use crate::instance::GlbInstance;
use crate::renderer::GlbRenderer;
use crate::shader::{Uniforms, MAX_BONES};
use crate::sprite::GlbSprite;

/// 低レベル3D描画。view_proj（カメラ + 投影）を自分で組んで渡す。
pub fn draw_model(
    renderer: &GlbRenderer,
    ctx: &mut dyn RenderingBackend,
    instance: &GlbInstance,
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
    view_proj: Mat4,
) {
    let model_mat = Mat4::from_scale_rotation_translation(scale, rotation, position);
    draw_internal(renderer, ctx, instance, model_mat, view_proj);
}

/// 高レベル2D描画。3Dモデルを2Dスプライトのように画面ピクセル座標で描く。
/// - `x`, `y`    : 画面ピクセル座標（左上原点、Y下向き）
/// - `angle`     : 画面内でのZ軸回転（傾き・転倒演出など）
/// - `scale_xy`  : 画面スケール（ピクセル/ワールド単位）
pub fn draw_sprite(
    renderer: &GlbRenderer,
    ctx: &mut dyn RenderingBackend,
    sprite: &GlbSprite,
    x: f32,
    y: f32,
    angle: f32,
    scale_xy: Vec2,
) {
    let (screen_w, screen_h) = screen_size();

    // 正射影: top/bottom を入れ替えてY軸を上向きに（ノーマルを壊さないため）
    let view_proj = Mat4::orthographic_rh_gl(0., screen_w, 0., screen_h, -1000., 1000.);

    // 画面配置: ピクセル座標(下向き)→ワールド座標(上向き) に変換しつつ
    // 画面内の傾き(angle) と画面スケール(scale_xy) を適用。
    let screen_mat = Mat4::from_scale_rotation_translation(
        Vec3::new(scale_xy.x, scale_xy.y, scale_xy.x.max(scale_xy.y)),
        Quat::from_rotation_z(angle),
        Vec3::new(x, screen_h - y, 0.),
    );

    // 3D的な姿勢（向き・傾き・スケール）をモデル空間側で適用。
    let pose_mat = Mat4::from_scale_rotation_translation(sprite.scale, sprite.rotation, Vec3::ZERO);

    let model_mat = screen_mat * pose_mat;
    draw_internal(renderer, ctx, &sprite.instance, model_mat, view_proj);
}

/// draw_model / draw_sprite 共通の描画ループ。
fn draw_internal(
    renderer: &GlbRenderer,
    ctx: &mut dyn RenderingBackend,
    instance: &GlbInstance,
    model_mat: Mat4,
    view_proj: Mat4,
) {
    let asset = instance.asset;
    let anim_ref = instance
        .state
        .playing
        .map(|i| (&asset.animations[i], instance.state.time));
    let node_transforms = sample_node_transforms(&asset.nodes, anim_ref);

    ctx.begin_default_pass(PassAction::Nothing);
    ctx.apply_pipeline(&renderer.pipeline);

    for unit in &asset.units {
        let (bone_matrices, skinned) = if let Some(skin_idx) = unit.skin {
            let skin = &asset.skins[skin_idx];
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
            model: model_mat.to_cols_array(),
            view_proj: view_proj.to_cols_array(),
            bone_matrices: bone_mats_raw,
            skinned,
            base_color: unit.material.base_color.to_array(),
            light_dir: instance.light_dir.to_array(),
            ambient: instance.ambient.to_array(),
            has_texture: unit.material.texture.is_some() as i32,
        };

        ctx.apply_bindings(&unit.mesh.bindings);
        ctx.apply_uniforms(UniformsSource::table(&uniforms));
        ctx.draw(0, unit.mesh.index_count, 1);
    }

    ctx.end_render_pass();
}

#[cfg(feature = "macroquad")]
fn screen_size() -> (f32, f32) {
    (
        ::macroquad::window::screen_width(),
        ::macroquad::window::screen_height(),
    )
}

#[cfg(not(feature = "macroquad"))]
fn screen_size() -> (f32, f32) {
    // macroquad なしの場合は呼び出し側で view_proj を組む draw_model を使う想定。
    // ここではフォールバックとして一般的な値を返す。
    (800., 600.)
}
