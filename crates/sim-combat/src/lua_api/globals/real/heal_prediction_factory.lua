local luaobject = debug.getregistry().__wow_luaobject
local secretwrap, canaccesssecrets = secretwrap, canaccesssecrets

-- The documentation marks these with ReturnsNeverSecret.
local publicReturns = {
  GetDamageAbsorbClampMode = true,
  GetHealAbsorbClampMode = true,
  GetHealAbsorbMode = true,
  GetIncomingHealClampMode = true,
  GetIncomingHealOverflowPercent = true,
  GetMaximumHealthMode = true,
  HasSecretValues = true,
}

local function secretReturns(...)
  local values = ...
  if type(values) ~= "table" then return secretwrap(...) end
  for key, value in pairs(values) do
    if type(value) == "number" then values[key] = secretwrap(value) end
  end
  return values
end

-- With the values of a unit in the object, a caller that may not read secrets gets secrets.
local function hideValues(method)
  return function(self, ...)
    if self._hasSecretValues and not canaccesssecrets() then
      return secretReturns(method(self, ...))
    end
    return method(self, ...)
  end
end

local published = {}
for name, method in pairs(healPredictionMethods) do
  published[name] = publicReturns[name] and method or hideValues(method)
end
local calculator_type = luaobject.make_type("UnitHealPredictionCalculator", published)

function CreateUnitHealPredictionCalculator()
  local calculator = calculator_type.new()
  calculator:Reset()
  return calculator
end
