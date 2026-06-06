//! 3Dモデルを2Dスプライトとして表示するサンプル。
//!
//! 操作:
//! - WASD      : 位置移動（X/Y）
//! - U/O       : X軸回転
//! - J/L       : Y軸回転（向き）
//! - N/M       : Z軸回転
//! - +/-       : スケール変更
//! - R         : リセット
//! - Esc       : 終了

use ::glam::{EulerRot, Quat, Vec3};
use macroquad::prelude::*;

#[macroquad::main("Humanoid Sprite")]
async fn main() {
    let mut model = glb_loader::GlbModel::load("assets/humanoid.glb")
        .expect("assets/humanoid.glb を読み込めませんでした");

    model.ambient = ::glam::Vec3::splat(0.8);

    // ロード情報を出力
    let anim_names: Vec<String> = model
        .animation_names()
        .into_iter()
        .map(String::from)
        .collect();
    println!("アニメーション数: {}", anim_names.len());
    for (i, name) in anim_names.iter().enumerate() {
        println!("  [{}] {}", i, name);
    }
    if !anim_names.is_empty() {
        model.play_animation_by_index(0);
    }

    let mut pos_x = 0.5f32; // 画面中央からの相対位置（0.0〜1.0）
    let mut pos_y = 0.8f32;
    let mut rot_x = 0.0f32;
    let mut rot_y = 0.0f32;
    let mut rot_z = 0.0f32;
    let mut scale = 200.0f32;
    let speed = 0.4;
    let rot_speed = 1.5;

    loop {
        clear_background(Color::from_rgba(100, 110, 130, 255));

        let dt = get_frame_time();
        model.update(dt);

        // 位置操作（WASD）
        if is_key_down(KeyCode::A) {
            pos_x -= speed * dt;
        }
        if is_key_down(KeyCode::D) {
            pos_x += speed * dt;
        }
        if is_key_down(KeyCode::W) {
            pos_y -= speed * dt;
        }
        if is_key_down(KeyCode::S) {
            pos_y += speed * dt;
        }

        // 回転操作
        if is_key_down(KeyCode::U) {
            rot_x += rot_speed * dt;
        }
        if is_key_down(KeyCode::O) {
            rot_x -= rot_speed * dt;
        }
        if is_key_down(KeyCode::J) {
            rot_y -= rot_speed * dt;
        }
        if is_key_down(KeyCode::L) {
            rot_y += rot_speed * dt;
        }
        if is_key_down(KeyCode::N) {
            rot_z += rot_speed * dt;
        }
        if is_key_down(KeyCode::M) {
            rot_z -= rot_speed * dt;
        }

        // スケール操作
        if is_key_down(KeyCode::Equal) {
            scale += 100. * dt;
        }
        if is_key_down(KeyCode::Minus) {
            scale = (scale - 100. * dt).max(10.);
        }

        // リセット
        if is_key_pressed(KeyCode::R) {
            pos_x = 0.5;
            pos_y = 0.8;
            rot_x = 0.;
            rot_y = 0.;
            rot_z = 0.;
            scale = 200.;
        }

        let (sw, sh) = (screen_width(), screen_height());
        let x = pos_x * sw;
        let y = pos_y * sh;
        let rotation = Quat::from_euler(EulerRot::YXZ, rot_y, rot_x, rot_z);

        unsafe {
            let ctx = macroquad::window::get_internal_gl().quad_context
                as *mut dyn ::miniquad::RenderingBackend;
            model.draw_sprite(&mut *ctx, x, y, rotation, Vec3::splat(scale), sw, sh);
        }

        // UI
        draw_text(
            "WASD: 移動  U/O: X回転  J/L: Y回転  N/M: Z回転  +/-: スケール  R: リセット  Esc: 終了",
            8.,
            20.,
            14.,
            WHITE,
        );
        draw_text(
            &format!(
                "pos=({:.2}, {:.2})  rot=({:.1}°, {:.1}°, {:.1}°)  scale={:.0}",
                pos_x,
                pos_y,
                rot_x.to_degrees(),
                rot_y.to_degrees(),
                rot_z.to_degrees(),
                scale
            ),
            8.,
            40.,
            14.,
            YELLOW,
        );
        draw_text(
            &format!(
                "animations: {}  (1-9で切替)",
                if anim_names.is_empty() {
                    "なし".to_string()
                } else {
                    anim_names.join(", ")
                }
            ),
            8.,
            60.,
            14.,
            GRAY,
        );

        // アニメーション切り替え
        for i in 0..anim_names.len().min(9) {
            let key = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
                KeyCode::Key9,
            ][i];
            if is_key_pressed(key) {
                model.play_animation_by_index(i);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}
