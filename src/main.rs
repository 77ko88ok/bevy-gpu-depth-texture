// ============================================================================
// エントリーポイント
//
// 外部クレート・内部モジュールの公開はすべて lib.rs で管理しているため、
// ここではクレートルートを glob import するだけにしている。
// ============================================================================

use bevy_gpu_depth_texture::*;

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

    // 主実装
    app.add_plugins(MaterialPlugin::<ShowDepthTextureMaterial>::default())
        .add_plugins(ExtractResourcePlugin::<DemoDepthTexture>::default()) //ExtractResourcePluginでDemoDepthTextureをトレイトする必要があるのか？DemoDepthTextureのままではだめなのか？
        .init_resource::<DemoDepthTexture>()
        .add_systems(Startup, world_setup)
        .add_systems(Update, rotate_cube)
        .add_systems(Update, draw_camera_gizmo)
        .add_systems(Update, move_camera);

    let render_app = app
        .get_sub_app_mut(RenderApp)
        .expect("Render app should be present");

    render_app.add_systems(
        Core3d,
        copy_depth_texture_system
            .after(Core3dSystems::Prepass)
            .before(Core3dSystems::MainPass),
    );
    
    //bevy_mod_debugdump
    //cargo run -- dump-schedule RenderGraph -o render_graph.dot
    //cargo run -- dump-schedule Core3d -o core3d.dot
    //cargo run -- dump-schedule renderapp::Render -o render.dot
    //cargo run -- dump-schedule ExtractSchedule --sub-app renderapp -o extract.dot
    //dot -Tsvg render_graph.dot -o render_graph.svg
    app.add_plugins(bevy_mod_debugdump::CommandLineArgs); // bevy_mod_debugdump も lib.rs で再エクスポート済み

    app.run();
}