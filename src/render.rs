use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::gpu_depth_texture::GpuDepthTextureHandle;

// 実際に存在する WESL ファイルを指す。
// (以前は存在しない "shaders/gpu_depth_texture_material_annotated.wesl" を指していた)
// シェーダー内の @binding(0) texture_depth_2d / @binding(1) sampler_comparison は
// 下の ShowDepthTextureMaterial の #[texture] / #[sampler] 属性と 1 対 1 で対応する。
static SHADER_ASSET_PATH: &str = "shaders/show_depth_texture_material_annotated.wesl";

/// 深度テクスチャを画面に表示するためのカスタムマテリアル。
///
/// AsBindGroup は `Handle<Image>` をキーにレンダーワールドの
/// `RenderAssets<GpuImage>` を参照する。
/// この Handle は `GpuDepthTextureHandle` が持つもので、その AssetId には
/// `gpu_depth_texture.rs` の `create_gpu_depth_texture` が
/// GPU 上で直接作成した GpuImage を手動登録している。
/// そのため、ここでは通常の Image アセットと同じように Handle を指定するだけでよい。
#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
pub struct ShowDepthTextureMaterial {
    #[texture(0, sample_type = "depth")]
    #[sampler(1, sampler_type = "comparison")]
    depth_texture: Option<Handle<Image>>,
}

impl Material for ShowDepthTextureMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}

pub fn spawn_plane(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    show_depth_texture_materials: &mut Assets<ShowDepthTextureMaterial>,
    // DemoDepthTexture (CPU の Image をラップ) から、
    // GPU 深度テクスチャの Handle を保持する GpuDepthTextureHandle に変更。
    // GpuImage の実体はレンダーワールド側で同じ Handle の AssetId に登録される。
    gpu_depth_texture: &GpuDepthTextureHandle,
) {
    let plane_handle = meshes.add(Plane3d::new(Vec3::Z, Vec2::splat(2.0)));

    let show_depth_texture_material = show_depth_texture_materials.add(ShowDepthTextureMaterial {
        depth_texture: Some(gpu_depth_texture.0.clone()),
    });

    commands.spawn((
        Mesh3d(plane_handle),
        MeshMaterial3d(show_depth_texture_material),
        Transform::from_xyz(10.0, 4.0, 0.0).with_scale(Vec3::splat(2.5)),
    ));
}
