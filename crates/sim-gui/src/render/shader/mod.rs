//! GPU-accelerated shader rendering for WoW UI frames.
//!
//! This module provides wgpu-based rendering using iced's `shader::Primitive` trait,
//! replacing the CPU-bound canvas rendering with GPU-accelerated quad batching.

pub mod atlas;
pub mod atlas_bc;
mod atlas_bind_groups;
mod atlas_large;
mod atlas_mipmaps;
mod bc_mip_levels;
mod pipeline;
pub mod primitive;
mod primitive_textures;
mod program;
pub(crate) use sim_render::shader::quad;
pub(crate) use sim_render::shader::quad_batch_extras;
pub(crate) use sim_render::shader::quad_nine_slice;

pub use atlas::{GLYPH_ATLAS_TEX_INDEX, GpuTextureAtlas, TextureEntry};
pub use atlas_bc::{BcFormat, BcTextureEntry};
pub use pipeline::WowUiPipeline;
pub use primitive::{GpuBcTextureData, GpuTextureData, WowUiPrimitive, load_texture_or_crop};
pub use program::WowUiProgram;
pub use quad::EXTRA_MASKS;
pub use quad::FLAG_BORDER_MASK;
pub use quad::FLAG_BORDER_SHIFT;
pub use quad::FLAG_CIRCLE_CLIP;
pub use quad::FLAG_DESATURATE;
pub use quad::FLAG_MASK_LUMINANCE;
pub use quad::FLAG_NEAREST;
pub use quad::MAX_LEVEL_SHIFT;
pub use quad::{BlendMode, FrameQuadSnapshot, QuadBatch, QuadVertex, TextureRequest};
pub use quad_batch_extras::ThreeSlicePathParams;
pub use quad_nine_slice::NineSliceTextures;

#[cfg(test)]
fn request_atlas_test_device() -> (wgpu::Device, wgpu::Queue) {
    // Match headless adapter order. LowPower can prefer EGL over usable Vulkan software.
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    pollster::block_on(async {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .expect("atlas tests require a wgpu adapter");
        adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .unwrap_or_else(|error| {
                panic!(
                    "create atlas test device {:?}: {error:?}",
                    adapter.get_info()
                )
            })
    })
}
