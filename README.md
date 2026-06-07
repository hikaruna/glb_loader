# glb_loader

Rustで**macroquad / miniquad**向けのGLB/GLTF読み込みと描画ライブラリです。  
Bevyを使わずにシンプルなゲームを作る際に、3Dモデルを簡単に扱えます。

## 機能

- ✅ **静的メッシュ描画** — GLB/GLTFファイルの読み込みと描画
- ✅ **テクスチャ対応** — 埋め込みテクスチャの自動読み込み
- ✅ **スケルタルアニメーション** — ボーン行列による骨アニメーション
- ✅ **Lambert照明** — リアルタイム計算でそこそこな見た目
- ✅ **2Dスプライト API** — 3Dモデルをピクセル座標で2Dスプライトのように描画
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

### 2Dスプライトとして表示する（推奨）

3Dモデルを2Dゲームのスプライト代わりに使う用途です。
`GlbSprite` に3D的な姿勢（向き・傾き）を持たせ、`draw_sprite()` でピクセル座標に配置します。

```rust
use glam::{Quat, Vec2};
use macroquad::prelude::*;

#[macroquad::main("My Game")]
async fn main() {
    let renderer = glb_loader::GlbRenderer::new();
    let asset = glb_loader::GlbAsset::load("assets/character.glb").unwrap();

    let instance = glb_loader::GlbInstance::new(&asset);
    let mut sprite = glb_loader::GlbSprite::new(instance);

    loop {
        clear_background(DARKGRAY);

        sprite.update(get_frame_time());

        // 8方向の向きを Y軸回転で表現
        sprite.rotation = Quat::from_rotation_y(std::f32::consts::PI); // 正面向き

        unsafe {
            let ctx = macroquad::window::get_internal_gl().quad_context
                as *mut dyn miniquad::RenderingBackend;
            glb_loader::draw_sprite(
                &renderer, &mut *ctx, &sprite,
                screen_width() / 2.,   // x（ピクセル）
                screen_height() * 0.8, // y（ピクセル）
                0.0,                   // 画面内の傾き（Z軸回転）
                Vec2::splat(200.),     // スケール（ピクセル/ワールド単位）
            );
        }

        next_frame().await;
    }
}
```

### 低レベル3D描画

カメラや投影行列を自分で組んで、3D空間上に自由に配置する用途です。

```rust
use glam::{Mat4, Quat, Vec3};
use macroquad::prelude::*;

#[macroquad::main("My Game")]
async fn main() {
    let renderer = glb_loader::GlbRenderer::new();
    let asset = glb_loader::GlbAsset::load("assets/character.glb").unwrap();
    let instance = glb_loader::GlbInstance::new(&asset);

    loop {
        clear_background(DARKGRAY);

        let proj = Mat4::perspective_rh_gl(45f32.to_radians(),
            screen_width() / screen_height(), 0.1, 100.0);
        let view = Mat4::look_at_rh(
            Vec3::new(0., 1.5, 3.0),
            Vec3::ZERO,
            Vec3::Y,
        );

        unsafe {
            let ctx = macroquad::window::get_internal_gl().quad_context
                as *mut dyn miniquad::RenderingBackend;
            glb_loader::draw_model(
                &renderer, &mut *ctx, &instance,
                Vec3::ZERO,      // 位置
                Quat::IDENTITY,  // 回転
                Vec3::splat(1.), // スケール
                proj * view,     // ビュー × プロジェクション行列
            );
        }

        next_frame().await;
    }
}
```

### アニメーション

```rust
let instance = glb_loader::GlbInstance::new(&asset);
let mut sprite = glb_loader::GlbSprite::new(instance);

// アニメーション名で再生
sprite.play("Walk");

// または番号で再生
sprite.instance.play_animation_by_index(0);

// 毎フレーム更新
sprite.update(dt);

// アニメーション一覧を取得
let names = sprite.instance.animation_names();
```

### 同じモデルを複数体表示

`GlbAsset` は共有データなので、`GlbInstance` / `GlbSprite` を複数作っても
メッシュ・テクスチャのロードは1回だけです。

```rust
let renderer = glb_loader::GlbRenderer::new();
let asset = glb_loader::GlbAsset::load("assets/character.glb").unwrap();

let mut sprite_a = glb_loader::GlbSprite::new(glb_loader::GlbInstance::new(&asset));
let mut sprite_b = glb_loader::GlbSprite::new(glb_loader::GlbInstance::new(&asset));

sprite_a.play("Walk");
sprite_b.play("Idle");
```

## サンプル実行

`assets/humanoid.glb` として GLB ファイルを配置してから：

```bash
cargo run --example humanoid
```

**操作:**
- WASD: 移動
- J/L: 振り向き（Y軸回転）
- U/O: お辞儀（X軸回転）
- N/M: 傾き（Z軸回転）
- +/-: スケール変更
- R: リセット
- Esc: 終了

## ファイル構成

| ファイル               | 役割                                                            |
| ---------------------- | --------------------------------------------------------------- |
| `src/renderer.rs`      | `GlbRenderer` — シェーダー・Pipeline（共通インフラ）            |
| `src/asset.rs`         | `GlbAsset` — メッシュ・テクスチャ・ボーン・アニメ（共有データ） |
| `src/instance.rs`      | `GlbInstance` — アニメ再生状態・ライト設定（個体ごと）          |
| `src/sprite.rs`        | `GlbSprite` — 2D用ラッパー（3D姿勢を保持）                      |
| `src/draw.rs`          | `draw_model()` / `draw_sprite()` — 描画自由関数                 |
| `src/loader.rs`        | GLB/GLTFパース（gltfクレート）                                  |
| `src/shader.rs`        | GLSL 100シェーダー（Lambert + スキニング）                      |
| `src/mesh.rs`          | GPU頂点バッファ・インデックスバッファ                           |
| `src/material.rs`      | テクスチャ・色設定                                              |
| `src/animation.rs`     | スケルタルアニメーション補間                                    |
| `examples/humanoid.rs` | 2Dスプライト表示サンプル（REDACTED）                            |

## API リファレンス

### GlbRenderer

```rust
// macroquad使用時（ctxを自動取得）
pub fn new() -> Self
```

### GlbAsset

```rust
pub fn load(path: &str) -> GlbResult<Self>
pub fn load_bytes(data: &[u8]) -> GlbResult<Self>
pub fn animation_names(&self) -> Vec<&str>
```

### GlbInstance

```rust
pub fn new(asset: &GlbAsset) -> Self
pub fn play_animation(&mut self, name: &str)
pub fn play_animation_by_index(&mut self, index: usize)
pub fn animation_names(&self) -> Vec<&str>
pub fn update(&mut self, dt: f32)

pub light_dir: Vec3  // 光源方向（デフォルト: 右上前方）
pub ambient: Vec3    // 環境光（デフォルト: 0.25、Vec3::ONE でライティング無効）
```

### GlbSprite

```rust
pub fn new(instance: GlbInstance) -> Self  // ambient=1.0（フラット表示）に設定
pub fn play(&mut self, name: &str)
pub fn update(&mut self, dt: f32)

pub instance: GlbInstance  // 直接アクセス可能
pub rotation: Quat          // 3D的な向き（デフォルト: 正面）
pub scale: Vec3             // 3D的なスケール（デフォルト: Vec3::ONE）
```

### 描画関数

```rust
// 2Dスプライト描画（ピクセル座標）
pub fn draw_sprite(
    renderer: &GlbRenderer,
    ctx: &mut dyn RenderingBackend,
    sprite: &GlbSprite,
    x: f32, y: f32,      // 画面ピクセル座標（左上原点）
    angle: f32,           // 画面内のZ軸回転
    scale_xy: Vec2,       // 画面スケール（ピクセル/ワールド単位）
)

// 低レベル3D描画（view_projを自分で組む）
pub fn draw_model(
    renderer: &GlbRenderer,
    ctx: &mut dyn RenderingBackend,
    instance: &GlbInstance,
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
    view_proj: Mat4,
)
```

## GLBモデルの入手

1. GLB形式をダウンロード
2. `assets/` フォルダに配置

VRM形式（`.vrm`）は拡張子を `.glb` に変更するだけで読み込めます。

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
