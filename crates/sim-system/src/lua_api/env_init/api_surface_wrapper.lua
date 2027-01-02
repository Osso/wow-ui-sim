-- Compatibility boundary between the simulator's registration helpers and
-- the product API declarations from wowless. Declared APIs, and kept names that the
-- client registers, must be C closures. Another undeclared global or member of a `C_*` or
-- library table stays only if the keep list names it, then as a Lua closure.
-- The argument is the secure C_TooltipInfo of PTR, nil on the other clients.
local secure_tooltip_info = ...
local declared = __wow_api_declared
local namespaces = __wow_api_namespaces
local is_lua_function = __wow_api_is_lua_function
local wrap_declared_lua = __wow_wrap_declared_lua
local keeps = __wow_api_keeps
local libraries = { math = true, string = true, table = true }

local function wrap_extra_function(orig)
  return function(...)
    return orig(...)
  end
end

local function visit(prefix, tbl)
  local gated = prefix == nil or libraries[prefix] or prefix:sub(1, 2) == 'C_'
  local removed = {}
  local replacements = {}
  for k, v in pairs(tbl) do
    if type(v) == 'function' and not (type(k) == 'string' and k:sub(1, 10) == '__wow_api_') then
      local full = prefix and (prefix .. '.' .. k) or k
      local keep = keeps(full)
      if declared(full) or keep == 'native' then
        if is_lua_function(v) then
          replacements[#replacements + 1] = { k, wrap_declared_lua(v) }
        end
      elseif gated and not keep then
        removed[#removed + 1] = k
      elseif not is_lua_function(v) then
        replacements[#replacements + 1] = { k, wrap_extra_function(v) }
      end
    end
  end
  for _, replacement in ipairs(replacements) do
    tbl[replacement[1]] = replacement[2]
  end
  for _, key in ipairs(removed) do
    rawset(tbl, key, nil)
  end
  return removed
end

local function namespace_names()
  local names = {}
  for key, value in pairs(_G) do
    if type(key) == 'string' and key:sub(1, 2) == 'C_' and type(value) == 'table' then
      names[key] = 'undeclared'
    end
  end
  for _, name in ipairs(namespaces()) do
    names[name] = 'declared'
  end
  for name in pairs(libraries) do
    names[name] = 'declared'
  end
  return names
end

visit(nil, _G)
for name, kind in pairs(namespace_names()) do
  local tbl = rawget(_G, name)
  if type(tbl) == 'table' then
    local removed = visit(name, tbl)
    if name == 'C_TooltipInfo' and secure_tooltip_info then
      for _, key in ipairs(removed) do
        rawset(secure_tooltip_info, key, nil)
      end
    end
    if kind == 'undeclared' and next(tbl) == nil then
      rawset(_G, name, nil)
    end
  end
end
