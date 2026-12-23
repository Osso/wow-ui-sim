local projectForbiddenDelegateArguments, retiredPortraitGlobal,
  callPrivateProjectionFactory, retireGlueOwnerDefaults, retireGlueStateDefaults,
  retireCreateAndInitFromMixinFallback, retireGenericFrameHelpers,
  retireFontStringMetatableFallback, retireFrameMetatableFallback = ...

local function __wow_public_global_path(path)
  local first, rest = string.match(path, "^([^.]+)%.?(.*)$")
  if first == nil then
    return nil
  end

  local value = getglobal(first)
  if rest == "" then
    return value
  end

  for segment in string.gmatch(rest, "[^%.]+") do
    if type(value) ~= "table" then
      return nil
    end
    value = rawget(value, segment)
  end
  return value
end

local function __wow_resolve_secure_mixin_methods(mixin)
  if type(mixin) ~= "table" then
    return mixin
  end

  local function methods_from(registry)
    if type(registry) ~= "table" then
      return nil
    end
    local methods = rawget(registry, mixin)
    return type(methods) == "table" and methods or nil
  end

  local secureenv = __wow_public_global_path("__secureenv")
  local secureRegistry = type(secureenv) == "table"
    and rawget(secureenv, "__secureMixinMethods")
  local publicRegistry = __wow_public_global_path("__secureMixinMethods")
  return methods_from(secureRegistry) or methods_from(publicRegistry) or mixin
end

local function __wow_xml_lookup_path(root, path)
  local value = root
  for segment in string.gmatch(path, "[^%.]+") do
    if type(value) ~= "table" then
      return nil
    end
    value = rawget(value, segment)
  end
  return value
end

function __wow_xml_lookup_local(path)
  local addonTable = __wow_public_global_path("__wow_loading_addon_table")
  return __wow_xml_lookup_path(addonTable, path)
end

function __wow_resolve_xml_mixin(path)
  local addonLocal = __wow_xml_lookup_local(path)
  if addonLocal ~= nil then
    return addonLocal
  end

  if __wow_public_global_path("__wow_loading_addon_secure_env") == true then
    local secureenv = __wow_public_global_path("__secureenv")
    local secureMixin = __wow_xml_lookup_path(secureenv, path)
    if secureMixin ~= nil then
      return secureMixin
    end
  end

  local global = __wow_public_global_path(path)
  if global ~= nil then
    return global
  end

  local secureenv = __wow_public_global_path("__secureenv")
  return __wow_xml_lookup_path(secureenv, path)
end

local __wow_registry = debug.getregistry()
local __wow_forbidden_object_tables = __wow_registry["__wow_forbidden_object_tables"]
if __wow_forbidden_object_tables == nil then
  __wow_forbidden_object_tables = setmetatable({}, { __mode = "k" })
  __wow_registry["__wow_forbidden_object_tables"] = __wow_forbidden_object_tables
end

-- view -> frame. A named view is the frame's own table in the client: writes go
-- to the frame, and issecurevariable reads the frame's tags.
local __wow_named_forbidden_views = __wow_registry["__wow_named_forbidden_views"]
if __wow_named_forbidden_views == nil then
  __wow_named_forbidden_views = setmetatable({}, { __mode = "k" })
  __wow_registry["__wow_named_forbidden_views"] = __wow_named_forbidden_views
end

-- The client's Mixin is a C function: lua_next plus rawset under the source of
-- its caller. Reading a tagged field taints this call, so the tag spreads to the
-- later fields.
if Mixin == nil then
  local rawset, pairs, select, type = rawset, pairs, select, type
  local namedViews = __wow_named_forbidden_views
  function Mixin(object, ...)
    local target = namedViews[object] or object
    for i = 1, select("#", ...) do
      local mixin = __wow_resolve_secure_mixin_methods(select(i, ...))
      if type(mixin) == "table" then
        for k in pairs(mixin) do
          rawset(target, k, mixin[k])
        end
      end
    end
    return object
  end
end

if CreateFromMixins == nil then
  function CreateFromMixins(...)
    return Mixin({}, ...)
  end
end

if CreateAndInitFromMixin == nil and not retireCreateAndInitFromMixinFallback then
  function CreateAndInitFromMixin(mixin, ...)
    local object = CreateFromMixins(mixin)
    if object.Init then
      object:Init(...)
    end
    return object
  end
end

local function __wow_frame_fields(object)
  local ok, env = pcall(debug.getfenv, object)
  if ok and type(env) == "table" and type(env[1]) == "table" then
    return env[1]
  end
  if type(object) == "table" then
    return object
  end
  return nil
end

local function __wow_rawget_object(object, key)
  local fields = __wow_frame_fields(object)
  if type(fields) == "table" then
    return rawget(fields, key)
  end
  return nil
end

local function __wow_public_set(object, key, value)
  object[key] = value
end

local __wow_debug_getmetatable = debug and debug.getmetatable
local __wow_native_method_wrappers = setmetatable({}, { __mode = "k" })
local __wow_native_method_indexes = setmetatable({}, { __mode = "k" })

local function __wow_native_method_index(object)
  local index = __wow_native_method_indexes[object]
  if type(index) == "table" then
    return index
  end
  local mt = __wow_debug_getmetatable and __wow_debug_getmetatable(object)
  if type(mt) ~= "table" then
    return nil
  end
  index = rawget(mt, "__index")
  if type(index) ~= "table" then
    return nil
  end
  __wow_native_method_indexes[object] = index
  return index
end

local function __wow_is_native_method(publicObject, method, key)
  if __wow_native_method_wrappers[method] then
    return true
  end
  local index = __wow_native_method_index(publicObject)
  if index == nil then
    return false
  end
  return rawequal(method, rawget(index, key))
end

local function bindForbiddenViewMethod(publicObject, method, key)
  if __wow_is_native_method(publicObject, method, key) then
    local wrapper = function(receiver, ...)
      return method(receiver or publicObject, ...)
    end
    __wow_native_method_wrappers[wrapper] = true
    return wrapper
  end
  return function(_, ...)
    return method(publicObject, ...)
  end
end

local function createForbiddenObjectTable(object)
  return setmetatable({ [0] = rawget(object, 0), __wowPublicObject = object }, {
    __index = function(_, key)
      local method = rawget(object, key)
      if method == nil then
        method = object[key]
      end
      if type(method) ~= "function" then
        return nil
      end
      return callPrivateProjectionFactory(bindForbiddenViewMethod, object, method, key)
    end,
  })
end

local readStackTaint = debug.getstacktaint

local function namedForbiddenFrameMetatable(object, normal_index)
  local wrappers = {}
  return {
    __metatable = "Forbidden",
    __index = function(_, key)
      local value = rawget(object, key)
      if value ~= nil or type(normal_index) ~= "table" then
        return value
      end
      local method = rawget(normal_index, key)
      if type(method) ~= "function" then
        return method
      end
      local wrapper = wrappers[key]
      if wrapper == nil then
        wrapper = callPrivateProjectionFactory(bindForbiddenViewMethod, object, method, key)
        wrappers[key] = wrapper
      end
      return wrapper
    end,
    __newindex = object,
  }
end

local function createNamedForbiddenView(object, normal_index)
  local view = { [0] = rawget(object, 0), __wowPublicObject = object }
  __wow_named_forbidden_views[view] = object
  return setmetatable(view, namedForbiddenFrameMetatable(object, normal_index))
end

local function makeForbiddenFrameView(object)
  local cached = __wow_forbidden_object_tables[object]
  if cached then
    return cached
  end
  local normal_mt = getmetatable(object)
  if type(normal_mt) ~= "table" then
    return object
  end
  local normal_index = rawget(normal_mt, "__index")
  if type(normal_index) == "table" then __wow_native_method_indexes[object] = normal_index end
  -- The XML loader publishes the view under the addon's source. Its metamethods
  -- must not carry that source: a write through them takes the writer's taint.
  local view = callPrivateProjectionFactory(createNamedForbiddenView, object, normal_index)
  __wow_forbidden_object_tables[object] = view
  return view
end

__wow_registry["__wow_forbidden_frame_proxy"] = makeForbiddenFrameView

local function __wow_public_object(value)
  if type(value) ~= "table" then
    return value
  end
  local public = rawget(value, "__wowPublicObject")
  if type(public) ~= "table" or __wow_forbidden_object_tables[public] ~= value then
    return value
  end
  return public
end

local function __wow_project_inbound_results(project, ...)
  local count = select("#", ...)
  local results = { ... }
  if project then
    for index = 1, count do
      results[index] = __wow_public_object(results[index])
    end
  end
  return unpack(results, 1, count)
end

-- Keep an internal closure because R88y flag 6 publishes the global secure-only. Evidence: pr46-49-decomp-answers.md, sections R88y.
local function getForbiddenObjectTable(object)
  local public = type(object) == "table" and rawget(object, "__wowPublicObject")
  if public and __wow_forbidden_object_tables[public] == object then
    return object
  end
  if __wow_frame_fields(object) == nil then
    return object
  end
  local forbidden = __wow_forbidden_object_tables[object]
  if forbidden == nil then
    forbidden = callPrivateProjectionFactory(createForbiddenObjectTable, object)
    __wow_forbidden_object_tables[object] = forbidden
  end
  return forbidden
end
GetForbiddenObjectTable = getForbiddenObjectTable

local function __wow_xml_object_partition(object, partition)
  if partition == "forbidden" or partition == "secure" then
    return getForbiddenObjectTable(object)
  end
  return object
end

local function __wow_xml_object_uses_forbidden_table(object)
  return __wow_rawget_object(object, "__wowUseForbiddenObjectTable") == true
    or rawget(_G, "__wowLoadingUseForbiddenObjectTable") == true
end

function __wow_xml_set_key_value(object, key, value)
  if __wow_xml_object_uses_forbidden_table(object) then
    rawset(getForbiddenObjectTable(object), key, value)
  else
    __wow_public_set(object, key, value)
    -- The client's loader stores the value under the source of the load.
    local source = readStackTaint()
    if source then
      __sim_mark_slot_taint(object, key, source)
    end
  end
end

local function __wow_resolve_forbidden_xml_method(object, methodName)
  if object == nil or not __wow_xml_object_uses_forbidden_table(object) then
    return nil, nil
  end

  local forbidden = getForbiddenObjectTable(object)
  local method = rawget(forbidden, methodName)
  if type(method) == "function" then
    return method, forbidden
  end

  return nil, nil
end

function __wow_bind_xml_method(object, methodName)
  local bound = object and object[methodName]
  if type(bound) == "function" then
    return bound
  end

  local forbiddenBound, forbidden = __wow_resolve_forbidden_xml_method(object, methodName)
  if forbiddenBound ~= nil then
    return function(_self, ...)
      return forbiddenBound(forbidden, ...)
    end
  end

  return function(self, ...)
    local current = self and self[methodName]
    if type(current) == "function" then
      return current(self, ...)
    end

    local forbiddenCurrent, currentForbidden = __wow_resolve_forbidden_xml_method(self, methodName)
    if forbiddenCurrent ~= nil then
      return forbiddenCurrent(currentForbidden, ...)
    end
  end
end

local function __wow_xml_mixin_target_partition(object, targetPartition)
  if targetPartition ~= nil and targetPartition ~= "" then
    return targetPartition
  end
  if __wow_xml_object_uses_forbidden_table(object) then
    return "forbidden"
  end
  return "public"
end

local function __wow_xml_mixin_applied_value(object, targetName, inboundName, wrapInbound, secureDelegates, projectArguments, value)
  if type(value) ~= "function" then
    return value
  end
  if not wrapInbound and secureDelegates ~= true then
    return value
  end
  local fn = value
  return function(_self, ...)
    local delegateSelf = wrapInbound and __wow_xml_object_partition(object, inboundName) or object
    local projectResults = wrapInbound and targetName == "public"
    if projectArguments then
      return __wow_project_inbound_results(projectResults, callPrivateProjectionFactory(fn, delegateSelf, projectForbiddenDelegateArguments(...)))
    end
    return __wow_project_inbound_results(projectResults, fn(delegateSelf, ...))
  end
end

function __wow_apply_xml_mixin(object, mixin, targetPartition, inboundPartition, secureDelegates)
  if type(mixin) ~= "table" then
    return object
  end

  local targetName = __wow_xml_mixin_target_partition(object, targetPartition)
  local target = __wow_xml_object_partition(object, targetName)
  local inboundName = inboundPartition
  local wrapInbound = inboundName ~= nil and inboundName ~= ""
  local projectArguments = projectForbiddenDelegateArguments
    and secureDelegates == true and inboundName == "forbidden"

  local methods = __wow_resolve_secure_mixin_methods(mixin)
  for key in pairs(methods) do
    -- As in the native Mixin: a tagged source field spreads its tag.
    local applied = __wow_xml_mixin_applied_value(object, targetName, inboundName, wrapInbound, secureDelegates, projectArguments, methods[key])
    rawset(target, key, applied)
  end
  return object
end

-- Blizzard assigns the whole `SOUNDKIT` table from each profile's pinned
-- `Blizzard_SharedXML/<flavor>/SoundKitConstants.lua`
-- (`Blizzard_SharedXML.toc:157` `[Family]\SoundKitConstants.lua`,
-- `Blizzard_SharedXML_Mists.toc:45` `Wrath\SoundKitConstants.lua`,
-- `Blizzard_SharedXML_Vanilla.toc:44` `Vanilla\SoundKitConstants.lua`).
-- This table must nevertheless exist before that load: `__secureenv` is a
-- snapshot of `_G` taken during env init, so secure-environment addons never see
-- the Blizzard table. The always-loaded CatalogShop addons are
-- `## UseSecureEnvironment: 1` (e.g.
-- `Blizzard_CatalogShopRefundFlow_Elements.lua:25`
-- `PlaySound(SOUNDKIT.CATALOG_SHOP_SELECT_GENERIC_UI_BUTTON)`) and resolve
-- `SOUNDKIT` through secureenv. Every id below equals the pinned table
-- (`Blizzard_SharedXML/Mainline/SoundKitConstants.lua`); retire this block when
-- secureenv tracks `_G` after Blizzard UI load.
SOUNDKIT = SOUNDKIT or {}
if SOUNDKIT.CATALOG_SHOP_SELECT_NAV_MENU == nil then
  SOUNDKIT.CATALOG_SHOP_SELECT_NAV_MENU = 303824
end
if SOUNDKIT.CATALOG_SHOP_SELECT_GENERIC_UI_BUTTON == nil then
  SOUNDKIT.CATALOG_SHOP_SELECT_GENERIC_UI_BUTTON = 303826
end
if SOUNDKIT.CATALOG_SHOP_OPEN_LOADING_SCREEN == nil then
  SOUNDKIT.CATALOG_SHOP_OPEN_LOADING_SCREEN = 303820
end
if SOUNDKIT.CATALOG_SHOP_LOADING_SCREEN_LOOP == nil then
  SOUNDKIT.CATALOG_SHOP_LOADING_SCREEN_LOOP = 303821
end
if SOUNDKIT.CATALOG_SHOP_OPEN_SHOP_AFTER_LOAD == nil then
  SOUNDKIT.CATALOG_SHOP_OPEN_SHOP_AFTER_LOAD = 303822
end
if SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_START == nil then
  SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_START = 306261
end
if SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_LOOP == nil then
  SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_LOOP = 303827
end
if SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_END == nil then
  SOUNDKIT.CATALOG_SHOP_GOLD_SHIMMER_END = 306262
end
-- Played by ModelSceneControlFrame, AlliedRaces banner clicks, and the
-- character-select rotation button. Canonical id from
-- Blizzard_SharedXML/Mainline/SoundKitConstants.lua:51.
if SOUNDKIT.IG_INVENTORY_ROTATE_CHARACTER == nil then
  SOUNDKIT.IG_INVENTORY_ROTATE_CHARACTER = 861
end

if not retiredPortraitGlobal and SetPortraitToTexture == nil then
  function SetPortraitToTexture(texture, texturePath)
    if type(texture) ~= "table" or type(texture.SetTexture) ~= "function" then
      return
    end

    texture:SetTexture(texturePath)

    if texture.__wowPortraitMask ~= nil then
      return
    end

    local parent = type(texture.GetParent) == "function" and texture:GetParent() or nil
    if type(parent) ~= "table" or type(parent.CreateMaskTexture) ~= "function" then
      return
    end

    local mask = parent:CreateMaskTexture(nil, "BACKGROUND")
    if type(mask) ~= "table" or type(texture.AddMaskTexture) ~= "function" then
      return
    end

    if type(mask.SetAllPoints) == "function" then
      mask:SetAllPoints(texture)
    end
    if type(mask.SetTexture) == "function" then
      mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
    end

    texture:AddMaskTexture(mask)
    texture.__wowPortraitMask = mask
  end
end

if mapvalues == nil then
  function mapvalues(...)
    local count = select("#", ...)
    local fn = ...
    if type(fn) ~= "function" then
      local got = count == 0 and "no value" or type(fn)
      error("bad argument #1 to '?' (function expected, got " .. got .. ")", 0)
    end
    if count <= 1 then
      return
    end

    local values = {}
    for index = 2, count do
      values[index - 1] = fn((select(index, ...)))
    end

    return unpack(values, 1, count - 1)
  end
end

if UI_LOCALE == nil then
  if type(GetLocale) == "function" then
    UI_LOCALE = GetLocale()
  else
    UI_LOCALE = "enUS"
  end
end

function __wow_pack_results(...)
  return { n = select("#", ...), ... }
end

if SetupLocalization == nil then
  local localizeFramesCallbacks = {}

  local function call_localization_function(l10nTable, key)
    if type(l10nTable) ~= "table" then
      return
    end
    local localeTable = l10nTable[UI_LOCALE]
    if type(localeTable) ~= "table" then
      return
    end
    local localizeFn = localeTable[key]
    if type(localizeFn) == "function" then
      localizeFn()
    end
  end

  function LocalizeFrames()
    local callbacks = localizeFramesCallbacks
    localizeFramesCallbacks = {}
    for index = 1, #callbacks do
      local ok = pcall(callbacks[index])
      local _ = ok
    end
  end

  function SetupLocalization(l10nTable)
    call_localization_function(l10nTable, "localize")
    table.insert(localizeFramesCallbacks, function()
      call_localization_function(l10nTable, "localizeFrames")
    end)
  end
end

if FrameUtil == nil then
  FrameUtil = {}

  function FrameUtil.RegisterFrameForEvents(frame, events)
    if type(frame) ~= "table" or type(events) ~= "table" then
      return
    end
    for index = 1, #events do
      if type(frame.RegisterEvent) == "function" then
        frame:RegisterEvent(events[index])
      end
    end
  end

  function FrameUtil.UnregisterFrameForEvents(frame, events)
    if type(frame) ~= "table" or type(events) ~= "table" then
      return
    end
    for index = 1, #events do
      if type(frame.UnregisterEvent) == "function" then
        frame:UnregisterEvent(events[index])
      end
    end
  end

  function FrameUtil.RegisterFrameForUnitEvents(frame, events, ...)
    if type(frame) ~= "table" or type(events) ~= "table" then
      return
    end
    for index = 1, #events do
      if type(frame.RegisterUnitEvent) == "function" then
        frame:RegisterUnitEvent(events[index], ...)
      end
    end
  end

  function FrameUtil.GetRootParent(frame)
    if type(frame) ~= "table" or type(frame.GetParent) ~= "function" then
      return nil
    end

    local parent = frame:GetParent()
    while parent do
      if type(parent.GetParent) ~= "function" then
        break
      end
      local nextParent = parent:GetParent()
      if not nextParent then
        break
      end
      parent = nextParent
    end
    return parent
  end

  function FrameUtil.SetParentMaintainRenderLayering(frame, parent)
    if type(frame) ~= "table" or parent == nil then
      return
    end

    local origStrata = type(frame.GetFrameStrata) == "function" and frame:GetFrameStrata() or nil
    local origFrameLevel = type(frame.GetFrameLevel) == "function" and frame:GetFrameLevel() or nil

    if type(frame.SetParent) == "function" then
      frame:SetParent(parent)
    end
    if origStrata ~= nil and type(frame.SetFrameStrata) == "function" then
      frame:SetFrameStrata(origStrata)
    end
    if origFrameLevel ~= nil and type(frame.SetFrameLevel) == "function" then
      frame:SetFrameLevel(origFrameLevel)
    end
  end

  function FrameUtil.UpdateScaleForFit(frame, extraWidth, extraHeight)
    extraWidth = extraWidth or 0
    extraHeight = extraHeight or 0
    FrameUtil.UpdateScaleForFitSpecific(
      frame,
      frame:GetWidth() + extraWidth,
      frame:GetHeight() + extraHeight
    )
  end

  function FrameUtil.UpdateScaleForFitSpecific(frame, specificWidth, specificHeight)
    if type(frame) ~= "table"
      or type(frame.SetScale) ~= "function"
      or type(frame.GetWidth) ~= "function"
      or type(frame.GetHeight) ~= "function"
      or type(GetAppropriateTopLevelParent) ~= "function"
    then
      return
    end

    frame:SetScale(1)

    local topLevelParent = GetAppropriateTopLevelParent()
    if type(topLevelParent) ~= "table"
      or type(topLevelParent.GetWidth) ~= "function"
      or type(topLevelParent.GetHeight) ~= "function"
    then
      return
    end

    local horizRatio = topLevelParent:GetWidth() / (specificWidth or frame:GetWidth())
    local vertRatio = topLevelParent:GetHeight() / (specificHeight or frame:GetHeight())

    if horizRatio < 1 or vertRatio < 1 then
      frame:SetScale(math.min(horizRatio, vertRatio))
    end
  end

  function FrameUtil.UpdateTopLevelParent(frame)
    if type(frame) ~= "table"
      or type(frame.GetParent) ~= "function"
      or type(GetAppropriateTopLevelParent) ~= "function"
    then
      return
    end

    local oldParent = frame:GetParent()
    local newParent = GetAppropriateTopLevelParent(oldParent)
    if oldParent ~= newParent then
      FrameUtil.SetParentMaintainRenderLayering(frame, newParent)
    end
  end

  function FrameUtil.RegisterForTopLevelParentChanged(frame)
    if type(EventRegistry) ~= "table" or type(EventRegistry.RegisterCallback) ~= "function" then
      return
    end
    EventRegistry:RegisterCallback("UI.AlternateTopLevelParentChanged", function()
      FrameUtil.UpdateTopLevelParent(frame)
    end, frame)
  end
end

if EventUtil == nil then
  local eventUtilState = {
    allEventsWatchers = {},
    onceWatchers = {},
    registeredEvents = {},
    seenEvents = {},
    variablesLoadedCallbacks = {},
    variablesLoadedTriggered = false,
  }

  local dispatcher = nil

  local function ensure_dispatcher()
    if dispatcher == nil and type(CreateFrame) == "function" then
      dispatcher = CreateFrame("Frame")
      dispatcher:SetScript("OnEvent", function(_, event, ...)
        eventUtilState.seenEvents[event] = true

        if event == "VARIABLES_LOADED" and not eventUtilState.variablesLoadedTriggered then
          eventUtilState.variablesLoadedTriggered = true
          if type(UIParent) == "table" then
            UIParent.variablesLoaded = true
          end
          local callbacks = eventUtilState.variablesLoadedCallbacks
          eventUtilState.variablesLoadedCallbacks = {}
          for i = 1, #callbacks do
            local callback = callbacks[i]
            if type(callback) == "function" then
              callback()
            end
          end
        end

        for index = #eventUtilState.onceWatchers, 1, -1 do
          local watcher = eventUtilState.onceWatchers[index]
          if watcher.event == event then
            local matches = true
            for requiredIndex = 1, watcher.requiredArgs.n do
              if select(requiredIndex, ...) ~= watcher.requiredArgs[requiredIndex] then
                matches = false
                break
              end
            end
            if matches then
              watcher.handle.registered = false
              table.remove(eventUtilState.onceWatchers, index)
              if type(watcher.callback) == "function" then
                watcher.callback(...)
              end
            end
          end
        end

        for index = #eventUtilState.allEventsWatchers, 1, -1 do
          local watcher = eventUtilState.allEventsWatchers[index]
          local haveAllEvents = true
          for eventIndex = 1, #watcher.events do
            if not eventUtilState.seenEvents[watcher.events[eventIndex]] then
              haveAllEvents = false
              break
            end
          end
          if haveAllEvents then
            table.remove(eventUtilState.allEventsWatchers, index)
            if type(watcher.callback) == "function" then
              watcher.callback()
            end
          end
        end
      end)
    end

    return dispatcher
  end

  local function ensure_event_registration(event)
    local frame = ensure_dispatcher()
    if frame == nil or eventUtilState.registeredEvents[event] then
      return
    end
    eventUtilState.registeredEvents[event] = true
    frame:RegisterEvent(event)
  end

  local function all_events_seen(events)
    for index = 1, #events do
      if not eventUtilState.seenEvents[events[index]] then
        return false
      end
    end
    return true
  end

  local function remove_once_watcher(handle)
    for index = #eventUtilState.onceWatchers, 1, -1 do
      if eventUtilState.onceWatchers[index].handle == handle then
        table.remove(eventUtilState.onceWatchers, index)
        break
      end
    end
  end

  EventUtil = {}

  function EventUtil.ContinueAfterAllEvents(callback, ...)
    local events = {}
    for index = 1, select("#", ...) do
      local event = select(index, ...)
      events[index] = event
      ensure_event_registration(event)
    end

    if all_events_seen(events) then
      if type(callback) == "function" then
        callback()
      end
      return
    end

    table.insert(eventUtilState.allEventsWatchers, {
      callback = callback,
      events = events,
    })
  end

  function EventUtil.AreVariablesLoaded()
    return eventUtilState.variablesLoadedTriggered
      or GlueParent
      or (type(UIParent) == "table" and UIParent.variablesLoaded)
  end

  function EventUtil.ContinueOnVariablesLoaded(callback)
    if EventUtil.AreVariablesLoaded() then
      if type(callback) == "function" then
        callback()
      end
      return
    end

    ensure_event_registration("VARIABLES_LOADED")
    table.insert(eventUtilState.variablesLoadedCallbacks, callback)
  end

  function EventUtil.TriggerOnVariablesLoaded()
    local frame = ensure_dispatcher()
    if frame ~= nil then
      frame:GetScript("OnEvent")(frame, "VARIABLES_LOADED")
    end
  end

  function EventUtil.ContinueOnAddOnLoaded(addOnName, callback)
    local isLoadedOrLoading, isLoaded = C_AddOns.IsAddOnLoaded(addOnName)
    if isLoaded then
      if type(callback) == "function" then
        callback()
      end
      return
    end

    EventUtil.RegisterOnceFrameEventAndCallback("ADDON_LOADED", callback, addOnName)
  end

  function EventUtil.ContinueOnPlayerLogin(callback)
    if IsLoggedIn() then
      if type(callback) == "function" then
        callback()
      end
      return
    end

    EventUtil.RegisterOnceFrameEventAndCallback("PLAYER_LOGIN", callback)
  end

  function EventUtil.RegisterOnceFrameEventAndCallback(frameEvent, callback, ...)
    ensure_event_registration(frameEvent)

    local handle = { registered = true }
    function handle:Unregister()
      if not self.registered then
        return
      end
      self.registered = false
      remove_once_watcher(self)
    end

    table.insert(eventUtilState.onceWatchers, {
      callback = callback,
      event = frameEvent,
      handle = handle,
      requiredArgs = __wow_pack_results(...),
    })

    return handle
  end

  CallbackHandleContainerMixin = CallbackHandleContainerMixin or {}

  function CallbackHandleContainerMixin:Init()
    self.handles = {}
  end

  function CallbackHandleContainerMixin:RegisterCallback(cbr, event, callback, owner)
    self:AddHandle(cbr:RegisterCallbackWithHandle(event, callback, owner))
  end

  function CallbackHandleContainerMixin:AddHandle(handle)
    table.insert(self.handles, handle)
  end

  function CallbackHandleContainerMixin:Unregister()
    for index = 1, #self.handles do
      local handle = self.handles[index]
      if handle and type(handle.Unregister) == "function" then
        handle:Unregister()
      end
    end
    self.handles = {}
  end

  function CallbackHandleContainerMixin:IsEmpty()
    return #self.handles == 0
  end

  function EventUtil.CreateCallbackHandleContainer()
    local cbrHandles = CreateFromMixins(CallbackHandleContainerMixin)
    cbrHandles:Init()
    return cbrHandles
  end
end

table = table or {}

if unpack == nil then
  function unpack(list, first, last)
    if type(list) ~= "table" then
      return nil
    end
    first = first or 1
    last = last or #list
    if first > last then
      return
    end
    return list[first], unpack(list, first + 1, last)
  end
end

if table.unpack == nil then
  table.unpack = unpack
end

format = format or string.format

SlashCmdList = SlashCmdList or {}

if table.wipe == nil then
  function table.wipe(tbl)
    if type(tbl) ~= "table" then
      return tbl
    end
    for key in pairs(tbl) do
      tbl[key] = nil
    end
    return tbl
  end
end

tWipe = tWipe or table.wipe

__wow_hooksecurefunc_registry = __wow_hooksecurefunc_registry or {}
__wow_hooksecurefunc_wrapper_ids = __wow_hooksecurefunc_wrapper_ids or {}

-- Retail securecallfunction preserves caller taint for secret-value flows.
local callSecureHookFactory = securecall
local function installSecureHookWrapper(object, key, hookId)
  local function wrapper(...)
    local entry = __wow_hooksecurefunc_registry[hookId]
    local function packResults(...)
      return { n = select("#", ...), ... }
    end
    local function unpackResults(list, first, last)
      first = first or 1
      last = last or list.n or #list
      if first > last then
        return
      end
      return list[first], unpackResults(list, first + 1, last)
    end
    local results = packResults(entry.original(...))
    for _, registeredCallback in ipairs(entry.callbacks) do
      if type(registeredCallback) == "function" then
        pcall(registeredCallback, ...)
      end
    end
    return unpackResults(results, 1, results.n)
  end
  __wow_hooksecurefunc_wrapper_ids[wrapper] = hookId
  -- A hook keeps the tag of the key that it replaces; this store is secure and
  -- would clear it. A named view stores into its frame, which holds the tags.
  local target = __wow_named_forbidden_views[object] or object
  local secure, source = issecurevariable(target, key)
  target[key] = wrapper
  if not secure then
    __sim_mark_slot_taint(target, key, source)
  end
end

function hooksecurefunc(target, methodName, hook)
  local object = target
  local key = methodName
  local callback = hook

  if type(target) == "string" and type(methodName) == "function" and hook == nil then
    object = _G
    key = target
    callback = methodName
  end

  if type(object) ~= "table" or type(key) ~= "string" or type(callback) ~= "function" then
    return
  end

  if object == C_AddOns and key == "LoadAddOn" then
    return
  end

  local original = object[key]
  if type(original) ~= "function" then
    return
  end

  local existingId = __wow_hooksecurefunc_wrapper_ids[original]
  local existingEntry = existingId and __wow_hooksecurefunc_registry[existingId]
  -- Inherited/copied wrappers are callees, not this target's registration.
  local sameBinding = existingEntry and rawequal(existingEntry.target[1], object) and existingEntry.key == key
  if sameBinding then
    table.insert(existingEntry.callbacks, callback)
    return
  end

  local hookId = #__wow_hooksecurefunc_registry + 1
  __wow_hooksecurefunc_registry[hookId] = {
    -- Registration metadata must not keep an otherwise dead target alive.
    target = setmetatable({ object }, { __mode = "v" }),
    key = key,
    original = original,
    callbacks = { callback },
  }

  callSecureHookFactory(installSecureHookWrapper, object, key, hookId)
end

if getn == nil then
  function getn(tbl)
    if type(tbl) ~= "table" then
      return nil
    end
    return #tbl
  end
end

if table.getn == nil then
  table.getn = getn
end

local function __wow_escape_trim_chars(chars)
  return tostring(chars):gsub("([%^%$%(%)%%%.%[%]%*%+%-%?])", "%%%1")
end

strtrim = strtrim or (string and string.trim)
if strtrim == nil then
  function strtrim(value, chars)
    value = tostring(value or "")
    if chars == nil then
      return (value:gsub("^[ \r\n\t]+", ""):gsub("[ \r\n\t]+$", ""))
    end

    local escapedChars = __wow_escape_trim_chars(chars)
    return (value:gsub("^[" .. escapedChars .. "]+", ""):gsub("[" .. escapedChars .. "]+$", ""))
  end
end

if string ~= nil and string.trim == nil then
  string.trim = strtrim
end

if Clamp == nil then
  function Clamp(value, min, max)
    if value > max then
      return max
    elseif value < min then
      return min
    end
    return value
  end
end

if Saturate == nil then
  function Saturate(value)
    return Clamp(value, 0.0, 1.0)
  end
end

if CooldownFrame_Set == nil then
  function CooldownFrame_Set(self, start, duration, enable, forceShowDrawEdge, modRate)
    if enable and enable ~= 0 and start > 0 and duration > 0 then
      self:SetDrawEdge(forceShowDrawEdge)
      self:SetCooldown(start, duration, modRate)
    else
      CooldownFrame_Clear(self)
    end
  end
end

if CooldownFrame_Clear == nil then
  function CooldownFrame_Clear(self)
    self:Clear()
    self:SetCooldown(0, 0)
  end
end

if CooldownFrame_SetDisplayAsPercentage == nil then
  function CooldownFrame_SetDisplayAsPercentage(self, percentage)
    local seconds = 100
    self:Pause()
    self:SetCooldown(GetTime() - (seconds * Saturate(percentage)), seconds)
  end
end

if FadingFrame_SetFadeInTime == nil then
  function FadingFrame_SetFadeInTime(fadingFrame, time)
    fadingFrame.fadeInTime = time
  end
end

if FadingFrame_SetHoldTime == nil then
  function FadingFrame_SetHoldTime(fadingFrame, time)
    fadingFrame.holdTime = time
  end
end

if FadingFrame_SetFadeOutTime == nil then
  function FadingFrame_SetFadeOutTime(fadingFrame, time)
    fadingFrame.fadeOutTime = time
  end
end

if FadingFrame_OnLoad == nil then
  function FadingFrame_OnLoad(fadingFrame)
    assert(fadingFrame)
    fadingFrame.fadeInTime = 0
    fadingFrame.holdTime = 0
    fadingFrame.fadeOutTime = 0
    fadingFrame:Hide()
  end
end

if FadingFrame_Show == nil then
  function FadingFrame_Show(fadingFrame)
    assert(fadingFrame)
    fadingFrame.startTime = GetTime()
    fadingFrame:Show()
  end
end

if FadingFrame_OnUpdate == nil then
  function FadingFrame_OnUpdate(fadingFrame)
    assert(fadingFrame)
    local elapsed = GetTime() - fadingFrame.startTime
    local fadeInTime = fadingFrame.fadeInTime
    if elapsed < fadeInTime then
      fadingFrame:SetAlpha(elapsed / fadeInTime)
      return
    end

    local holdTime = fadingFrame.holdTime
    if elapsed < (fadeInTime + holdTime) then
      fadingFrame:SetAlpha(1.0)
      return
    end

    local fadeOutTime = fadingFrame.fadeOutTime
    if elapsed < (fadeInTime + holdTime + fadeOutTime) then
      fadingFrame:SetAlpha(1.0 - ((elapsed - holdTime - fadeInTime) / fadeOutTime))
      return
    end

    fadingFrame:Hide()
  end
end

if FadingFrame_GetRemainingTime == nil then
  function FadingFrame_GetRemainingTime(fadingFrame)
    local elapsed = GetTime() - fadingFrame.startTime
    return fadingFrame.holdTime + fadingFrame.fadeInTime + fadingFrame.fadeOutTime - elapsed
  end
end

if FadingFrame_CopyTimes == nil then
  function FadingFrame_CopyTimes(src, dest)
    dest.fadeInTime = src.fadeInTime
    dest.holdTime = src.holdTime
    dest.fadeOutTime = src.fadeOutTime
    dest.startTime = src.startTime
  end
end

local function __wow_deep_copy_table(source, seen)
  if type(source) ~= "table" then
    return source
  end
  seen = seen or {}
  if seen[source] ~= nil then
    return seen[source]
  end
  local copy = {}
  seen[source] = copy
  for key, value in pairs(source) do
    copy[__wow_deep_copy_table(key, seen)] = __wow_deep_copy_table(value, seen)
  end
  local mt = getmetatable(source)
  if mt ~= nil then
    setmetatable(copy, __wow_deep_copy_table(mt, seen))
  end
  return copy
end

local function __wow_shallow_copy_table(source)
  if type(source) ~= "table" then
    return source
  end
  local copy = {}
  for key, value in pairs(source) do
    copy[key] = value
  end
  local mt = getmetatable(source)
  if mt ~= nil then
    setmetatable(copy, mt)
  end
  return copy
end

if CopyTable == nil then
  function CopyTable(source, shallow)
    if shallow then
      return __wow_shallow_copy_table(source)
    end
    return __wow_deep_copy_table(source)
  end
end

if GetFrameMetatable == nil and not retireFrameMetatableFallback then
  function GetFrameMetatable(frame)
    if frame == nil then
      if CreateFrame == nil then
        return nil
      end
      frame = CreateFrame("Frame")
    end
    return frame and getmetatable(frame) or nil
  end
end

if GetFontStringMetatable == nil and not retireFontStringMetatableFallback then
  function GetFontStringMetatable(fontString)
    if fontString == nil then
      if CreateFrame == nil then
        return nil
      end
      local frame = CreateFrame("Frame")
      fontString = frame and frame:CreateFontString()
    end
    return fontString and getmetatable(fontString) or nil
  end
end

-- INFERRED: retain this generic provider bridge for other profiles only.
if not retireGenericFrameHelpers then
  local frameMeta = GetFrameMetatable and GetFrameMetatable()
  local frameIndex = frameMeta and frameMeta.__index
  if type(frameIndex) == "table" then
    if frameIndex.AddDataProvider == nil then
      -- Keep in sync with the AddDataProvider fallback in
      -- workarounds/temporary/frame_helper_defaults.rs: whichever installs
      -- first wins the == nil guard.
      function frameIndex:AddDataProvider(provider)
        local fields = debug.getfenv(self)
        if type(fields) ~= "table" then
          return
        end
        local store = fields[1]
        if type(store) ~= "table" then
          store = {}
          fields[1] = store
        end
        local providers = store.dataProviders
        if type(providers) ~= "table" then
          providers = {}
          store.dataProviders = providers
        end
        for i = 1, #providers do
          if providers[i] == provider then
            return
          end
        end
        providers[#providers + 1] = provider
        if type(provider) == "table" and type(provider.OnAdded) == "function" then
          pcall(provider.OnAdded, provider, self)
        end
        if type(provider) == "table" and provider.pin ~= nil then
          provider.pin.dataProvider = provider
        end
        if type(provider) == "table" and provider.pin == nil then
          provider.pin = { dataProvider = provider }
        end
      end
    end

    if frameIndex.RemoveDataProvider == nil then
      function frameIndex:RemoveDataProvider(provider)
        local fields = debug.getfenv(self)
        local providers = fields and fields[1] and fields[1].dataProviders
        if type(providers) ~= "table" then
          return
        end
        for i = #providers, 1, -1 do
          if providers[i] == provider then
            table.remove(providers, i)
          end
        end
      end
    end

  end
end

-- R88ad.7-10: Retail registers modelled producers (glue_state); other
-- profiles keep these defaults until their own evidence exists.
if not retireGlueStateDefaults then
  local __wow_saved_account_name = ""
  local __wow_saved_account_list = ""
  local __wow_uses_token = false

  if GetSavedAccountName == nil then
    function GetSavedAccountName()
      return __wow_saved_account_name
    end
  end

  if SetSavedAccountName == nil then
    function SetSavedAccountName(accountName)
      __wow_saved_account_name = accountName or ""
    end
  end

  if GetSavedAccountList == nil then
    function GetSavedAccountList()
      return __wow_saved_account_list
    end
  end

  if ClearSavedAccountList == nil then
    function ClearSavedAccountList()
      __wow_saved_account_list = ""
    end
  end

  if SetUsesToken == nil then
    function SetUsesToken(usesToken)
      __wow_uses_token = not not usesToken
    end
  end

  if WasScreenFirstDisplayed == nil then
    function WasScreenFirstDisplayed(_screenName)
      return false
    end
  end

  if GetLoginScreenBackground == nil then
    function GetLoginScreenBackground(highResBackground, lowResBackground)
      if highResBackground ~= nil then
        return highResBackground
      end
      return lowResBackground
    end
  end

  if GetMinimumExpansionLevel == nil then
    function GetMinimumExpansionLevel()
      return 0
    end
  end

  if GetServerName == nil then
    function GetServerName()
      return nil
    end
  end

  if IsConnectedToServer == nil then
    function IsConnectedToServer()
      return false
    end
  end

  if PlayGlueMusic == nil then
    function PlayGlueMusic()
    end
  end

  if StopGlueMusic == nil then
    function StopGlueMusic()
    end
  end

  if PlayGlueAmbience == nil then
    function PlayGlueAmbience()
    end
  end

  if StopGlueAmbience == nil then
    function StopGlueAmbience()
    end
  end
end

if not retireGlueOwnerDefaults and StoreFrame_WaitingForCharacterListUpdate == nil then
  function StoreFrame_WaitingForCharacterListUpdate()
    return false
  end
end

if UpdateSelectionCustomizationScene == nil then
  function UpdateSelectionCustomizationScene()
  end
end
