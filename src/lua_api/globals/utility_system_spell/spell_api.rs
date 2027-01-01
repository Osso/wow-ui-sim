#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use sim_combat::lua_api::globals::utility_system_spell::spell_api::guid_unit_token;
pub(super) use sim_combat::lua_api::globals::utility_system_spell::spell_api::register_spell_globals;
