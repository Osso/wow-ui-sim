#[cfg(all(any(modern_retail_api, classic_client_api), feature = "retail-12-1-5"))]
pub(crate) use sim_base::lua_api::globals::quest_surface::legacy_globals::legacy_quest_green_range;
