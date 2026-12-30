//! GPU rendering of UI frames, with the text layout of `wow_ui_sim::render`.

pub use wow_ui_sim::render::*;

pub mod glyph;
pub mod headless;
pub mod shader;
pub mod text;
pub use glyph::{
    GlyphAtlas, StyledTextRequest, TextLayoutCacheRequest, TextStyle, emit_text_quads,
};
pub use shader::ThreeSlicePathParams;
pub use shader::{
    FrameQuadSnapshot, GpuBcTextureData, GpuTextureAtlas, GpuTextureData, NineSliceTextures,
    QuadBatch, QuadVertex, TextureEntry, TextureRequest, WowUiPipeline, WowUiPrimitive,
    WowUiProgram, load_texture_or_crop,
};
pub use sim_render::texture;
pub use text::TextRenderer;
pub use texture::{
    draw_horizontal_slice_texture, draw_nine_slice_texture, draw_scaled_texture,
    draw_texture_with_texcoords, draw_tiled_texture,
};
