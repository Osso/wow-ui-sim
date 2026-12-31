//! Widget system implementing WoW's UI object hierarchy.

use sim_widget::widget::anchor;
mod affine;
pub mod clamp_geometry;
mod click_registration;
mod cooldown_layer;
pub(crate) mod cooldown_state;
pub(crate) mod editbox;
mod editbox_history;
mod font_properties;
mod frame;
mod frame_attributes;
mod frame_id_cache;
mod hyperlinks;
mod wrap_mode;
pub(crate) use frame_id_cache::FrameIdCache;
use sim_widget::widget::frame_enums;
mod frame_size;
use sim_widget::widget::frame_types;
mod editbox_limits;
mod registry;
pub mod statusbar_fill;
mod string_height;
mod text_limits;
mod texture_filter;
mod vertex_color;

pub use affine::{Affine2, Quad, RAW_ORIGIN_UNIT};
pub use anchor::{Anchor, AnchorPoint};
pub use clamp_geometry::{ClampGeometryAuxWord, ClampInsetAccessInput};
pub use click_registration::{
    frame_click_registration_matches, frame_is_button, frame_key_click_registration_matches,
};
pub use cooldown_layer::{CooldownLayer, CooldownSource};
pub use cooldown_state::CooldownState;
pub use editbox::{
    EDITBOX_HIGHLIGHT_COLOR, EditBoxLayoutInput, EditBoxLayoutSettings, EditBoxPresentation,
};
pub use font_properties::FontProperties;
pub(crate) use frame::MINIMUM_FONTSTRING_EXTENT;
pub use frame::{
    AlphaGradient, AttributeValue, Backdrop, Color, FontFlags, Frame, FrameCold, Gradient,
    LineAnchor, LinePresentation, MASK_TEXTURE_LIMIT, MinimapBlobLayerStyle, MinimapBlobRingStyle,
    TextJustify, TextOutline,
};
pub use frame_attributes::FrameAttributes;
pub(crate) use frame_attributes::attribute_key;
pub use frame_enums::{DrawLayer, FrameStrata};
pub use frame_types::{
    ModelSceneCameraState, TextSegment, texture_alpha_byte, texture_alpha_from_byte,
};
pub use hyperlinks::hyperlink_receiver;
#[cfg(feature = "client-wrath")]
pub(crate) use registry::has_queryable_rect;
pub use registry::{
    AnchorCyclePath, ButtonState, CooldownPart, EdgeFade, ForbiddenCreation, PivotChange,
    PivotTransform, RadialProgress, RegionTransform, RenderDirtyBatch, RenderDirtySource,
    WidgetRegistry,
};
pub(crate) use registry::{is_drawn_region, is_region_object, slot_draw_layer};
pub(crate) use registry::{is_region, is_strata_root_boundary, starts_render_group};
pub use string_height::{StoredStringHeight, TextScreen};
pub use texture_filter::TextureFilter;
pub use vertex_color::VertexColor;
pub(crate) use vertex_color::decode_vertex_color_byte;
pub use wrap_mode::WrapMode;

pub use sim_widget::widget::{WidgetType, next_region_order, next_widget_id};
