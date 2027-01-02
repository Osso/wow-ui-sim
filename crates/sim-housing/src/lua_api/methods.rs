pub use sim_base::lua_api::methods::borrow_state;
pub use sim_base::lua_api::methods::borrow_state_mut;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub use sim_base::lua_api::methods::call_function_state;
pub use sim_base::lua_api::methods::create_string;
pub use sim_base::lua_api::methods::create_string_bytes;
pub use sim_base::lua_api::methods::create_string_static;
pub use sim_base::lua_api::methods::create_table;
pub use sim_base::lua_api::methods::create_table_with_fields;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::methods::registry_get;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::methods::registry_set;
pub use sim_base::lua_api::methods::table_get;
pub use sim_base::lua_api::methods::table_get_num;
pub use sim_base::lua_api::methods::table_get_static;
pub use sim_base::lua_api::methods::table_set;
pub(crate) use sim_base::lua_api::methods::table_set_num;
pub use sim_base::lua_api::methods::table_set_static;
pub use sim_base::lua_api::methods::val_to_string;
