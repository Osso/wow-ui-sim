pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::coerce_number;
#[cfg(all(feature = "table-count-info", not(feature = "client-wrath")))]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::table_argument;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::text_argument;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_error;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    classic_client_api,
    modern_retail_api
))]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_integer;
