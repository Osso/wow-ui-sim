//! Widget system implementing WoW's UI object hierarchy.

use sim_widget::widget::anchor;
pub mod cooldown_state;
mod font_properties;
pub mod frame;
use sim_widget::widget::frame_enums;
use sim_widget::widget::frame_types;
pub mod registry;
pub use anchor::{Anchor, AnchorPoint};
pub use cooldown_state::CooldownState;
pub use font_properties::FontProperties;
#[cfg(feature = "client-wrath")]
pub use frame::Backdrop;
#[cfg(feature = "client-wrath")]
pub use frame::Color;
pub use frame::Frame;
pub use frame::TextJustify;
pub use frame_enums::FrameStrata;
pub use registry::ForbiddenCreation;
pub use registry::WidgetRegistry;

pub use sim_widget::widget::WidgetType;
