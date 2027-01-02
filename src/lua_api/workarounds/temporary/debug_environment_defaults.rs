#[cfg(feature = "client-wrath")]
pub(crate) use sim_loading::lua_api::workarounds::temporary::debug_environment_defaults::apply_bootstrap;

// Wrath has no callstack heights.
#[cfg(all(test, not(feature = "client-wrath")))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const DEBUG_ENVIRONMENT_DEFAULTS_PROBE: &str = concat!(
        "local traceDebugGettersEnabled = __TRACE_GETTERS_ENABLED__\n",
        "local retailSecretValues = __RETAIL_SECRET_VALUES__\n",
        r#"
                local function traceDebugGetters(phase, marker)
                    if not traceDebugGettersEnabled then return end
                    print("[DebugGetterProbe]", phase, "GetCallstackHeight",
                        type(_G.GetCallstackHeight), tostring(_G.GetCallstackHeight))
                    print("[DebugGetterProbe]", phase, "GetErrorCallstackHeight",
                        type(_G.GetErrorCallstackHeight), tostring(_G.GetErrorCallstackHeight))
                    print("[DebugGetterProbe]", phase, "marker", type(marker), tostring(marker))
                    print("[DebugGetterProbe]", phase, "secretwrap",
                        type(_G.secretwrap), tostring(_G.secretwrap))
                end
                traceDebugGetters("probe_start", nil)
                local marker = function() return "wrapped" end
                if type(GetButtonMetatable()) ~= "table" then return "button_metatable" end
                traceDebugGetters("after_button_metatable", marker)
                if type(GetEditBoxMetatable()) ~= "table" then return "editbox_metatable" end
                traceDebugGetters("after_editbox_metatable", marker)
                -- secretwrap converts to secret values; secretunwrap restores regular values.
                local wrapped = secretwrap(marker)
                if retailSecretValues then assert(issecretvalue(wrapped)) end
                if secretunwrap(wrapped) ~= marker then return "secretunwrap_identity" end
                if secretunwrap(wrapped)() ~= "wrapped" then return "secretwrap" end
                traceDebugGetters("after_secretwrap", marker)
                traceDebugGetters("before_callstack_height", marker)
                if GetErrorCallstackHeight() ~= nil then return "error_callstack_height" end
                if type(debugstack) ~= "function" then return "debugstack_type" end
                if not string.find(debugstack(1), "in main chunk", 1, true) then return "debugstack_value" end
                if type(debuglocals) ~= "function" then return "debuglocals_type" end
                if type(debuglocals(1)) ~= "string" then return "debuglocals_value" end
                SetErrorCallstackHeight(4)
                if GetErrorCallstackHeight() ~= 4 then return "error_callstack_set" end
                SetErrorCallstackHeight(nil)
                if GetErrorCallstackHeight() ~= nil then return "error_callstack_clear" end
                return "ok"
                "#
    );

    #[test]
    fn installs_debug_environment_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        crate::lua_api::env_init::trace_debug_getter_values(
            &mut env.lua.borrow_mut(),
            "installs_debug_environment_defaults_before_probe",
        );
        let trace_enabled = std::env::var("WOW_SIM_TRACE_DEBUG_GETTERS").as_deref() == Ok("1");
        let retail_secret_values = cfg!(feature = "retail-12-1-0");
        let probe = DEBUG_ENVIRONMENT_DEFAULTS_PROBE
            .replace(
                "__TRACE_GETTERS_ENABLED__",
                if trace_enabled { "true" } else { "false" },
            )
            .replace(
                "__RETAIL_SECRET_VALUES__",
                if retail_secret_values {
                    "true"
                } else {
                    "false"
                },
            );
        let result: String = env
            .eval(&probe)
            .expect("debug environment defaults probe should run");
        assert_eq!(result, "ok");
    }
}
