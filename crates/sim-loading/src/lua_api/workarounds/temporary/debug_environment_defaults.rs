//! Temporary `debuglocals` for Wrath, and the test of the debug globals of the other clients.
#[cfg(feature = "client-wrath")]
use rilua::LuaApiMut;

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
#[cfg(feature = "client-wrath")]

pub fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    let defaults = lua.load_bytes(DEBUGLOCALS_LUA.as_bytes(), "=(string)")?;
    lua.call_function(&defaults, &[])?;
    Ok(())
}
