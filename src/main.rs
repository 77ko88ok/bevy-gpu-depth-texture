// ============================================================================
// エントリーポイント
// ============================================================================

use bevy::prelude::*;

use bevy_gpu_depth_texture::{
    gpu_depth_diagnostics::GpuDepthDiagnosticsPlugin,
    // GpuDepthPlugin が以下をまとめて登録する:
    //   - MaterialPlugin::<ShowDepthTextureMaterial> (Assets<ShowDepthTextureMaterial> を含む)
    //   - GpuDepthTextureHandle (init_resource, ダミー Image で Handle を確保)
    //   - RenderApp の Core3d への「GPU テクスチャ作成」「深度コピー」システム
    // 以前は main.rs 側で MaterialPlugin 等をコメントアウトしていたため、
    // world_setup が Assets<ShowDepthTextureMaterial> を見つけられずパニックしていた。
    gpu_depth_texture::GpuDepthPlugin,
    setup::world_setup,
    world::{
        camera::{draw_camera_gizmo, move_camera},
        cube::rotate_cube,
    },
};

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins);

    // bevy_inspector_egui
    //use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
    //app
    //.add_plugins(EguiPlugin::default())
    //.add_plugins(WorldInspectorPlugin::default());
    // not function in this sample

    // gpu tracing
    app.add_plugins(GpuDepthDiagnosticsPlugin);

    // 主実装 (GpuDepthPlugin は DefaultPlugins より後、かつ world_setup より前)
    app.add_plugins(GpuDepthPlugin);

    app.add_systems(Startup, world_setup)
        .add_systems(Update, rotate_cube)
        .add_systems(Update, draw_camera_gizmo)
        .add_systems(Update, move_camera);

    //bevy_mod_debugdump
    //cargo run -- dump-schedule RenderGraph -o render_graph.dot
    //cargo run -- dump-schedule Core3d -o core3d.dot
    //cargo run -- dump-schedule renderapp::Render -o render.dot
    //cargo run -- dump-schedule ExtractSchedule --sub-app renderapp -o extract.dot
    //dot -Tsvg render_graph.dot -o render_graph.svg
    //app.add_plugins(bevy_mod_debugdump::CommandLineArgs);

    app.run();
}
