pub(crate) use sim_base::c_api::helpers::bad_argument;
#[cfg(any(feature = "client-mists", modern_retail_api))]
pub(crate) use sim_base::c_api::helpers::checked;
pub(crate) use sim_base::c_api::helpers::ensure_global_table;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
#[cfg(all(feature = "client-retail", test))]
pub(crate) use sim_base::c_api::helpers::ensure_namespace_pair;
pub(crate) use sim_base::c_api::helpers::ensure_secure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(crate) use sim_base::c_api::helpers::register_namespace_function_with_flags;
#[cfg(test)]
pub(crate) use sim_base::c_api::helpers::register_namespace_value_with_flags;
pub(crate) use sim_base::c_api::helpers::set_global_val;
pub(crate) use sim_system::c_api::helpers::register_unknown_namespace_function;
#[cfg(test)]
mod tests {
    #[cfg(feature = "client-retail")]
    use super::ensure_namespace_pair;
    use super::{register_namespace_function_with_flags, register_namespace_value_with_flags};
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::methods::{registry_get, table_get_static};
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, LuaResult, Val};

    const NAMESPACE_FLAGS_PROBE: &str = r#"
        local function has(parent, namespace)
            local table = rawget(parent, namespace)
            return type(table) == "table" and type(rawget(table, "probe")) == "function"
        end
        local public = rawget(_G, "flagnamespaceboth")
        local secure = rawget(__secureenv, "flagnamespaceboth")
        return {
            has(_G, "flagnamespaceordinary"), has(__secureenv, "flagnamespaceordinary"),
            has(_G, "flagnamespacesecure"), has(__secureenv, "flagnamespacesecure"),
            has(_G, "flagnamespaceboth"), has(__secureenv, "flagnamespaceboth"),
            public ~= secure,
            has(_G, "flagnamespacebothseven"), has(__secureenv, "flagnamespacebothseven"),
            has(_G, "flagnamespaceneither"), has(__secureenv, "flagnamespaceneither"),
        }
        "#;
    #[cfg(feature = "client-retail")]
    const PEER_FLAGS_PROBE: &str = r#"
        local public = rawget(_G, "existingpairedflagnamespace")
        local secure = rawget(__secureenv, "existingpairedflagnamespace")
        return {
            type(rawget(public, "ordinaryonly")) == "function",
            rawget(secure, "ordinaryonly") == nil,
            rawget(public, "secureonly") == nil,
            type(rawget(secure, "secureonly")) == "function",
        }
        "#;
    #[cfg(feature = "client-retail")]
    const C_TIMER_NATIVE_PUBLICATION_PROBE: &str = r#"
        local public = rawget(_G, "C_Timer")
        local secure = rawget(__secureenv, "C_Timer")
        local names = { "After", "NewTicker", "NewTimer" }
        for _, name in ipairs(names) do
            local ordinary = rawget(public, name)
            local protected = rawget(secure, name)
            if type(ordinary) ~= "function" or type(protected) ~= "function"
                or rawequal(ordinary, protected) then
                return false
            end
        end
        return true
        "#;
    #[cfg(feature = "client-retail")]
    const C_TIMER_FLAG3_PROBE: &str = r#"
        local public = rawget(_G, "C_Timer")
        local secure = rawget(__secureenv, "C_Timer")
        local publicAfter, secureAfter = rawget(public, "After"), rawget(secure, "After")
        local publicTicker, secureTicker = rawget(public, "NewTicker"), rawget(secure, "NewTicker")
        local publicTimer, secureTimer = rawget(public, "NewTimer"), rawget(secure, "NewTimer")
        return not rawequal(publicAfter, secureAfter),
            publicAfter() == true and secureAfter() == true,
            not rawequal(publicTicker, secureTicker),
            publicTicker() == true and secureTicker() == true,
            not rawequal(publicTimer, secureTimer),
            publicTimer() == true and secureTimer() == true
        "#;

    fn flag_probe(state: &mut LuaState) -> LuaResult<u32> {
        state.push(Val::Bool(true));
        Ok(1)
    }

    fn register_namespace_flag_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        for (namespace, flags) in [
            ("flagnamespaceordinary", 1),
            ("flagnamespacesecure", 2),
            ("flagnamespaceboth", 3),
            ("flagnamespacebothseven", 7),
            ("flagnamespaceneither", 4),
        ] {
            register_namespace_function_with_flags(
                lua.state_mut(),
                namespace,
                "probe",
                flag_probe,
                flags,
            )
            .expect("register flagged namespace member");
        }
    }

    fn namespace_flags_probe(env: &WowLuaEnv) -> Vec<bool> {
        env.eval(NAMESPACE_FLAGS_PROBE)
            .expect("namespace flag destination probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn namespace_flags_select_tables_and_members() {
        let env = WowLuaEnv::new().expect("lua env");
        register_namespace_flag_probes(&env);
        let result = namespace_flags_probe(&env);
        assert_eq!(
            result,
            vec![
                true, false, false, true, true, true, true, true, true, false, false
            ]
        );
    }

    #[cfg(not(feature = "client-retail"))]
    #[test]
    fn non_retail_namespace_flags_do_not_create_secure_namespaces() {
        let env = WowLuaEnv::new().expect("lua env");
        register_namespace_flag_probes(&env);
        let result = namespace_flags_probe(&env);
        assert_eq!(
            result,
            vec![
                true, false, false, false, true, false, true, true, false, false, false
            ]
        );
    }

    #[cfg(feature = "client-retail")]
    fn register_peer_namespace_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let _ = ensure_namespace_pair(state, "existingpairedflagnamespace")
            .expect("create paired namespace");
        register_namespace_function_with_flags(
            state,
            "existingpairedflagnamespace",
            "ordinaryonly",
            flag_probe,
            1,
        )
        .expect("register ordinary-only member");
        register_namespace_function_with_flags(
            state,
            "existingpairedflagnamespace",
            "secureonly",
            flag_probe,
            2,
        )
        .expect("register secure-only member");
    }

    #[cfg(feature = "client-retail")]
    fn peer_namespace_flags_probe(env: &WowLuaEnv) -> Vec<bool> {
        env.eval(PEER_FLAGS_PROBE)
            .expect("paired namespace flag probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn flag_destinations_do_not_mirror_into_an_existing_namespace_peer() {
        let env = WowLuaEnv::new().expect("lua env");
        register_peer_namespace_probes(&env);
        let result = peer_namespace_flags_probe(&env);
        assert_eq!(result, vec![true, true, true, true]);
    }

    #[cfg(feature = "client-retail")]
    fn register_c_timer_flag3_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        for member in ["After", "NewTicker", "NewTimer"] {
            register_namespace_function_with_flags(state, "C_Timer", member, flag_probe, 3)
                .expect("register dual-published C_Timer member");
        }
    }

    #[cfg(feature = "client-retail")]
    fn c_timer_flag3_probe(env: &WowLuaEnv) -> (bool, bool, bool, bool, bool, bool) {
        env.eval(C_TIMER_FLAG3_PROBE)
            .expect("C_Timer flag-3 handler probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_c_timer_dual_publication_constructs_distinct_rust_handlers() {
        let env = WowLuaEnv::new().expect("lua env");
        register_c_timer_flag3_probes(&env);
        let result = c_timer_flag3_probe(&env);
        assert_eq!(result, (true, true, true, true, true, true));
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_c_timer_apis_publish_to_ordinary_and_secure_environments() {
        let env = WowLuaEnv::new().expect("lua env");
        let published: bool = env
            .eval(C_TIMER_NATIVE_PUBLICATION_PROBE)
            .expect("query native C_Timer publications");
        assert!(published, "Retail C_Timer APIs must use flag-3 publication");
    }

    fn register_namespace_values_without_secure_env(lua: &mut rilua::Lua) {
        register_namespace_function_with_flags(
            lua.state_mut(),
            "secureonlywithoutenv",
            "probe",
            flag_probe,
            2,
        )
        .expect("register secure-only namespace member");
        register_namespace_function_with_flags(
            lua.state_mut(),
            "bothwithoutenv",
            "probe",
            flag_probe,
            3,
        )
        .expect("register dual namespace member");
        register_namespace_value_with_flags(
            lua.state_mut(),
            "bothwithoutenv",
            "value",
            Val::Bool(true),
            3,
        )
        .expect("register dual namespace value without secure environment");
    }

    #[test]
    fn namespace_secure_publication_requires_an_existing_secure_table() {
        let mut lua = rilua::Lua::new().expect("lua state");
        register_namespace_values_without_secure_env(&mut lua);

        assert!(matches!(
            LuaApiMut::get_global_val(&mut lua, "secureonlywithoutenv"),
            Val::Nil
        ));
        let ordinary = LuaApiMut::get_global_val(&mut lua, "bothwithoutenv");
        assert!(matches!(ordinary, Val::Table(_)));
        assert!(matches!(
            table_get_static(lua.state_mut(), ordinary, "probe"),
            Val::Function(_)
        ));
        assert_eq!(
            table_get_static(lua.state_mut(), ordinary, "value"),
            Val::Bool(true)
        );
        assert!(!matches!(
            registry_get(lua.state_mut(), "__secureenv"),
            Val::Table(_)
        ));
    }
}
