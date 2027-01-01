#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    collections_api
))]
pub(crate) use sim_base::lua_api::globals::real::math_extensions::random_index;
