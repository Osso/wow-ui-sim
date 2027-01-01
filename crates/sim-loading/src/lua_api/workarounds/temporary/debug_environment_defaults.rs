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

pub fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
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
