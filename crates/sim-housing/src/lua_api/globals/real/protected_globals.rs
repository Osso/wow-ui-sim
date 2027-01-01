#[cfg(any(
    all(
        any(feature = "retail-12-1-5", feature = "client-wowforever"),
        modern_retail_api
    ),
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::lua_api::globals::real::protected_globals::protected_call_refused;
#[cfg(collections_api)]
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refused_inside;
