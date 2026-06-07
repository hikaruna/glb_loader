//! 3Dモデルを2Dスプライトとして表示するサンプル。
//!
//! 操作:
//! - WASD      : 位置移動（X/Y）
//! - J/L       : Y軸回転（振り向き）
//! - U/O       : X軸回転（お辞儀）
//! - N/M       : 画面内回転（傾き）
//! - +/-       : スケール変更
//! - R         : リセット
//! - Esc       : 終了

use ::glam::{Quat, Vec2};
use macroquad::prelude::*;

#[macroquad::main("Humanoid Sprite")]
async fn main() {
    let renderer = glb_loader::GlbRenderer::new();
    let asset = glb_loader::GlbAsset::load("assets/humanoid.glb")
        .expect("assets/humanoid.glb を読み込めませんでした");

    let instance = glb_loader::GlbInstance::new(&asset);
    let mut sprite = glb_loader::GlbSprite::new(instance);

    // ロード情報を出力
    let anim_names: Vec<String> = sprite
        .instance
        .animation_names()
        .into_iter()
        .map(String::from)
        .collect();
    println!("アニメーション数: {}", anim_names.len());
    for (i, name) in anim_names.iter().enumerate() {
        println!("  [{}] {}", i, name);
    }
    if !anim_names.is_empty() {
        sprite.instance.play_animation_by_index(0);
    }

    let mut pos_x = 0.5f32; // 画面に対する相対位置（0.0〜1.0）
    let mut pos_y = 0.8f32;
    let mut rot_x = 0.0f32; // X軸回転（お辞儀）
    let mut rot_y = std::f32::consts::PI; // Y軸回転（振り向き、デフォルト正面）
    let mut angle = 0.0f32; // 画面内の傾き（Z軸）
    let mut scale = 200.0f32;
    let speed = 0.4;
    let rot_speed = 1.5;

    loop {
        clear_background(Color::from_rgba(100, 110, 130, 255));

        let dt = get_frame_time();
        sprite.update(dt);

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
        if is_key_down(KeyCode::J) {
            rot_y -= rot_speed * dt;
        }
        if is_key_down(KeyCode::L) {
            rot_y += rot_speed * dt;
        }
        if is_key_down(KeyCode::U) {
            rot_x += rot_speed * dt;
        }
        if is_key_down(KeyCode::O) {
            rot_x -= rot_speed * dt;
        }
        if is_key_down(KeyCode::N) {
            angle += rot_speed * dt;
        }
        if is_key_down(KeyCode::M) {
            angle -= rot_speed * dt;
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
            rot_y = std::f32::consts::PI;
            angle = 0.;
            scale = 200.;
        }

        // 3D的な姿勢（向き・お辞儀）を sprite に反映
        sprite.rotation = Quat::from_rotation_y(rot_y) * Quat::from_rotation_x(rot_x);

        let (sw, sh) = (screen_width(), screen_height());
        let x = pos_x * sw;
        let y = pos_y * sh;

        unsafe {
            let ctx = macroquad::window::get_internal_gl().quad_context
                as *mut dyn ::miniquad::RenderingBackend;
            glb_loader::draw_sprite(
                &renderer,
                &mut *ctx,
                &sprite,
                x,
                y,
                angle,
                Vec2::splat(scale),
            );
        }

        // UI
        draw_text(
            "WASD: 移動  J/L: 振り向き  U/O: お辞儀  N/M: 傾き  +/-: スケール  R: リセット  Esc: 終了",
            8.,
            20.,
            14.,
            WHITE,
        );
        draw_text(
            &format!(
                "pos=({:.2}, {:.2})  rotY={:.1}°  rotX={:.1}°  angle={:.1}°  scale={:.0}",
                pos_x,
                pos_y,
                rot_y.to_degrees(),
                rot_x.to_degrees(),
                angle.to_degrees(),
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
                sprite.instance.play_animation_by_index(i);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}
