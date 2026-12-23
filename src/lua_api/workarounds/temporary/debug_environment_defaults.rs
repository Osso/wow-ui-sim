//! Temporary debug/environment globals for partial Blizzard loads.
//!
//! These helpers are compatibility defaults for Blizzard Lua that expects the
//! client debug environment and widget metatable helpers to exist. They are not
//! modeled simulator state, so keep them out of the central runtime bootstrap.

use rilua::LuaApiMut;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const WIDGET_METATABLE_DEFAULTS: &str = r#"
if GetEditBoxMetatable == nil then
  function GetEditBoxMetatable()
    if CreateFrame == nil then
      return nil
    end
    local frame = CreateFrame("EditBox")
    return frame and getmetatable(frame) or nil
  end
end

if GetButtonMetatable == nil then
  function GetButtonMetatable()
    if CreateFrame == nil then
      return nil
    end
    local frame = CreateFrame("Button")
    return frame and getmetatable(frame) or nil
  end
end

"#;

const DEBUG_ENVIRONMENT_DEFAULTS_LUA: &str = r#"
local debugstack_forwarding_frames = ...

if secretwrap == nil then
  function secretwrap(fn)
    return fn
  end
end

if debugstack == nil then
  local function debugstack_source(info)
    if info and info.what == "C" then
      return "[C]"
    end
    local source = info and info.source or nil
    if type(source) ~= "string" or source == "" then
      source = info and info.short_src or "?"
    end
    if source:sub(1, 1) == "@" then
      return "[" .. source:sub(2) .. "]"
    end
    return "[" .. source .. "]"
  end

  local function debugstack_stack_source(info)
    if info and info.what == "C" then
      return "[C]"
    end
    local source = info and info.source or ""
    if source:sub(1, 1) == "@" then
      return source:sub(2)
    end
    if source:sub(1, 1) == "=" then
      local rest = source:sub(2)
      if #rest >= 60 then rest = rest:sub(1, 59) end
      return rest
    end
    local first = source:match("^[^\r\n]*") or source
    if #first > 43 then
      return '[string "' .. first:sub(1, 43) .. '..."]'
    end
    return '[string "' .. first .. '"]'
  end

  local function debugstack_valid_info(info)
    if type(info) ~= "table" or type(info.what) ~= "string" or info.what == "" then
      return nil
    end
    if info.what == "C" then
      return info
    end
    local source = info.source
    if type(source) ~= "string" or source == "" then
      return nil
    end
    return info
  end

  local function debugstack_line(info)
    local source = debugstack_source(info)
    local currentline = tonumber(info and info.currentline) or -1
    if currentline > 0 then
      source = source .. ":" .. currentline
    else
      source = source .. ":"
    end

    if info and type(info.name) == "string" and info.name ~= "" then
      return source .. ": in function '" .. info.name .. "'"
    end
    if info and info.what == "main" then
      return source .. ": in main chunk"
    end
    if info and type(info.linedefined) == "number" and info.linedefined > 0 then
      return source .. ": in function <" .. debugstack_stack_source(info) .. ":" .. info.linedefined .. ">"
    end
    return source .. " ?"
  end

  function debugstack(level, count1, count2)
    if not debug or not debug.getinfo then
      return ""
    end
    local current = (tonumber(level) or 1) + debugstack_forwarding_frames
    local ntop = tonumber(count1) or 12
    local nbase = tonumber(count2) or 10
    local startlevel = current
    local firstpart = true
    local parts = {}
    while true do
      local info = debugstack_valid_info(debug.getinfo(current + 1, "Sln"))
      if not info then break end
      current = current + 1
      if (ntop + startlevel) < current and firstpart then
        if not debugstack_valid_info(debug.getinfo(current + nbase + 1, "Sln")) then
          current = current - 1
        else
          parts[#parts + 1] = "..."
          while debugstack_valid_info(debug.getinfo(current + nbase + 1, "Sln")) do
            current = current + 1
          end
        end
        firstpart = false
      else
        parts[#parts + 1] = debugstack_line(info) .. "\n"
      end
    end
    return table.concat(parts)
  end
end

if debuglocals == nil then
  function debuglocals(level)
    if not debug or not debug.getinfo or not debug.getlocal then
      return ""
    end
    local start = (tonumber(level) or 1) + 1 + debugstack_forwarding_frames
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

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const CALL_ERROR_HANDLER_FALLBACK_LUA: &str = r#"
if CallErrorHandler == nil then
  function CallErrorHandler(message)
    if message == nil or message == "unknown" then
      return message
    end
    local handler = geterrorhandler and geterrorhandler()
    if type(handler) == "function" then
      return handler(message)
    end
    error(message)
  end
end
"#;

/// temporary: master's no-op fallback. Only Retail 12.1.5 registers the real
/// R88y `AddSourceLocationExclude`; other profiles' native behavior is UNKNOWN. Evidence: pr46-49-decomp-answers.md, sections R88y.
const SOURCE_LOCATION_EXCLUDE_FALLBACK_LUA: &str = r#"
if AddSourceLocationExclude == nil then
  function AddSourceLocationExclude()
  end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const GET_CALLSTACK_HEIGHT_DEFAULT_LUA: &str = r#"
if GetCallstackHeight == nil then
  function GetCallstackHeight() return 0 end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const ERROR_CALLSTACK_HEIGHT_DEFAULTS_LUA: &str = r#"
if GetErrorCallstackHeight == nil then
  function GetErrorCallstackHeight() return 0 end
end
if SetErrorCallstackHeight == nil then
  function SetErrorCallstackHeight() end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !crate::client_profile::is_active_retail_12_1_5()
        && crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever
    {
        lua.exec(SOURCE_LOCATION_EXCLUDE_FALLBACK_LUA)?;
    }
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(WIDGET_METATABLE_DEFAULTS)?;
    // Declared Lua debugstack and debuglocals run behind one C call frame.
    let forwarding_frames = crate::lua_api::env_init::wraps_declared_lua("debugstack");
    let defaults = lua.load_bytes(DEBUG_ENVIRONMENT_DEFAULTS_LUA.as_bytes(), "=(string)")?;
    lua.call_function(
        &defaults,
        &[rilua::Val::Num(f64::from(u8::from(forwarding_frames)))],
    )?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(CALL_ERROR_HANDLER_FALLBACK_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(GET_CALLSTACK_HEIGHT_DEFAULT_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(ERROR_CALLSTACK_HEIGHT_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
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
                if __CALLSTACK_FALLBACK__ and GetCallstackHeight() ~= 0 then return "callstack_height" end
                local errorHeight = GetErrorCallstackHeight()
                if __CALLSTACK_FALLBACK__ then
                    if errorHeight ~= 0 then return "error_callstack_height" end
                elseif errorHeight ~= nil then
                    return "error_callstack_height"
                end
                if type(debugstack) ~= "function" then return "debugstack_type" end
                if not string.find(debugstack(1), "in main chunk", 1, true) then return "debugstack_value" end
                if type(debuglocals) ~= "function" then return "debuglocals_type" end
                if type(debuglocals(1)) ~= "string" then return "debuglocals_value" end
                SetErrorCallstackHeight(4)
                if not __CALLSTACK_FALLBACK__ then
                    if GetErrorCallstackHeight() ~= 4 then return "error_callstack_set" end
                    SetErrorCallstackHeight(nil)
                    if GetErrorCallstackHeight() ~= nil then return "error_callstack_clear" end
                end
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
                "__CALLSTACK_FALLBACK__",
                // Retail/Forever use the Rust GetCallstackHeight (tests/callstack_height.rs).
                if cfg!(any(
                    feature = "client-retail",
                    feature = "client-wowforever"
                )) {
                    "false"
                } else {
                    "true"
                },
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
