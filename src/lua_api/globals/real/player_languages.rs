#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_system::lua_api::globals::real::player_languages::has_racial_language;
pub use sim_system::lua_api::globals::real::player_languages::register_all;
