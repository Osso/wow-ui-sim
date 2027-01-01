pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::coerce_number;
#[cfg(modern_retail_api)]
pub(super) use sim_base::lua_api::globals::real::stdlib_arguments::optional_int32;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::required_text;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::text_argument;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_error;
pub(crate) use sim_base::lua_api::globals::real::stdlib_arguments::usage_integer;
