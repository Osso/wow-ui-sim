//! Post-load workarounds that are still required on the live rilua path.

#[cfg(feature = "client-mists")]
mod logging;
pub(crate) mod permanent;
mod temporary;
pub(crate) use temporary::secure_env_global_snapshot::{
    copy_globals_into_secureenv_without_publication_evidence,
    refresh_missing_globals_for_secure_addon,
};
pub(crate) use temporary::secure_legacy_unit_globals::{
    copy_legacy_unit_globals_to_secureenv, publish_forever_verified_unit_globals,
};

#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_arena_roster;
pub(crate) use temporary::wrath_minimap_ping_coordinates;

#[cfg(not(modern_retail_api))]
pub(crate) use temporary::unit_modifier_defaults::register_all as register_unit_modifier_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_startup_defaults;

pub(crate) use temporary::pet_spec_catalog_default::default_catalog as default_pet_spec_catalog;

pub fn apply(_env: &crate::lua_api::WowLuaEnv) {
    #[cfg(feature = "client-mists")]
    logging::log_step(_env, "mists::post_load", || {
        crate::mists::post_load::apply(_env);
    });
}

pub(crate) fn apply_permanent_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    permanent::apply_bootstrap(lua)
}

pub(crate) fn apply_temporary_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::build_identity_defaults::apply_bootstrap(lua)?;
    crate::c_api::c_event_scheduler::apply_bootstrap(lua)?;
    crate::c_api::private_aura_callbacks::apply_bootstrap(lua)?;
    #[cfg(not(modern_retail_api))]
    temporary::legacy_store_ui::apply_availability_bootstrap(lua)?;
    #[cfg(modern_retail_api)]
    crate::c_api::c_garrison_mission_lists::register(rilua::LuaApiMut::state_mut(lua))?;
    temporary::debug_environment_defaults::apply_bootstrap(lua)
}

pub fn close_startup_special_windows_before_first_frame(env: &crate::lua_api::WowLuaEnv) {
    temporary::startup_windows::close_before_first_frame(env);
}

pub(crate) fn sanitize_imported_wtf_addon_saved_variables(
    state: &mut rilua::vm::state::LuaState,
    addon_name: &str,
) {
    temporary::details_saved_variables::sanitize_imported_wtf_addon(state, addon_name);
}

pub fn apply_post_event(env: &crate::lua_api::WowLuaEnv) {
    show_chat_after_startup(env);
}

fn show_chat_after_startup(env: &crate::lua_api::WowLuaEnv) {
    let screen = env.state().borrow().screen_kind;
    // Retail/PTR/Forever Login's GlueParent owns chat visibility. Preserve the
    // legacy profiles' existing post-event chat fixture outside that scope.
    let is_modeled_login = screen == crate::screen::ScreenKind::Login
        && crate::c_api::game_mode_display::modern_profile();
    if screen != crate::screen::ScreenKind::CharacterSelect && !is_modeled_login {
        crate::lua_api::chat_init::show_chat_frame(env);
    }
}
