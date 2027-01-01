#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_system::lua_api::globals::real::debug_environment::register_all;
pub(crate) use sim_system::lua_api::globals::real::debug_environment::register_run_script;
