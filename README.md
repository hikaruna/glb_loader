# glb_loader

Rustで**macroquad / miniquad**向けのGLB/GLTF読み込みと描画ライブラリです。  
Bevyを使わずにシンプルなゲームを作る際に、3Dモデルを簡単に扱えます。

## 機能

- ✅ **静的メッシュ描画** — GLB/GLTFファイルの読み込みと描画
- ✅ **テクスチャ対応** — 埋め込みテクスチャの自動読み込み
- ✅ **スケルタルアニメーション** — ボーン行列による骨アニメーション
- ✅ **Lambert照明** — リアルタイム計算でそこそこな見た目
- ✅ **WASM対応** — デスクトップ + ブラウザ両対応
- ✅ **シンプルAPI** — わずか数行でモデルを表示できる

## インストール

`Cargo.toml`に追加：

```toml
[dependencies]
glb_loader = { path = "." }
macroquad = "0.4"
```

## 使い方

### 基本例（静的モデル）

```rust
use macroquad::prelude::*;

#[macroquad::main("My Game")]
async fn main() {
    let model = glb_loader::GlbModel::load("assets/model.glb")
        .expect("Failed to load model");

    loop {
        clear_background(DARKGRAY);

        let proj = Mat4::perspective_rh_gl(45f32.to_radians(), 
            screen_width() / screen_height(), 0.1, 100.0);
        let view = Mat4::look_at_rh(
            vec3(0., 1.5, 3.0),
            Vec3::ZERO,
            Vec3::Y,
        );
        let view_proj = proj * view;

        unsafe {
            let ctx = macroquad::window::get_internal_gl()
                .quad_context as *mut dyn miniquad::RenderingBackend;
            model.draw(&mut *ctx, Vec3::ZERO, Quat::IDENTITY, 1.0, view_proj);
        }

        next_frame().await;
    }
}
```

### アニメーション例

```rust
let mut model = glb_loader::GlbModel::load("assets/character.glb")?;

// アニメーション名で再生
model.play_animation("Walk");

// または番号で再生
model.play_animation_by_index(0);

// 毎フレーム更新
model.update(dt);

// アニメーション一覧を取得
let names = model.animation_names();
```

## サンプル実行

```bash
# 静的モデル表示
cargo run --example basic

# アニメーション再生（1-9キーで切り替え）
cargo run --example animated
```

※ `assets/model.glb` と `assets/animated.glb` は自動ダウンロード済み

## ファイル構成

| ファイル | 役割 |
|---|---|
| `src/loader.rs` | GLB/GLTFパース（gltfクレート） |
| `src/shader.rs` | GLSL 100シェーダー（Lambert + スキニング） |
| `src/mesh.rs` | GPU頂点バッファ・インデックスバッファ |
| `src/material.rs` | テクスチャ・色設定 |
| `src/animation.rs` | スケルタルアニメーション補間 |
| `src/model.rs` | `GlbModel` — 公開API |
| `examples/basic.rs` | 静的モデル表示サンプル |
| `examples/animated.rs` | アニメーション再生サンプル |

## GLBモデルの入手

[Sketchfab](https://sketchfab.com)から無料のGLBモデルをダウンロード：
1. 「Free」でフィルタ
2. ファイル形式「Downloadable」を選択
3. GLB形式をダウンロード
4. `assets/` フォルダに配置

**推奨モデル:**
- [DamagedHelmet](https://sketchfab.com/models/e54b7c3fcb1a45e39e9118775782ebee) — テクスチャ付きサンプル
- [Mixamo キャラクター](https://www.mixamo.com/) — アニメーション付きキャラクター

## API リファレンス

### GlbModel

```rust
// ロード
pub fn load(path: &str) -> GlbResult<Self>
pub fn load_bytes(data: &[u8]) -> GlbResult<Self>

// アニメーション制御
pub fn play_animation(&mut self, name: &str)
pub fn play_animation_by_index(&mut self, index: usize)
pub fn animation_names(&self) -> Vec<&str>
pub fn update(&mut self, dt: f32)

// 描画
pub fn draw(
    &self,
    ctx: &mut dyn RenderingBackend,
    position: Vec3,
    rotation: Quat,
    scale: f32,
    view_proj: Mat4,
)

// ライティング設定
pub light_dir: Vec3    // 光源方向
pub ambient: Vec3      // 環境光
```

## ライティングのカスタマイズ

```rust
let mut model = GlbModel::load("assets/model.glb")?;
model.light_dir = Vec3::new(1., -1., 1.).normalize();
model.ambient = Vec3::splat(0.3);  // 環境光強度
```

## 制限事項

- **形態ターゲット（シェイプキー）** : 未対応
- **複数マテリアル** : シンプルな単一シェーダーなので複雑なマテリアルは簡略化
- **物理マテリアル（PBR）** : Lambert簡易版のみ

## 技術詳細

- **GLBパース**: `gltf` クレート 1.x
- **GPU描画**: `miniquad` 0.4 (OpenGL 3.2+)
- **数学**: `glam` 0.29
- **インターフェース**: macroquadベース

## ライセンス

MIT

## 参考

- [glTF Specification](https://www.khronos.org/gltf/)
- [Macroquad Documentation](https://macroquad.rs/)
- [glTF Sample Models](https://github.com/KhronosGroup/glTF-Sample-Models)
