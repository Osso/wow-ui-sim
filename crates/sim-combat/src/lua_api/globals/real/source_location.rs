#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::real::source_location::with_caller_position;
