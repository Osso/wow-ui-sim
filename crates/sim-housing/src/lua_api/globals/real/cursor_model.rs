pub(crate) use sim_base::lua_api::globals::real::cursor_model::legacy_changed;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) use sim_base::lua_api::globals::real::cursor_model::modeled;
pub(crate) use sim_base::lua_api::globals::real::cursor_model::place;
