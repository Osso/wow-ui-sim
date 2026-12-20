//! Widget system implementing WoW's UI object hierarchy.

use sim_widget::widget::anchor;
pub mod clamp_geometry;
pub(crate) mod editbox;
mod editbox_history;
mod frame;
mod frame_id_cache;
pub(crate) use frame_id_cache::FrameIdCache;
use sim_widget::widget::frame_enums;
mod frame_size;
use sim_widget::widget::frame_types;
mod registry;

pub use crate::atlas::NineSliceAtlasInfo;
pub use anchor::{Anchor, AnchorPoint};
pub use clamp_geometry::{ClampGeometryAuxWord, ClampInsetAccessInput};
pub use editbox::{EditBoxLayoutInput, EditBoxLayoutSettings, EditBoxPresentation};
pub use frame::{
    AlphaGradient, AttributeValue, Backdrop, Color, FontFlags, Frame, FrameCold, Gradient,
    LineAnchor, MinimapBlobLayerStyle, MinimapBlobRingStyle, TextJustify, TextOutline,
};
pub use frame_enums::{DrawLayer, FrameStrata};
pub use frame_types::{TextSegment, texture_alpha_byte, texture_alpha_from_byte};
#[cfg(feature = "client-wrath")]
pub(crate) use registry::has_queryable_rect;
pub use registry::{AnchorCyclePath, RenderDirtyBatch, RenderDirtySource, WidgetRegistry};

pub use sim_widget::widget::{WidgetType, next_region_order, next_widget_id};
