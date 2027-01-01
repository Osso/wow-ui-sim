pub use sim_base::lua_api::methods::borrow_state;
pub use sim_base::lua_api::methods::borrow_state_mut;
pub use sim_base::lua_api::methods::call_function_state;
pub use sim_base::lua_api::methods::call_function_state_multi;
pub use sim_base::lua_api::methods::create_string;
#[cfg(test)]
pub use sim_base::lua_api::methods::create_string_bytes;
pub use sim_base::lua_api::methods::create_string_static;
pub use sim_base::lua_api::methods::create_table;
pub use sim_base::lua_api::methods::extract_frame_id;
pub use sim_base::lua_api::methods::frame_id_from_stack;
pub(crate) use sim_base::lua_api::methods::frame_id_from_stack_reject_fully_locked_down;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::methods::frame_id_from_stack_unrestricted;
pub use sim_base::lua_api::methods::frame_ref;
pub use sim_base::lua_api::methods::native_frame_id_from_val;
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
pub use sim_system::lua_api::methods::borrow_lua;
pub use sim_system::lua_api::methods::call_function;
pub(crate) use sim_system::lua_api::methods::get_frame_env_for_debug;
pub use sim_system::lua_api::methods::publish_frame_ref_cache_alias;
#[cfg(test)]
mod tests {
    use super::{
        borrow_state, create_string_bytes, create_table, frame_ref, table_get, table_get_static,
        table_set, table_set_static, val_to_string,
    };
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;
    use rilua::Val;

    #[test]
    fn frame_ref_returns_same_table_for_same_widget_id() {
        let env = WowLuaEnv::new().expect("env");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let ui_parent_id = borrow_state(state)
            .expect("borrow state")
            .widgets
            .get_id_by_name("UIParent")
            .expect("UIParent");

        let first = frame_ref(state, ui_parent_id).expect("first frame ref");
        let second = frame_ref(state, ui_parent_id).expect("second frame ref");

        assert_eq!(first, second, "frame_ref should reuse cached table refs");
    }

    #[test]
    fn frame_ref_of_an_unregistered_widget_is_an_error() {
        let env = WowLuaEnv::new().expect("env");
        let mut lua = env.rilua_mut();
        assert!(frame_ref(lua.state_mut(), u64::from(u32::MAX)).is_err());
    }

    #[test]
    fn table_set_variants_store_string_keys() {
        let env = WowLuaEnv::new().expect("env");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let table = create_table(state);

        table_set(state, table, "dynamicKey", Val::Num(10.0));
        table_set_static(state, table, "staticKey", Val::Num(20.0));

        assert_eq!(table_get(state, table, "dynamicKey"), Val::Num(10.0));
        assert_eq!(table_get_static(state, table, "staticKey"), Val::Num(20.0));
    }

    #[test]
    fn table_get_variants_return_values_or_nil() {
        let env = WowLuaEnv::new().expect("env");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let table = create_table(state);

        table_set(state, table, "dynamicKey", Val::Num(30.0));
        table_set_static(state, table, "staticKey", Val::Num(40.0));

        assert_eq!(table_get(state, table, "dynamicKey"), Val::Num(30.0));
        assert_eq!(table_get_static(state, table, "staticKey"), Val::Num(40.0));
        assert_eq!(table_get(state, table, "missingKey"), Val::Nil);
        assert_eq!(table_get_static(state, Val::Nil, "staticKey"), Val::Nil);
    }

    #[test]
    fn val_to_string_validates_lua_string_bytes_before_allocating_result() {
        let env = WowLuaEnv::new().expect("env");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();

        let valid = create_string_bytes(state, b"hello");
        let invalid = create_string_bytes(state, &[0xff]);

        assert_eq!(val_to_string(state, valid).as_deref(), Some("hello"));
        assert_eq!(val_to_string(state, invalid), None);
    }
}
