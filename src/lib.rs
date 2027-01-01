//! Bevy 0.20 depth-to-texture 学習用クレート。
//!
//! 外部クレートの再エクスポートと内部モジュールの公開をこのファイルで
//! 一元管理する。各モジュールは `crate::...` 経由で必要な項目を
//! インポートする。

// ============================================================================
// 外部クレート
// ============================================================================
pub use bevy;
pub use bevy_mod_debugdump;
pub use tracing;
pub use wgpu;

// ============================================================================
// Bevy の項目
// ============================================================================
pub use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    color::palettes::css::LIME,
    core_pipeline::{
        prepass::DepthPrepass,
        schedule::{Core3d, Core3dSystems},
    },
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    image::{ImageCompareFunction, ImageSampler, ImageSamplerDescriptor},
    math::ops::{acos, atan2, sin_cos},
    prelude::*,
    render::{
        camera::ExtractedCamera,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            AsBindGroup, Extent3d, Origin3d, TexelCopyTextureInfo, Texture, TextureAspect,
            TextureDimension, TextureFormat, TextureUsages,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::GpuImage,
        view::ViewDepthStencilTexture,
        RenderApp,
    },
    shader::ShaderRef,
};

// ============================================================================
// 標準ライブラリ
// ============================================================================
pub use std::f32::consts::{FRAC_PI_2, PI};

// ============================================================================
// tracing マクロ
// ============================================================================
pub use tracing::{debug, info, warn};

// ============================================================================
// 内部モジュール
// ============================================================================
pub mod gpu_depth_diagnostics;
pub mod gpu_depth_integration;
pub mod gpu_depth_texture;
pub mod render;
pub mod setup;
pub mod world;

// ============================================================================
// 内部モジュールの再エクスポート
// ============================================================================
pub use gpu_depth_diagnostics::*;
pub use gpu_depth_texture::*;
pub use render::*;
pub use setup::*;
pub use world::*;
