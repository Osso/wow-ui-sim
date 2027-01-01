#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(modern_retail_api)]
pub(super) use sim_social::lua_api::globals::real::glue_character_season::is_character_timerunning;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_social::lua_api::globals::real::glue_character_season::register;
