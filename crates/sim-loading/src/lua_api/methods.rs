pub use sim_base::lua_api::methods::borrow_state;
pub use sim_base::lua_api::methods::borrow_state_mut;
pub use sim_base::lua_api::methods::call_function_state;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::methods::call_function_state_multi;
pub use sim_base::lua_api::methods::create_string;
pub use sim_base::lua_api::methods::create_table;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub use sim_base::lua_api::methods::create_table_with_fields;
pub use sim_base::lua_api::methods::extract_frame_id;
#[cfg(feature = "client-wrath")]
pub use sim_base::lua_api::methods::frame_id_from_stack;
pub use sim_base::lua_api::methods::frame_ref;
pub use sim_base::lua_api::methods::registry_get;
pub use sim_base::lua_api::methods::registry_set;
pub use sim_base::lua_api::methods::registry_table_or_create;
pub use sim_base::lua_api::methods::state_handle;
pub use sim_base::lua_api::methods::table_get;
pub use sim_base::lua_api::methods::table_get_static;
pub use sim_base::lua_api::methods::table_set;
pub(crate) use sim_base::lua_api::methods::table_set_num;
pub use sim_base::lua_api::methods::table_set_static;
pub use sim_base::lua_api::methods::val_to_string;
