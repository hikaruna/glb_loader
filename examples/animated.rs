//! アニメーション付きGLBモデルの描画サンプル。
//! assets/animated.glb （BoxAnimated）を自動でダウンロード済み。

use ::glam::{Mat4, Quat, Vec3};
use macroquad::prelude::*;

#[macroquad::main("GLB Animated Example")]
async fn main() {
    let mut model = glb_loader::GlbModel::load("assets/animated.glb")
        .expect("assets/animated.glb を読み込めませんでした");

    // ライティング調整（明るく）
    model.ambient = ::glam::Vec3::splat(0.7);
    model.light_dir = ::glam::Vec3::new(1.0, -0.8, 0.5).normalize();

    // 最初のアニメーションを再生
    let names: Vec<String> = model.animation_names()
        .into_iter().map(String::from).collect();
    if let Some(first) = names.first() {
        println!("再生: {}", first);
        model.play_animation(first);
    }

    let mut angle = 0.0;
    let mut anim_idx = 0;

    loop {
        clear_background(Color::from_rgba(100, 110, 130, 255));

        angle += 0.3 * get_frame_time();
        model.update(get_frame_time());

        let (w, h) = (screen_width(), screen_height());
        let proj = Mat4::perspective_rh_gl(45f32.to_radians(), w / h, 0.1, 100.0);
        let view = Mat4::look_at_rh(
            Vec3::new(0., 2.0, 4.0),
            Vec3::new(0., 1.0, 0.),
            Vec3::Y,
        );
        let view_proj = proj * view;
        let rotation = Quat::from_rotation_y(angle);

        // render
        unsafe {
            let ctx = macroquad::window::get_internal_gl()
                .quad_context as *mut dyn ::miniquad::RenderingBackend;
            model.draw(&mut *ctx, Vec3::ZERO, rotation, 1.0, view_proj);
        }

        // UI
        draw_text(&format!("Animation: {} / {}", anim_idx + 1, names.len()), 10., 20., 20., WHITE);
        draw_text("1-9: Change Animation, Q: Exit", 10., 50., 15., GRAY);

        // キーボード入力
        for i in 0..names.len().min(9) {
            let key = match i {
                0 => KeyCode::Key1,
                1 => KeyCode::Key2,
                2 => KeyCode::Key3,
                3 => KeyCode::Key4,
                4 => KeyCode::Key5,
                5 => KeyCode::Key6,
                6 => KeyCode::Key7,
                7 => KeyCode::Key8,
                8 => KeyCode::Key9,
                _ => KeyCode::Key0,
            };
            if is_key_pressed(key) {
                model.play_animation_by_index(i);
                anim_idx = i;
            }
        }

        if is_key_pressed(KeyCode::Q) { break; }

        next_frame().await;
    }
}
