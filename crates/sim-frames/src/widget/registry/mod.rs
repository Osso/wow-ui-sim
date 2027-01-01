//! Global widget registry for tracking all widgets.

pub use sim_base::widget::registry::ForbiddenCreation;
pub use sim_base::widget::registry::WidgetRegistry;
pub mod anchor;
pub mod button_slots;
pub mod radial_progress;
pub mod region_animation;
pub mod size_changes;

pub use anchor::AnchorCyclePath;
pub use button_slots::ButtonState;
pub(crate) use button_slots::slot_draw_layer;
#[cfg(modern_retail_api)]
pub use radial_progress::RadialProgress;
pub use region_animation::{PivotChange, PivotTransform, RegionTransform};
#[cfg(feature = "client-wrath")]
pub(crate) use size_changes::has_queryable_rect;
