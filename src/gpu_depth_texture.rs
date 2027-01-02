// ============================================================================
// src/gpu_depth_texture.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。GPU 上で深度テクスチャを直接作成し、そのまま
// `ShowDepthTextureMaterial` (AsBindGroup + WESL) で描画するモジュール。
//
// 全体の流れ:
//   1. メインアプリ: `GpuDepthTextureHandle` が「ハンドル (AssetId) を確保するためだけ」の
//      ダミー Image を Assets<Image> に登録する (GPU アップロードはされない)
//   2. レンダーアプリ: `create_gpu_depth_texture` が RenderDevice::create_texture() で
//      生の wgpu Texture を作成し、GpuImage を組み立てて RenderAssets<GpuImage> に
//      `GpuDepthTextureHandle` と同じ AssetId で手動登録する
//   3. レンダーアプリ: `copy_depth_to_gpu_texture` がカメラの深度バッファを
//      手動登録した Texture へ copy_texture_to_texture でコピーする
//   4. マテリアル: AsBindGroup は Handle<Image> をキーに RenderAssets<GpuImage> を
//      引くので、2 で登録した GpuImage (Raw Texture / 比較サンプラー) がそのまま
//      シェーダーのバインディングに使われる
//
// ポイント:
//   - AsBindGroup の `#[texture(...)]` / `#[sampler(...)]` は Handle<Image> を要求する。
//     Bevy 側の解決処理は「Handle の AssetId で RenderAssets<GpuImage> を引く」だけなので、
//     RenderAssets<GpuImage> に正しい AssetId で GpuImage を入れれば
//     Assets<Image> → アセットパイプライン (抽出・prepare_asset) を経由しなくても描画できる。
//   - ダミー Image は RenderAssetUsages::MAIN_WORLD のみにしておく。
//     RENDER_WORLD が含まれると RenderAssetPlugin がダミー用の GpuImage を
//     自動生成し、手動登録した GpuImage を上書きしてしまうため。
// ============================================================================

use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::schedule::{Core3d, Core3dSystems},
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    pbr::MaterialPlugin,
    prelude::*,
    render::{
        camera::ExtractedCamera,
        render_asset::RenderAssets,
        render_resource::{
            CompareFunction, Extent3d, Origin3d, SamplerDescriptor, TexelCopyTextureInfo,
            TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
            TextureViewDescriptor,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        view::ViewDepthStencilTexture,
        RenderApp,
    },
};
use tracing::{info, warn};

use crate::{
    render::ShowDepthTextureMaterial,
    world::DEPTH_TEXTURE_SIZE,
};

// ============================================================================
// メインアプリ側のリソース
// ============================================================================

/// マテリアルへ渡す「深度テクスチャのハンドル」を保持するメインアプリ側リソース。
///
/// AsBindGroup は `Handle<Image>` をキーにしてレンダーワールドの
/// `RenderAssets<GpuImage>` を参照する。そのため、実体を CPU で作らなくても
/// 「AssetId を持つ Handle」だけは必要になる。
/// ここでは AssetId を確保するためだけの空の Image (データなし) を登録する。
#[derive(Resource, Clone, Debug)]
pub struct GpuDepthTextureHandle(pub Handle<Image>);

impl FromWorld for GpuDepthTextureHandle {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();

        // ダミー Image。new_uninit なのでピクセルデータ (CPU 配列) は持たない。
        // RenderAssetUsages::MAIN_WORLD のみ → レンダーワールドへ抽出されず、
        // GpuImage も自動生成されない (実体はこのモジュールで GPU 上に直接作る)。
        let dummy_image = Image::new_uninit(
            Extent3d {
                width: DEPTH_TEXTURE_SIZE,
                height: DEPTH_TEXTURE_SIZE,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            TextureFormat::Depth32Float,
            RenderAssetUsages::MAIN_WORLD,
        );

        // 強参照ハンドルを返す。この Handle が生きている間は Assets<Image> 内の
        // ダミー Asset も解放されず、AssetId が安定し続ける。
        GpuDepthTextureHandle(images.add(dummy_image))
    }
}

// ============================================================================
// レンダーアプリ側のリソース
// ============================================================================

/// GPU 上に直接作成した深度テクスチャ (GpuImage) を保持するレンダーワールド用リソース。
///
/// `image` は初期状態では None で、RenderDevice によって作成・登録後に Some になる。
/// `image` の中身 (Texture / TextureView / Sampler) は毎フレーム作り直さず、
/// 作成した 1 つを使い回す。マテリアルのバインドグループは GpuImage の
/// TextureView / Sampler をキャッシュするため、作り直すと古いテクスチャを指したままになる。
#[derive(Resource, Debug, Clone)]
pub struct GpuDepthTexture {
    /// マテリアルと RenderAssets<GpuImage> のキーとして使うハンドル。
    pub handle: Handle<Image>,
    /// GPU 上に直接作成し、RenderAssets<GpuImage> へ登録済みの GpuImage。
    pub image: Option<GpuImage>,
    pub size: Extent3d,
    pub format: TextureFormat,
}

/// GPU 深度テクスチャ作成・コピー・マテリアル登録を統合するプラグイン。
#[derive(Default)]
pub struct GpuDepthPlugin;

impl Plugin for GpuDepthPlugin {
    fn build(&self, app: &mut App) {
        // --- メインアプリ側の登録 ---
        // 1. ハンドル確保用リソース (FromWorld でダミー Image を Assets<Image> に登録)
        //    Assets<Image> は DefaultPlugins (AssetPlugin) が作るので、
        //    このプラグインは DefaultPlugins より後に追加すること。
        app.init_resource::<GpuDepthTextureHandle>();

        // 2. MaterialPlugin::<ShowDepthTextureMaterial> を登録する。
        //    これが `Assets<ShowDepthTextureMaterial>` リソースと、
        //    マテリアル抽出・特殊化・描画システムを作る。
        //    以前は main.rs 側でコメントアウトされていたため、
        //    `world_setup` の ResMut<Assets<ShowDepthTextureMaterial>> が
        //    「Resource does not exist」でパニックしていた。
        app.add_plugins(MaterialPlugin::<ShowDepthTextureMaterial>::default());

        // --- レンダーサブアプリ（RenderApp）への登録 ---
        // GPU テクスチャ作成とコピーはレンダーワールドで実行する必要がある。
        let handle = app.world().resource::<GpuDepthTextureHandle>().0.clone();

        let render_app = app
            .get_sub_app_mut(RenderApp)
            .expect("RenderApp should be present");

        render_app
            // Handle はメインアプリ側で固定なので、ExtractResource せず
            // プラグインビルド時にレンダーワールドのリソースへ直接埋め込む。
            .insert_resource(GpuDepthTexture {
                handle,
                image: None,
                size: Extent3d {
                    width: DEPTH_TEXTURE_SIZE,
                    height: DEPTH_TEXTURE_SIZE,
                    depth_or_array_layers: 1,
                },
                format: TextureFormat::Depth32Float,
            })
            // テクスチャ作成 + GpuImage 登録：Prepass より前に実行し、
            // コピー先を準備しておく。
            .add_systems(
                Core3d,
                create_gpu_depth_texture.before(Core3dSystems::Prepass),
            )
            // 深度コピー：Prepass 後、MainPass 前に実行。
            // GPU 上で直接作成したテクスチャをコピー先にする。
            .add_systems(
                Core3d,
                copy_depth_to_gpu_texture
                    .after(Core3dSystems::Prepass)
                    .before(Core3dSystems::MainPass),
            );
    }
}

/// GPU 上で深度テクスチャを直接作成し、GpuImage として RenderAssets<GpuImage> に登録するシステム。
///
/// `RenderDevice::create_texture()` で wgpu の Texture を生成し、
/// AsBindGroup が必要とする TextureView / 比較サンプラーと一緒に GpuImage を組み立てる。
/// `GpuDepthTextureHandle` と同じ AssetId で RenderAssets<GpuImage> に挿入することで、
/// `ShowDepthTextureMaterial` の `#[texture(0)]` / `#[sampler(1)]` から参照される。
fn create_gpu_depth_texture(
    mut gpu_depth: ResMut<GpuDepthTexture>,
    render_device: Res<RenderDevice>,
    mut gpu_images: ResMut<RenderAssets<GpuImage>>,
) {
    // すでに作成・登録済みならスキップ（1 回だけ実行）。
    if gpu_depth.image.is_some() {
        return;
    }

    let size = gpu_depth.size;
    let format = gpu_depth.format;

    // wgpu のテクスチャデスクリプタ。
    // GpuImage の texture_descriptor フィールドは 'static なラベル/フォーマットを要求するため、
    // ライフタイムを 'static に固定して型を合わせる。
    // usage は「コピー先 (COPY_DST)」と「シェーダーから読む (TEXTURE_BINDING)」のみ。
    let texture_descriptor: TextureDescriptor<'static> =
        TextureDescriptor {
            label: Some("gpu_depth_texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };

    let texture = render_device.create_texture(&texture_descriptor);

    // シェーダーの `texture_depth_2d` としてバインドするためのビュー。
    let texture_view = texture.create_view(&TextureViewDescriptor::default());

    // シェーダー側は `sampler_comparison` を宣言しているため、
    // バインドするサンプラーも比較サンプラー (compare が Some) である必要がある。
    // 元のサンプル (ImageSamplerDescriptor の compare: Always) に合わせる。
    let sampler = render_device.create_sampler(&SamplerDescriptor {
        label: Some("gpu_depth_texture_comparison_sampler"),
        compare: Some(CompareFunction::Always),
        ..default()
    });

    // GpuImage は「Bevy が Image から作る GPU 表現」と同じ構造体。
    // 自前でフィールドを埋めてしまえば、アセットパイプラインを通さずに
    // RenderAssets<GpuImage> へ登録できる。
    let gpu_image = GpuImage {
        texture: texture.clone(),
        texture_view,
        sampler,
        texture_descriptor,
        texture_view_descriptor: None,
        had_data: false,
    };

    // マテリアルの Handle<Image> と同じ AssetId で登録する。
    // → AsBindGroup の解決処理がこの GpuImage を見つけられる。
    gpu_images.insert(gpu_depth.handle.id(), gpu_image.clone());

    // コピーシステムから使えるように保持する。
    // (RenderAssets 側と Texture を共有しているので、コピーは同じ GPU テクスチャに書かれる)
    gpu_depth.image = Some(gpu_image);

    info!(
        "GPU depth texture created: {}x{}, format={:?}",
        DEPTH_TEXTURE_SIZE, DEPTH_TEXTURE_SIZE, format
    );
}

/// カメラの深度バッファから GPU テクスチャへコピーするシステム。
///
/// `RenderAssets<GpuImage>.get(handle.id())` を介さず、自前で保持している
/// `GpuImage.texture` へ直接 `copy_texture_to_texture` を発行する。
fn copy_depth_to_gpu_texture(
    // 現在レンダリング中のビュー（カメラ）に紐づく深度テクスチャを取得。
    view: ViewQuery<(&ExtractedCamera, &ViewDepthStencilTexture)>,
    gpu_depth: Res<GpuDepthTexture>,
    mut ctx: RenderContext,
) {
    // テクスチャ未作成ならコピー不可。
    let Some(gpu_image) = &gpu_depth.image else {
        return;
    };

    let (camera, depth_texture) = view.into_inner();

    // 深度専用カメラ（order < 0）のみを対象とする。
    if camera.order >= 0 {
        return;
    }

    let command_encoder = ctx.command_encoder();
    command_encoder.push_debug_group("copy depth to gpu texture");

    command_encoder.copy_texture_to_texture(
        // --- コピー元: ビュー固有の深度テクスチャ ---
        TexelCopyTextureInfo {
            texture: depth_texture.texture(),
            mip_level: 0,
            origin: Origin3d::default(),
            aspect: TextureAspect::All,
        },
        // --- コピー先: GPU 上で直接作成したテクスチャ ---
        TexelCopyTextureInfo {
            texture: &gpu_image.texture,
            mip_level: 0,
            origin: Origin3d::default(),
            aspect: TextureAspect::All,
        },
        // コピー範囲：GPU テクスチャと同じサイズ。
        gpu_depth.size,
    );

    command_encoder.pop_debug_group();
}

/// フレーム時間と GPU テクスチャ状態をログ出力する診断システム。
///
/// `DiagnosticsStore` からフレーム時間情報を取得し、オーバーヘッドの
/// 目安として定期的に出力する。
/// (現在は GpuDepthDiagnosticsPlugin 側で診断しているため未使用)
#[allow(dead_code)]
fn report_gpu_depth_diagnostics(
    diagnostics: Res<DiagnosticsStore>,
    gpu_depth: Option<Res<GpuDepthTexture>>,
) {
    // FPS 診断値を取得。
    if let Some(fps_diagnostic) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
        if let Some(fps_value) = fps_diagnostic.value() {
            info!(fps = %fps_value, "frame diagnostics");
        }
    }

    // GPU テクスチャの作成状態をログ出力。
    if let Some(gpu_depth) = gpu_depth {
        match &gpu_depth.image {
            Some(_) => {
                info!(
                    texture_size = ?gpu_depth.size,
                    format = ?gpu_depth.format,
                    "gpu depth texture ready"
                );
            }
            None => {
                warn!("gpu depth texture not yet created");
            }
        }
    }
}
