#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::is_group_leader;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::group_queries::relationships::unit_is_connected_in_state;
