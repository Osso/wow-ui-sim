#[cfg(any(modern_retail_api, not(feature = "client-wrath")))]
pub(crate) use sim_base::lua_api::globals::unit_misc::existing_guid_for_unit;
pub(crate) use sim_base::lua_api::globals::unit_misc::guid_for_unit;
