#[cfg(feature = "retail-12-0-7")]
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::is_group_assistant;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::is_group_assistant;
#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wrath")))]
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::is_group_assistant;
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::is_group_leader;
