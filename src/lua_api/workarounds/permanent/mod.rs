//! Permanent compatibility workarounds for intentionally unsupported UI scope.
//!
//! These are not WoW API implementations. They are explicit simulator
//! compromises kept out of the generic bootstrap/C API surface.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod absent_client_services;
mod achievement_display;
mod commentator_camera;
mod flash_client_icon;
mod host_platform;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    achievement_display::apply_bootstrap(lua)?;
    commentator_camera::apply_bootstrap(lua)?;
    flash_client_icon::apply_bootstrap(lua)?;
    host_platform::apply_bootstrap(lua)
}

pub(crate) fn reapply_achievement_display_after_blizzard_load(env: &crate::lua_api::WowLuaEnv) {
    achievement_display::reapply_after_blizzard_load(env);
}
