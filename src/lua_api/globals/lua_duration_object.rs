//! LuaDurationObject userdata type for WoW duration tracking.

pub(crate) use sim_combat::lua_api::globals::lua_duration_object::new_duration_object_value;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::lua_duration_object::push_timed_duration_object;
pub use sim_combat::lua_api::globals::lua_duration_object::register_lua_duration_object;
pub(crate) mod core;
