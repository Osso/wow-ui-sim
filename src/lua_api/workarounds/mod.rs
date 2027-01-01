//! Workarounds that are still required on the live rilua path.

pub(crate) use sim_loading::lua_api::workarounds::apply_permanent_bootstrap;
pub(crate) mod permanent;
mod temporary;

pub(crate) use temporary::glue_chat_edit_box::hide as hide_glue_chat_edit_box;
pub(crate) use temporary::secure_env_global_snapshot::copy_globals_into_secureenv_without_publication_evidence;
pub(crate) use temporary::secure_legacy_unit_globals::{
    copy_legacy_unit_globals_to_secureenv, publish_forever_verified_unit_globals,
};

#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_startup_defaults;

pub(crate) fn apply_temporary_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::build_identity_defaults::apply_bootstrap(lua)?;
    crate::c_api::c_event_scheduler::apply_bootstrap(lua)?;
    crate::c_api::private_aura_callbacks::apply_bootstrap(lua)?;
    #[cfg(modern_retail_api)]
    crate::c_api::c_garrison_mission_lists::register(rilua::LuaApiMut::state_mut(lua))?;
    #[cfg(feature = "client-wrath")]
    temporary::debug_environment_defaults::apply_bootstrap(lua)?;
    Ok(())
}
