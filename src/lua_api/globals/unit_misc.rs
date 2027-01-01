#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_base::lua_api::globals::unit_misc::read_existing_unit;
pub use sim_combat::lua_api::globals::unit_misc::register_all;
