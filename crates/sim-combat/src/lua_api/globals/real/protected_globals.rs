#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refuse_tainted_call_with;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refuse_tainted_caller;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refused_inside;
