//! Temporary debug/environment globals for partial Blizzard loads.
//!
//! These helpers are compatibility defaults for Blizzard Lua that expects the
//! client debug environment to exist. They are not modeled simulator state, so
//! keep them out of the central runtime bootstrap.

use rilua::LuaApiMut;

const DEBUG_ENVIRONMENT_DEFAULTS_LUA: &str = r#"
if debug ~= nil and debug.getfenv ~= nil then
  local __wow_debug_getfenv = debug.getfenv
  local function __wow_is_frame_backed_table(obj)
    if type(obj) ~= "table" then
      return false
    end
    local mt = getmetatable(obj)
    local index = mt and mt.__index
    return type(index) == "table"
      and (
        type(index.GetObjectType) == "function"
        or type(index.IsObjectType) == "function"
        or type(index.GetName) == "function"
      )
  end

  function debug.getfenv(obj)
    if __wow_is_frame_backed_table(obj) then
      return { obj }
    end
    return __wow_debug_getfenv(obj)
  end
end
"#;

#[cfg(feature = "client-wrath")]
const DEBUGLOCALS_LUA: &str = r#"
if debuglocals == nil then
  function debuglocals(level)
    if not debug or not debug.getinfo or not debug.getlocal then
      return ""
    end
    local start = (tonumber(level) or 1) + 1
    local info = debug.getinfo(start, "fS")
    if not info then return "" end
    local parts = {}
    local i = 1
    while true do
      local name, value = debug.getlocal(start, i)
      if not name then break end
      if not name:match("^%(") then
        parts[#parts + 1] = string.format("%s = %s", name, tostring(value))
      end
      i = i + 1
    end
    return table.concat(parts, "\n")
  end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    for source in [
        DEBUG_ENVIRONMENT_DEFAULTS_LUA,
        #[cfg(feature = "client-wrath")]
        DEBUGLOCALS_LUA,
    ] {
        let defaults = lua.load_bytes(source.as_bytes(), "=(string)")?;
        lua.call_function(&defaults, &[])?;
    }
    Ok(())
}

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
