// ============================================================================
// src/gpu_depth_texture.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。GPU 上で深度テクスチャを直接作成するデモモジュール。
//
// 学習目的:
//   - RenderDevice::create_texture() で GPU 上に深度テクスチャを直接作成
//   - RenderAssets<GpuImage> / Assets<Image> アセットパイプラインを介さず
//     wgpu テクスチャをコピー先に使用
//   - copy_texture_to_texture のコピー先として生 Texture を渡す
//
// 使用方法:
//   use bevy_gpu_depth_texture::gpu_depth_texture::GpuDepthPlugin;
//   app.add_plugins(GpuDepthPlugin);
//
// 注意:
//   Bevy の標準マテリアル（AsBindGroup + #[texture(...)]）は
//   Handle<Image> を前提としているため、Raw Texture をシェーダーで
//   サンプリングするにはカスタムレンダーグラフまたは GpuImage の
//   手動登録が必要です。本モジュールは「GPU テクスチャ作成＋コピー」
//   までを焦点にしています。
// ============================================================================

use bevy::{
    core_pipeline::schedule::{Core3d, Core3dSystems},
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::{
        camera::ExtractedCamera,
        render_resource::{
            Extent3d, Origin3d, TexelCopyTextureInfo, Texture, TextureAspect,
            TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        view::ViewDepthStencilTexture,
        RenderApp,
    },
};
use tracing::{info, warn};

// 深度テクスチャサイズ（テクセル単位）
const GPU_DEPTH_TEXTURE_SIZE: u32 = 256;

// GPU 上に作成した深度テクスチャを保持するリソース。
// `texture` は初期状態では None で、RenderDevice によって作成後に Some になる。
#[derive(Resource, Debug, Clone)]
pub struct GpuDepthTexture {
    pub texture: Option<Handle<Image>>, // Option<Texture>
    pub size: Extent3d,
    pub format: TextureFormat,
}

impl Default for GpuDepthTexture {
    fn default() -> Self {
        Self {
            texture: None,
            size: Extent3d {
                width: GPU_DEPTH_TEXTURE_SIZE,
                height: GPU_DEPTH_TEXTURE_SIZE,
                depth_or_array_layers: 1,
            },
            format: TextureFormat::Depth32Float,
        }
    }
}

/// GPU 深度テクスチャ作成・コピーを統合するプラグイン。
#[derive(Default)]
pub struct GpuDepthPlugin;

impl Plugin for GpuDepthPlugin {
    fn build(&self, app: &mut App) {
        // --- フレーム時間診断プラグイン（オーバーヘッド計測用）---
        // FrameTimeDiagnosticsPlugin を追加すると、DiagnosticsStore を通じて
        // FPS やフレーム時間を取得できるようになる。
        // FrameTimeDiagnosticsPlugsinが重複するのでコメントアウト
        //app.add_plugins(FrameTimeDiagnosticsPlugin::default());

        // --- レンダーサブアプリ（RenderApp）への登録 ---
        // GPU テクスチャ作成とコピーはレンダーワールドで実行する必要があるため、
        // RenderApp の Core3d スケジュールにシステムを登録する。
        let render_app = app
            .get_sub_app_mut(RenderApp)
            .expect("RenderApp should be present");

        render_app
            .init_resource::<GpuDepthTexture>()
            // テクスチャ作成：Prepass より前に実行し、深度バッファが書き込まれる前に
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

        // --- メインアプリでの診断ログ出力（Update）---
        // main.rsでadd_plugins(GpuDepthDiagnosticsPlugin)で試す
        //app.add_systems(Update, report_gpu_depth_diagnostics);
        
    }
}

/// GPU 上で深度テクスチャを直接作成するシステム。
///
/// `RenderDevice::create_texture()` を呼び出し、wgpu の Texture オブジェクトを
/// レンダーワールド上で生成する。CPU 側の `Assets<Image>` やアセットサーバーを
/// 介さないため、非同期ロード・準備ステップが発生しない。
fn create_gpu_depth_texture(
    mut gpu_depth: ResMut<GpuDepthTexture>,
    render_device: Res<RenderDevice>,
) {
    // すでに作成済みならスキップ（1 回だけ実行）。
    if gpu_depth.texture.is_some() {
        return;
    }

    let size = Extent3d {
        width: GPU_DEPTH_TEXTURE_SIZE,
        height: GPU_DEPTH_TEXTURE_SIZE,
        depth_or_array_layers: 1,
    };

    // wgpu のテクスチャデスクリプタ。
    // Bevy の TextureFormat は wgpu::TextureFormat と整合する。
    let texture = render_device.create_texture(&TextureDescriptor {
        label: Some("gpu_depth_texture"),
        size: Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: size.depth_or_array_layers,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::COPY_DST
            | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });

    *gpu_depth = GpuDepthTexture {
        texture: Some(texture),
        size,
        format: TextureFormat::Depth32Float,
    };

    info!(
        "GPU depth texture created: {}x{}, format={:?}",
        GPU_DEPTH_TEXTURE_SIZE, GPU_DEPTH_TEXTURE_SIZE, TextureFormat::Depth32Float
    );
}

/// カメラの深度バッファから GPU テクスチャへコピーするシステム。
///
/// `RenderAssets<GpuImage>.get(handle.id())` を介さず、直接 `Texture` へ
/// `copy_texture_to_texture` を発行する。これでアセットパイプライン経由の
/// ルックアップオーバーヘッドを回避できる。
fn copy_depth_to_gpu_texture(
    // 現在レンダリング中のビュー（カメラ）に紐づく深度テクスチャを取得。
    view: ViewQuery<(&ExtractedCamera, &ViewDepthStencilTexture)>,
    gpu_depth: Res<GpuDepthTexture>,
    mut ctx: RenderContext,
) {
    // テクスチャ未作成ならコピー不可。
    let Some(gpu_texture) = &gpu_depth.texture else {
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
            texture: texture,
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
fn report_gpu_depth_diagnostics(
    diagnostics: Res<DiagnosticsStore>,
    gpu_depth: Option<Res<GpuDepthTexture>>,
) {
    // FPS 診断値を取得。
    if let Some(fps_diagnostic) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS)
    {
        if let Some(fps_value) = fps_diagnostic.value() {
            info!(fps = %fps_value, "frame diagnostics");
        }
    }

    // GPU テクスチャの作成状態をログ出力。
    if let Some(gpu_depth) = gpu_depth {
        match &gpu_depth.texture {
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
