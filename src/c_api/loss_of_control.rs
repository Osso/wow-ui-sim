#[cfg(test)]
pub(crate) use sim_combat::c_api::loss_of_control::push_loss_of_control_info;
#[cfg(test)]
mod tests {
    use super::push_loss_of_control_info;
    use crate::lua_api::methods::table_get_static;
    use crate::lua_api::{LossOfControlInfo, WowLuaEnv};
    use rilua::{LuaApiMut, Val};

    #[test]
    fn verified_serializer_shape_has_five_fields_and_native_types() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let saved_base = state.base;
        let saved_top = state.top;
        state.base = saved_top;
        let info = LossOfControlInfo {
            start_time: 3.0,
            duration: 5.0,
            mod_rate: 1.0,
            is_active: true,
            should_replace_normal_cooldown: false,
        };

        // Publisher VERIFIED; handler-to-publisher edge UNKNOWN (R88j.1/.2 addendum).
        assert_eq!(push_loss_of_control_info(state, &info, false).unwrap(), 1);
        let table = state.stack_get(state.top - 1);
        assert!(matches!(table, Val::Table(_)));
        assert!(matches!(
            table_get_static(state, table, "startTime"),
            Val::Num(_)
        ));
        assert!(matches!(
            table_get_static(state, table, "duration"),
            Val::Num(_)
        ));
        assert!(matches!(
            table_get_static(state, table, "modRate"),
            Val::Num(_)
        ));
        assert!(matches!(
            table_get_static(state, table, "isActive"),
            Val::Bool(_)
        ));
        assert!(matches!(
            table_get_static(state, table, "shouldReplaceNormalCooldown"),
            Val::Bool(_)
        ));

        state.top = saved_top;
        state.base = saved_base;
    }
}
