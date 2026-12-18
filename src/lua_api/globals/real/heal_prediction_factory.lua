local luaobject = debug.getregistry().__wow_luaobject
local calculator_type = luaobject.make_type("UnitHealPredictionCalculator", healPredictionMethods)

function CreateUnitHealPredictionCalculator()
  local calculator = calculator_type.new()
  calculator:Reset()
  return calculator
end
