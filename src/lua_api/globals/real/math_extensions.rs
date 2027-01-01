pub(crate) use sim_base::lua_api::globals::real::math_extensions::random_index;
pub use sim_system::lua_api::globals::real::math_extensions::register_all;
pub(crate) use sim_system::lua_api::globals::real::math_extensions::register_fast_random_alias;
#[cfg(all(test, modern_retail_api))]
mod tests;
