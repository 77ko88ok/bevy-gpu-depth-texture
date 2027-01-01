pub use std::f32::consts::{FRAC_PI_2, PI};

pub use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    color::palettes::css::LIME,
    core_pipeline::{prepass::DepthPrepass, schedule::Core3d, Core3dSystems},
    image::{ImageCompareFunction, ImageSampler, ImageSamplerDescriptor},
    math::ops::{acos, atan2, sin_cos},
    prelude::*,
    render::{
        camera::ExtractedCamera,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            AsBindGroup, Extent3d, Origin3d, TexelCopyTextureInfo, TextureAspect, TextureDimension,
            TextureFormat,
        },
        renderer::{RenderContext, ViewQuery},
        texture::GpuImage,
        view::ViewDepthStencilTexture,
        RenderApp,
    },
    shader::ShaderRef,
};

mod render;
mod setup;
mod world;
mod gpu_depth_diagnostics;
mod gpu_depth_texture;

pub use render::*;
pub use setup::*;
pub use world::*;
pub use gpu_depth_diagnostics::*;
pub use gpu_depth_texture::*;