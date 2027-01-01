//! Widget system implementing WoW's UI object hierarchy.

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use anchor::AnchorPoint;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use sim_widget::widget::anchor;
