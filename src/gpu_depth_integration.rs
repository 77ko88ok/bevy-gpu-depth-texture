// ============================================================================
// src/gpu_depth_integration.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`GpuDepthPlugin` をメインアプリに組み込む統合例。
//
// このファイルはビルド対象には含まれるが、実際のプラグイン登録は
// `main.rs` 側で行う。`main.rs` で `GpuDepthPlugin` を使用したい場合は、
// 以下のように `app.add_plugins(GpuDepthPlugin)` を追加します。
//
// 例:
//   use bevy_gpu_depth_texture::gpu_depth_texture::GpuDepthPlugin;
//   app.add_plugins(GpuDepthPlugin);
//
// また、トレーシング出力を有効にするには環境変数でログレベルを指定:
//   RUST_LOG=bevy_gpu_depth_texture=info,debug cargo run
// ============================================================================

#[allow(unused_imports)]
use crate::gpu_depth_texture::GpuDepthPlugin;

// メインアプリへの組み込みパターン（コメントアウト）:
// fn app_setup(mut app: App) {
//     app.add_plugins(GpuDepthPlugin);
//     app.run();
// }

#[allow(dead_code)]
fn _example_usage() {
    // `App::new()` に `GpuDepthPlugin` を追加するだけで、
    // レンダーワールド側で GPU テクスチャ作成とコピーシステムが
    // 自動的に登録される。
    //
    // let mut app = App::new();
    // app.add_plugins(DefaultPlugins)
    //     .add_plugins(GpuDepthPlugin)
    //     .run();
}
