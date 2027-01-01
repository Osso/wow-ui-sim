//! Supplied navigation target state for Retail and WoW Forever.
//!
//! API declarations: Retail and Forever `InGameNavigationDocumentation.lua`.
//! Behaviour is INFERRED, R88ff (native evidence pending).

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod map_waypoint;
