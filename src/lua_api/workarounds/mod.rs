//! Workarounds that are still required on the live rilua path.

pub(crate) mod permanent;
mod temporary;

pub(crate) use temporary::glue_chat_edit_box::hide as hide_glue_chat_edit_box;
pub(crate) use temporary::secure_env_global_snapshot::copy_globals_into_secureenv_without_publication_evidence;
pub(crate) use temporary::secure_legacy_unit_globals::{
    copy_legacy_unit_globals_to_secureenv, publish_forever_verified_unit_globals,
};

pub(crate) use temporary::wrath_minimap_ping_coordinates;

#[cfg(not(modern_retail_api))]
pub(crate) use temporary::unit_modifier_defaults::register_all as register_unit_modifier_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_startup_defaults;

pub(crate) use temporary::pet_spec_catalog_default::default_catalog as default_pet_spec_catalog;

pub(crate) fn apply_permanent_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    permanent::apply_bootstrap(lua)
}

pub(crate) fn apply_temporary_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::build_identity_defaults::apply_bootstrap(lua)?;
    crate::c_api::c_event_scheduler::apply_bootstrap(lua)?;
    crate::c_api::private_aura_callbacks::apply_bootstrap(lua)?;
    #[cfg(modern_retail_api)]
    crate::c_api::c_garrison_mission_lists::register(rilua::LuaApiMut::state_mut(lua))?;
    temporary::debug_environment_defaults::apply_bootstrap(lua)
}
