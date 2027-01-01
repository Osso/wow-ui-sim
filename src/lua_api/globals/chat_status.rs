#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_combat::lua_api::globals::chat_status::register_queries;
pub(super) use sim_combat::lua_api::globals::chat_status::send_status;
