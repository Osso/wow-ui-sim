#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use sim_base::lua_api::globals::real::portraits::apply_portrait_file;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use sim_combat::lua_api::globals::real::portraits::apply_unit_portrait;
pub(crate) use sim_combat::lua_api::globals::real::portraits::register;
