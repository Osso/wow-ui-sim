-- Compatibility boundary between the simulator's registration helpers and
-- the product API declarations from wowless. Declared APIs must be C
-- closures; undeclared compatibility globals and namespace members remain
-- callable as Lua closures.
local declared = __wow_api_declared
local namespaces = __wow_api_namespaces
local wrap_declared_lua = __wow_wrap_declared_lua
local registry = debug.getregistry()
local wrapped_originals = registry.__wow_declared_lua_wrappers
if wrapped_originals == nil then
  wrapped_originals = {}
  registry.__wow_declared_lua_wrappers = wrapped_originals
end

local function is_lua_function(func)
  return (pcall(coroutine.create, func))
end

local function wrap_extra_function(orig)
  return function(...)
    return orig(...)
  end
end

local function visit(prefix, tbl)
  local replacements = {}
  for k, v in pairs(tbl) do
    if type(v) == 'function' and not (type(k) == 'string' and k:sub(1, 10) == '__wow_api_') then
      local full = prefix and (prefix .. '.' .. k) or k
      if declared(full) then
        if is_lua_function(v) then
          local wrapped = wrap_declared_lua(v)
          wrapped_originals[wrapped] = v
          replacements[#replacements + 1] = { k, wrapped }
        end
      elseif not is_lua_function(v) then
        replacements[#replacements + 1] = { k, wrap_extra_function(v) }
      end
    end
  end
  for _, replacement in ipairs(replacements) do
    tbl[replacement[1]] = replacement[2]
  end
end

visit(nil, _G)
for _, name in ipairs(namespaces()) do
  local tbl = rawget(_G, name)
  if type(tbl) == 'table' then
    visit(name, tbl)
  end
end
