//! 3Dモデルを2Dスプライトとして表示するサンプル。
//!
//! `GlbModel::draw_sprite()` の使い方を示します。
//! - 正射影でピクセル座標を直接指定
//! - クォータニオンで自由に回転（Y軸回転で向き、XZ軸で傾き）
//! - Vec3スケールで独立した拡大縮小
//!
//! 操作:
//! - ←→: キャラクターの向き変更（Y軸回転）
//! - 1-9: アニメーション切り替え
//! - Q: 終了

use ::glam::{Quat, Vec3};
use macroquad::prelude::*;

#[macroquad::main("Humanoid Sprite")]
async fn main() {
    let mut model = glb_loader::GlbModel::load("assets/humanoid.glb")
        .expect("assets/humanoid.glb を読み込めませんでした");

    // 明るめのライティング
    model.ambient   = ::glam::Vec3::splat(0.7);
    model.light_dir = ::glam::Vec3::new(1.0, -0.8, 0.5).normalize();

    // アニメーション一覧を取得
    let anim_names: Vec<String> = model.animation_names()
        .into_iter().map(String::from).collect();
    let mut current_anim = 0usize;
    if !anim_names.is_empty() {
        model.play_animation_by_index(0);
        println!("アニメーション: {:?}", anim_names);
    }

    // キャラの向き（Y軸回転）
    let mut facing: f32 = 0.0;

    loop {
        clear_background(Color::from_rgba(100, 110, 130, 255));

        model.update(get_frame_time());

        // draw_sprite: ピクセル座標・クォータニオン・Vec3スケールで描画
        let rotation = Quat::from_rotation_y(facing);
        let scale    = Vec3::splat(200.); // 1ワールド単位 = 200px
        let (cx, cy) = (screen_width() / 2., screen_height() * 0.85);

        unsafe {
            let ctx = macroquad::window::get_internal_gl()
                .quad_context as *mut dyn ::miniquad::RenderingBackend;
            model.draw_sprite(
                &mut *ctx,
                cx, cy,
                rotation, scale,
                screen_width(), screen_height(),
            );
        }

        // UI
        let anim_label = anim_names.get(current_anim)
            .map(|s| s.as_str()).unwrap_or("none");
        draw_text(&format!("Anim: {}  Facing: {:.0}°", anim_label, facing.to_degrees()),
            10., 20., 20., WHITE);
        draw_text("1-9: アニメーション  ←→: 向き  Q: 終了", 10., 50., 15., GRAY);

        // アニメーション切り替え
        for i in 0..anim_names.len().min(9) {
            let key = [
                KeyCode::Key1, KeyCode::Key2, KeyCode::Key3,
                KeyCode::Key4, KeyCode::Key5, KeyCode::Key6,
                KeyCode::Key7, KeyCode::Key8, KeyCode::Key9,
            ][i];
            if is_key_pressed(key) {
                model.play_animation_by_index(i);
                current_anim = i;
            }
        }

        // 向き変更（左右キー）
        if is_key_down(KeyCode::Right) { facing += 2.0 * get_frame_time(); }
        if is_key_down(KeyCode::Left)  { facing -= 2.0 * get_frame_time(); }

        if is_key_pressed(KeyCode::Q) { break; }

        next_frame().await;
    }
}
