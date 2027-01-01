pub mod frame;
use sim_widget::widget::frame_enums;
use sim_widget::widget::frame_types;
pub mod registry;
pub use frame::AttributeValue;
pub use frame::Frame;
pub use frame_enums::FrameStrata;
pub use registry::WidgetRegistry;
pub(crate) use registry::is_drawn_region;
pub(crate) use registry::is_region_object;

pub use sim_widget::widget::WidgetType;
