//! Global widget registry for tracking all widgets.

pub use sim_base::widget::registry::ForbiddenCreation;
pub use sim_base::widget::registry::RenderDirtyBatch;
pub use sim_base::widget::registry::RenderDirtySource;
pub use sim_base::widget::registry::WidgetRegistry;
mod anchor;
mod button_slots;
mod edge_fade;
mod radial_progress;
mod region_animation;
mod render_groups;
pub use anchor::AnchorCyclePath;
pub use button_slots::ButtonState;
pub use edge_fade::EdgeFade;
pub use radial_progress::RadialProgress;
pub use region_animation::{PivotChange, PivotTransform, RegionTransform};
pub use render_groups::CooldownPart;
