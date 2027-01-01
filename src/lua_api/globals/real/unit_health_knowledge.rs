#[cfg(any(
    any(feature = "client-era", feature = "client-anniversary"),
    feature = "client-mists"
))]
pub(crate) use sim_combat::lua_api::globals::real::unit_health_knowledge::register;
