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
