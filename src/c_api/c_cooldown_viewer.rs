pub use sim_base::c_api::c_cooldown_viewer::CooldownViewerAvailability;
pub use sim_base::c_api::c_cooldown_viewer::CooldownViewerCooldown;
pub use sim_base::c_api::c_cooldown_viewer::GroupBuffItem;
pub(super) use sim_combat::c_api::c_cooldown_viewer::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_cooldown_viewer::register_admin;
