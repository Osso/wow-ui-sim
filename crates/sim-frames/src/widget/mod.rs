//! Widget system implementing WoW's UI object hierarchy.

use sim_widget::widget::anchor;
pub mod clamp_geometry;
pub mod click_registration;
pub mod cooldown_layer;
pub mod cooldown_state;
pub mod editbox;
mod font_properties;
pub mod frame;
pub mod frame_attributes;
pub mod hyperlinks;
pub mod wrap_mode;
use sim_widget::widget::frame_enums;
use sim_widget::widget::frame_types;
pub mod registry;
pub mod statusbar_fill;
pub mod texture_filter;
pub mod vertex_color;
pub use anchor::{Anchor, AnchorPoint};
pub use click_registration::frame_is_button;
pub use click_registration::frame_key_click_registration_matches;
pub use cooldown_layer::CooldownLayer;
pub use editbox::EDITBOX_HIGHLIGHT_COLOR;
pub use editbox::EditBoxPresentation;
pub use font_properties::FontProperties;
pub use frame::AlphaGradient;
pub use frame::AttributeValue;
pub use frame::Color;
pub use frame::FontFlags;
pub use frame::Frame;
pub use frame::FrameCold;
pub use frame::Gradient;
pub use frame::LineAnchor;
pub use frame::LinePresentation;
pub use frame::MASK_TEXTURE_LIMIT;
pub(crate) use frame::MINIMUM_FONTSTRING_EXTENT;
pub use frame::TextJustify;
pub use frame::TextOutline;
pub(crate) use frame_attributes::attribute_key;
pub use frame_enums::{DrawLayer, FrameStrata};
pub use frame_types::{
    ModelSceneCameraState, TextSegment, texture_alpha_byte, texture_alpha_from_byte,
};
pub use registry::AnchorCyclePath;
pub use registry::ButtonState;
pub use registry::ForbiddenCreation;
pub use registry::PivotChange;
pub use registry::PivotTransform;
#[cfg(modern_retail_api)]
pub use registry::RadialProgress;
pub use registry::RegionTransform;
pub use registry::WidgetRegistry;
#[cfg(feature = "client-wrath")]
pub(crate) use registry::has_queryable_rect;
pub(crate) use registry::slot_draw_layer;
pub use texture_filter::TextureFilter;
pub use vertex_color::VertexColor;
pub(crate) use vertex_color::decode_vertex_color_byte;
pub use wrap_mode::WrapMode;

pub use sim_widget::widget::WidgetType;
