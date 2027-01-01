#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::channel_verbs::publish_system_line;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::lua_api::globals::channel_verbs::zone_channel_id;
