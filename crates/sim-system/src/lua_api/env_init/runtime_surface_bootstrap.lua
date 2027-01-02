-- Single publication-scoped exemption inventory.
-- Modern Retail-family profiles expose plain C_* tables (W4): no diagnostic
-- metatable and no publication-scoped exemption fields on them.
local classicCombat, forever, vanilla, plainNamespaces, callWithoutTaint = ...
local strictNamespaces = {}
if classicCombat then
  strictNamespaces.C_CombatText = true
  strictNamespaces.C_SpellActivationOverlay = true
end
if forever then
  strictNamespaces.C_PlayerChoice = true
  strictNamespaces.C_RecentAllies = true
  strictNamespaces.C_PlayerMentorship = true
  strictNamespaces.C_SocialUI = true
  strictNamespaces.C_Flyout = true
end
if vanilla then
  strictNamespaces.C_LootHistory = true
  strictNamespaces.C_ProductChoice = true
  strictNamespaces.C_Engraving = true
end
for name in pairs(strictNamespaces) do
  local namespace = rawget(_G, name)
  if namespace == nil then
    namespace = {}
    rawset(_G, name, namespace)
  end
  if not plainNamespaces then
    rawset(namespace, "__wow_strict_namespace", true)
  end
end

-- Scripts of the client have no `debug`; the functions below keep it.
local debug = debug

-- WoW exposes debug.iscfunction (not a stock Lua 5.1 function): true for native
-- (C) functions, false for Lua closures. Back it with debug.getinfo's "what"
-- field (what == "C" for native functions).
if debug and rawget(debug, "iscfunction") == nil and type(debug.getinfo) == "function" then
  function debug.iscfunction(fn)
    if type(fn) ~= "function" then
      return false
    end
    local info = debug.getinfo(fn, "S")
    return info ~= nil and info.what == "C"
  end
end

-- The simulator's own functions and tables are here, not in `_G`.
local registry = debug.getregistry()

local function __wow_log_nil_symbol_access(container, key)
  local loggedNilSymbols = registry["__wow_logged_nil_symbols"]
  if type(loggedNilSymbols) ~= "table" then
    loggedNilSymbols = {}
    registry["__wow_logged_nil_symbols"] = loggedNilSymbols
  end
  local cacheKey = tostring(container) .. "\001" .. tostring(key)
  if loggedNilSymbols[cacheKey] then
    return
  end
  loggedNilSymbols[cacheKey] = true

  local source
  local line
  for level = 2, 8 do
    local info = debug.getinfo(level, "Sl")
    if info ~= nil and type(info.source) == "string" and info.source:sub(1, 1) == "@" then
      if info.source:find("runtime_surface_bootstrap.lua", 1, true) == nil then
        source = info.source
        line = info.currentline
        break
      end
    end
  end

  registry["__wow_record_nil_symbol_access"](container, key, source, line)
end
registry["__wow_log_nil_symbol_access"] = __wow_log_nil_symbol_access

local __wow_namespace_names = setmetatable({}, { __mode = "k" })
local __wow_namespace_mt = {
  __index = function(t, key)
    if rawget(t, "__wow_strict_namespace") then
      return nil
    end
    local removedMap = registry["__wow_namespace_removed_keys"]
    local removed = rawget(t, "__wow_ptr_removed_keys")
      or (type(removedMap) == "table" and removedMap[t])
      or rawget(t, "__wow_removed_keys")
    if type(removed) == "table" and removed[key] then
      return nil
    end
    __wow_log_nil_symbol_access(__wow_namespace_names[t], key)
    return nil
  end,
}

local function __wow_attach_namespace_name(namespace, name)
  if type(namespace) ~= "table" then
    return namespace
  end
  if plainNamespaces then
    return namespace
  end
  if name ~= nil then
    __wow_namespace_names[namespace] = name
  end
  local mt = getmetatable(namespace)
  if mt == nil then
    setmetatable(namespace, __wow_namespace_mt)
  elseif mt.__index == nil then
    setmetatable(namespace, __wow_namespace_mt)
  end
  return namespace
end

-- Shared by explicit namespace initializers in the later workaround bootstrap.
registry["__wow_namespace"] = function(defaults)
  return __wow_attach_namespace_name(defaults or {})
end

local function __wow_restore_secure_enum(enumName, values)
  local secureenv = rawget(_G, "__secureenv")
  if type(secureenv) ~= "table" then
    return
  end

  local enum = rawget(secureenv, "Enum")
  if type(enum) ~= "table" then
    enum = {}
    rawset(secureenv, "Enum", enum)
  end

  if rawget(enum, enumName) == nil then
    rawset(enum, enumName, values)
  end
end

__wow_restore_secure_enum("BattlepayCardType", {
  SmallCard = 0,
  MediumCard = 1,
  LargeHorizontalCard = 2,
  LargeVeritcalCard = 3,
  FullCardWithBuyButton = 4,
  MediumCardWithBuyButton = 5,
  LargeHorizontalCardWithBuyButton = 6,
  LargeVeritcalCardWithBuyButton = 7,
  FullCardWithNydusLinkButton = 8,
  LargeVeritcalPageableCardWithBuyButton = 9,
})
__wow_restore_secure_enum("BattlepayProductDecorator", {
  Boost = 0,
  Expansion = 1,
  WoWToken = 2,
  VasService = 3,
})
__wow_restore_secure_enum("PurchaseEligibility", {
  Ok = 0,
  PartiallyOwned = 1,
  Owned = 2,
  ExpansionTooLow = 3,
  ExpansionTooHigh = 4,
  MissingRequiredDeliverable = 5,
})
__wow_restore_secure_enum("VasServiceType", {
  NameChange = 0,
  FactionChange = 1,
  AppearanceChange = 2,
  RaceChange = 3,
  CharacterTransfer = 4,
  FactionTransfer = 5,
  GuildNameChange = 6,
  GuildFactionChange = 7,
  GuildTransfer = 8,
  GuildFactionTransfer = 9,
})

local function __wow_seed_namespace_names()
  for key, value in pairs(_G) do
    if type(key) == "string" and key:match("^C_[A-Za-z0-9_]+$") and type(value) == "table" then
      __wow_attach_namespace_name(value, key)
    end
  end
end

local __global_mt = getmetatable(_G) or {}
local __prev_index = __global_mt.__index
local __prev_newindex = __global_mt.__newindex
local function __wow_preserve_nil_global(key)
  if type(key) ~= "string" then
    return false
  end
  return key:match("^SLASH_[A-Z0-9_]+%d+$") ~= nil
      or key:match("^EMOTE%d+_CMD%d+$") ~= nil
      or key:match("^EMOTE%d+_TOKEN$") ~= nil
end
-- The client has these values before any addon runs: creating one on first
-- read must not give it the reader's taint.
local function __wow_publish_default_global(t, key)
  local value = nil
  if type(key) == "string" and key:match("^ERR_") then
    value = key
  end
  if value ~= nil then
    callWithoutTaint(rawset, t, key, value)
  end
  return value
end
__global_mt.__index = function(t, key)
  local value = nil
  if __prev_index ~= nil then
    if type(__prev_index) == "function" then
      value = __prev_index(t, key)
    else
      value = __prev_index[key]
    end
  end
  if value ~= nil then
    return value
  end
  local absentNamespaces = registry["__wow_absent_namespaces"]
  if type(absentNamespaces) == "table" and rawget(absentNamespaces, key) then
    return nil
  end
  if __wow_preserve_nil_global(key) then
    return nil
  end

  value = __wow_publish_default_global(t, key)
  if value ~= nil then
    return value
  end
  local isNamespace = type(key) == "string" and key:sub(1, 2) == "C_"
  if isNamespace or debug.isglobalindex() then
    __wow_log_nil_symbol_access("_G", key)
  end
  return nil
end
local __wow_record_public_global_publication = rawget(_G, "__wow_record_public_global_publication")
rawset(_G, "__wow_record_public_global_publication", nil)

local function __wow_record_public_global_assignment(t, key, value)
  if t ~= _G or type(key) ~= "string" or value == nil or key:sub(1, 2) == "C_" then
    return
  end
  if type(__wow_record_public_global_publication) == "function" then
    __wow_record_public_global_publication(key)
  end
end

__global_mt.__newindex = function(t, key, value)
  local taint = debug and debug.getstacktaint and debug.getstacktaint()
  if __prev_newindex ~= nil then
    if type(__prev_newindex) == "function" then
      __prev_newindex(t, key, value)
    else
      __prev_newindex[key] = value
      if taint then
        registry["__sim_mark_slot_taint"](__prev_newindex, key, taint)
      end
    end
  else
    rawset(t, key, value)
    if taint then
      registry["__sim_mark_slot_taint"](t, key, taint)
    end
  end
  __wow_record_public_global_assignment(t, key, value)
end
setmetatable(_G, __global_mt)
__wow_seed_namespace_names()
