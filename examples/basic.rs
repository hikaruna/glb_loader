//! 静的GLBモデルの描画サンプル。
//! assets/model.glb （DamagedHelmet）を自動でダウンロード済み。

use ::glam::{Mat4, Quat, Vec3};
use macroquad::prelude::*;

#[macroquad::main("GLB Basic Example")]
async fn main() {
    let mut angle = 0.0;
    let mut model = glb_loader::GlbModel::load("assets/model.glb")
        .expect("assets/model.glb を読み込めませんでした");

    // ライティング調整（明るく）
    model.ambient = ::glam::Vec3::splat(0.6);
    model.light_dir = ::glam::Vec3::new(1.0, -1.0, 0.5).normalize();

    loop {
        clear_background(Color::from_rgba(80, 85, 100, 255));

        angle += 0.005;

        let (w, h) = (screen_width(), screen_height());
        let proj = Mat4::perspective_rh_gl(45f32.to_radians(), w / h, 0.1, 100.0);
        let view = Mat4::look_at_rh(
            Vec3::new(0., 1.5, 3.0),
            Vec3::ZERO,
            Vec3::Y,
        );
        let view_proj = proj * view;
        let rotation = Quat::from_rotation_y(angle);

        // render: unsafeでminiquadコンテキストにアクセス
        unsafe {
            let ctx = macroquad::window::get_internal_gl()
                .quad_context as *mut dyn ::miniquad::RenderingBackend;
            model.draw(&mut *ctx, Vec3::ZERO, rotation, 1.0, view_proj);
        }

        draw_text("DamagedHelmet (Rotate with animation)", 10., 20., 20., WHITE);
        if is_key_pressed(KeyCode::Q) { break; }

        next_frame().await;
    }
}
