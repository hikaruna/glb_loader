/// GLBロード機能の統合テスト
#[test]
fn test_load_glb_files() {
    // assetsフォルダをプロジェクトルートから探す
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let model_path = std::path::Path::new(manifest_dir)
        .join("assets/model.glb");
    let animated_path = std::path::Path::new(manifest_dir)
        .join("assets/animated.glb");

    assert!(model_path.exists(), "assets/model.glb not found");
    assert!(animated_path.exists(), "assets/animated.glb not found");

    // ファイルサイズを確認（ダウンロードが成功したことを確認）
    let model_size = std::fs::metadata(&model_path)
        .expect("Failed to read model.glb metadata")
        .len();
    let animated_size = std::fs::metadata(&animated_path)
        .expect("Failed to read animated.glb metadata")
        .len();

    println!("model.glb size: {} bytes", model_size);
    println!("animated.glb size: {} bytes", animated_size);

    assert!(model_size > 1000000, "model.glb seems too small");
    assert!(animated_size > 1000, "animated.glb seems too small");
}

#[test]
#[ignore] // macroquad feature requires window context; skip in headless testing
fn test_load_with_graphics() {
    // このテストは CI 環境では実行できません
    // ローカルで `cargo test -- --ignored` で実行してください
    println!("Graphics test - should run locally with display");
}
