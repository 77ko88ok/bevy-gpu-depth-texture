//! Bevy 0.20 depth-to-texture 学習用クレート。
//!
//! Rust の慣習に合わせ、`lib.rs` は「クレートのルート」として
//! モジュール宣言と公開 API の整理だけを担当する。
//!
//! - 外部クレート（bevy, tracing, wgpu など）は Cargo.toml で管理し、
//!   使うモジュールの中で直接 `use` する
//! - 内部モジュール間の参照は `crate::モジュール名::項目名` で行う
//! - 公開したい内部モジュールはここで `pub mod` 宣言する

pub mod gpu_depth_diagnostics;
pub mod gpu_depth_integration;
pub mod gpu_depth_texture;
pub mod render;
pub mod setup;
pub mod world;
