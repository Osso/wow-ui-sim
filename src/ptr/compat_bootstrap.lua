-- No client documents these two enums.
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

C_CVar = C_CVar or {}
