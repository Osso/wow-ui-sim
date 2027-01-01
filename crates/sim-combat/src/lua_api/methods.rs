pub use sim_base::lua_api::methods::borrow_state;
pub use sim_base::lua_api::methods::borrow_state_mut;
pub use sim_base::lua_api::methods::call_function_state;
pub use sim_base::lua_api::methods::call_function_state_multi;
pub use sim_base::lua_api::methods::create_string;
pub use sim_base::lua_api::methods::create_string_bytes;
pub use sim_base::lua_api::methods::create_string_static;
pub use sim_base::lua_api::methods::create_table;
pub use sim_base::lua_api::methods::create_table_with_capacity;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "aura-instance-enumeration"
))]
pub use sim_base::lua_api::methods::create_table_with_fields;
pub(crate) use sim_base::lua_api::methods::ensure_not_fully_locked_down;
pub use sim_base::lua_api::methods::extract_frame_id;
#[cfg(modern_retail_api)]
pub use sim_base::lua_api::methods::frame_id_from_stack;
pub use sim_base::lua_api::methods::frame_id_from_stack_unrestricted;
pub use sim_base::lua_api::methods::frame_ref;
pub use sim_base::lua_api::methods::native_frame_id_from_val;
pub use sim_base::lua_api::methods::registry_get;
pub use sim_base::lua_api::methods::registry_set;
pub use sim_base::lua_api::methods::table_get;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::methods::table_get_static;
pub use sim_base::lua_api::methods::table_set;
pub(crate) use sim_base::lua_api::methods::table_set_num;
pub use sim_base::lua_api::methods::table_set_static;
pub use sim_base::lua_api::methods::val_to_string;
