local function __wow_ensure_enum_table(name)
  if type(Enum[name]) ~= "table" then
    rawset(Enum, name, {})
  end
  return Enum[name]
end

local function __wow_fill_enum(enumName, values)
  local enum = __wow_ensure_enum_table(enumName)
  local maxValue = -1
  for _, value in pairs(enum) do
    if type(value) == "number" and value > maxValue then
      maxValue = value
    end
  end
  for _, key in ipairs(values) do
    if rawget(enum, key) == nil then
      maxValue = maxValue + 1
      rawset(enum, key, maxValue)
    end
  end
end

-- Retail 12.1.5.70783 EditModeManagerConstantsDocumentation.lua:242,667.
local editModeAccountSettings = __wow_ensure_enum_table("EditModeAccountSetting")
if rawget(editModeAccountSettings, "ShowRaidWarning") == nil then
  rawset(editModeAccountSettings, "ShowRaidWarning", 33)
end
local editModeSystems = __wow_ensure_enum_table("EditModeSystem")
if rawget(editModeSystems, "RaidWarning") == nil then
  rawset(editModeSystems, "RaidWarning", 24)
end
-- 12.1.0 renamed IconSize to DebuffIconSize.
rawset(Enum.EditModeUnitFrameSetting, "IconSize", nil)
__wow_fill_enum("HousingResult", {
  "BlueprintGenericImportError",
  "BlueprintStorageLimit",
  "BlueprintTypeInvalid",
  "BlueprintNotFound",
  "InvalidExteriorDocument",
  "BlueprintGenericExportError",
  "InvalidInteriorDocument",
  "BlueprintRequirementsUnmet",
  "RoomPlacementOutOfBounds",
  "BlueprintCodeInvalid",
  "InsufficientRoomBudget",
  "BlueprintLocationInvalid",
  "BlueprintNameInvalid",
  "BlueprintVersionInvalid",
})

if not Enum.ForbiddenScriptObjectAspect then
  rawset(Enum, "ForbiddenScriptObjectAspect", {
    UntrustedScriptExecution = 1,
    UntrustedLayoutScriptExecution = 2,
    EventRegistrations = 4,
    AlwaysPropagateInput = 8,
    ScriptedInput = 16,
    QueryFocus = 32,
  })
end

if not Enum.ForbiddenAspectInheritance then
  rawset(Enum, "ForbiddenAspectInheritance", {
    Parent = 1,
    Layout = 2,
  })
end

if type(DifficultyUtil) ~= "table" then
  DifficultyUtil = {}
end

local function __wow_dynamic_global_delegate(globalName)
  return function(...)
    return _G[globalName](...)
  end
end

local difficultyColorDelegates = {
  "GetCreatureDifficultyColor",
  "GetDifficultyColor",
  "GetQuestDifficultyColor",
  "GetRelativeDifficultyColor",
  "GetScalingQuestDifficultyColor",
}
for _, functionName in ipairs(difficultyColorDelegates) do
  if rawget(DifficultyUtil, functionName) == nil then
    rawset(DifficultyUtil, functionName, __wow_dynamic_global_delegate(functionName))
  end
end

if settablesecurity == nil then
  function settablesecurity(_table, _key, _taint, _secure)
  end
end

if CooldownManagerLayout_GetGroupBuffVisualAlerts == nil then
  function CooldownManagerLayout_GetGroupBuffVisualAlerts()
    return C_UnitAuras.GetGroupBuffVisualAlerts()
  end
end
if CooldownManagerLayout_SetGroupBuffVisualAlerts == nil then
  function CooldownManagerLayout_SetGroupBuffVisualAlerts(alerts)
    C_UnitAuras.SetGroupBuffVisualAlerts(alerts)
  end
end
if CooldownManagerLayout_GetHiddenGroupBuffs == nil then
  function CooldownManagerLayout_GetHiddenGroupBuffs()
    return C_UnitAuras.GetHiddenGroupBuffs()
  end
end
if CooldownManagerLayout_SetHiddenGroupBuffs == nil then
  function CooldownManagerLayout_SetHiddenGroupBuffs(hiddenBuffs)
    C_UnitAuras.SetHiddenGroupBuffs(hiddenBuffs)
  end
end

C_CVar = C_CVar or {}
C_CombatAudioAlert = C_CombatAudioAlert or {}
if rawget(C_CombatAudioAlert, "SpeakText") == nil then
  function C_CombatAudioAlert.SpeakText()
    return 0
  end
end

C_CooldownViewer = C_CooldownViewer or {}
if rawget(C_CooldownViewer, "GetGroupBuffItems") == nil then
  function C_CooldownViewer.GetGroupBuffItems()
    return {}
  end
end

C_Navigation = C_Navigation or {}
if rawget(C_Navigation, "GetNextWaypointForMap") == nil then
  function C_Navigation.GetNextWaypointForMap()
    return nil
  end
end

C_SocialQueue = C_SocialQueue or {}
if rawget(C_SocialQueue, "IsSystemEnabled") == nil then
  function C_SocialQueue.IsSystemEnabled()
    return false
  end
end
if rawget(C_SocialQueue, "IsSystemSupported") == nil then
  function C_SocialQueue.IsSystemSupported()
    return false
  end
end

C_SocialRestrictions = C_SocialRestrictions or {}
if rawget(C_SocialRestrictions, "IsFriendsDisabled") == nil then
  function C_SocialRestrictions.IsFriendsDisabled()
    return false
  end
end

C_SocialUI = C_SocialUI or {}
if rawget(C_SocialUI, "IsSystemEnabled") == nil then
  function C_SocialUI.IsSystemEnabled()
    return false
  end
end

C_FriendList = C_FriendList or {}
if rawget(C_FriendList, "IsLegacyFriendSystemEnabled") == nil then
  function C_FriendList.IsLegacyFriendSystemEnabled()
    return false
  end
end

C_UnitAuras = C_UnitAuras or {}
local unitAurasRegistry = debug.getregistry()
local groupBuffVisualAlertsKey = "__wow_C_UnitAuras_groupBuffVisualAlerts"
local hiddenGroupBuffsKey = "__wow_C_UnitAuras_hiddenGroupBuffs"
if type(unitAurasRegistry[groupBuffVisualAlertsKey]) ~= "table" then
  unitAurasRegistry[groupBuffVisualAlertsKey] = {}
end
if rawget(C_UnitAuras, "GetGroupBuffVisualAlerts") == nil then
  function C_UnitAuras.GetGroupBuffVisualAlerts()
    return unitAurasRegistry[groupBuffVisualAlertsKey]
  end
end
if rawget(C_UnitAuras, "SetGroupBuffVisualAlerts") == nil then
  function C_UnitAuras.SetGroupBuffVisualAlerts(alerts)
    unitAurasRegistry[groupBuffVisualAlertsKey] = type(alerts) == "table" and alerts or {}
  end
end
if type(unitAurasRegistry[hiddenGroupBuffsKey]) ~= "table" then
  unitAurasRegistry[hiddenGroupBuffsKey] = {}
end
if rawget(C_UnitAuras, "GetHiddenGroupBuffs") == nil then
  function C_UnitAuras.GetHiddenGroupBuffs()
    return unitAurasRegistry[hiddenGroupBuffsKey]
  end
end
if rawget(C_UnitAuras, "SetHiddenGroupBuffs") == nil then
  function C_UnitAuras.SetHiddenGroupBuffs(hiddenBuffs)
    unitAurasRegistry[hiddenGroupBuffsKey] = type(hiddenBuffs) == "table" and hiddenBuffs or {}
  end
end
