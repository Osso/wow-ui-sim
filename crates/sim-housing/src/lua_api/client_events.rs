#[cfg(any(
    any(feature = "retail-12-0-0", feature = "client-wowforever"),
    feature = "housing-inspect-mode"
))]
pub(crate) use sim_base::lua_api::client_events::signal;
