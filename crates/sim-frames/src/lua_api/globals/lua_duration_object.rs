pub(crate) use sim_base::lua_api::globals::lua_duration_object::duration_has_secret_values;
pub(crate) use sim_base::lua_api::globals::lua_duration_object::is_duration_object;
pub(crate) use sim_base::lua_api::globals::lua_duration_object::read_cooldown_widget_timing;
pub(crate) use sim_base::lua_api::globals::lua_duration_object::read_statusbar_elapsed_fraction;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod formatting;
