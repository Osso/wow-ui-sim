pub use sim_system::lua_api::globals::real::table_remove_multi::register_all;
#[cfg(all(test, not(feature = "client-wrath")))]
#[path = "table_remove_multi_tests.rs"]
mod tests;
