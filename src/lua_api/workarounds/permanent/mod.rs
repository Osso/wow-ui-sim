//! Permanent compatibility workarounds for intentionally unsupported UI scope.
//!
//! These are not WoW API implementations. They are explicit simulator
//! compromises kept out of the generic bootstrap/C API surface.

#[cfg(any(modern_retail_api, classic_client_api))]
pub(crate) mod absent_client_services;
#[cfg(modern_retail_api)]
mod absent_help_service;
mod commentator_camera;
mod flash_client_icon;
mod host_platform;
#[cfg(classic_client_api)]
pub(crate) mod product_choice;
mod world_camera;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_absent_services;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    commentator_camera::apply_bootstrap(lua)?;
    flash_client_icon::apply_bootstrap(lua)?;
    host_platform::apply_bootstrap(lua)?;
    world_camera::apply_bootstrap(lua)
}
