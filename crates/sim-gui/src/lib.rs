//! Iced GUI front end and simulator binaries for `wow-ui-sim`.

// The `Sync` check of `WowUiPipeline` follows wgpu's recursive types past the default limit of 128:
// `BindGroupLayout` -> `Global` -> `Hub` -> `Registry<CommandBuffer>`. Rust 1.102 warns (rust-lang/rust#159228).
#![recursion_limit = "256"]

#[cfg(feature = "fast-build")]
use iced_dynamic as _;

#[cfg(feature = "gui")]
pub mod dump_texture;
pub mod iced_app;
#[cfg(feature = "gui")]
pub mod render;
#[cfg(feature = "gui")]
pub mod screenshot_output;
