#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::spell_flyout_legacy::register_admin;
pub(crate) use sim_combat::lua_api::globals::real::spell_flyout_legacy::register_legacy_spell_flyout_globals;
