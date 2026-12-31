//! Exact modeled-Lua-object protocol regression coverage.
//!
//! These tests reject table proxies, Lua-closure methods, shared method
//! substitutions, silent read-only writes, and constant string producers.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const LUAOBJECT_PROTOCOL: &str = r#"
local factories = {
  AbbreviateConfig = function() return _G.CreateAbbreviateConfig({}) end,
  AbbreviatedNumberFormatter = function() return _G.C_StringUtil.CreateAbbreviatedNumberFormatter() end,
  DurationTextBinding = function() return _G.C_DurationUtil.CreateDurationTextBinding() end,
  LuaColorCurveObject = function() return _G.C_CurveUtil.CreateColorCurve() end,
  LuaCurveObject = function() return _G.C_CurveUtil.CreateCurve() end,
  LuaDurationManualClock = function() return _G.C_DurationUtil.CreateManualClock() end,
  LuaDurationObject = function() return _G.C_DurationUtil.CreateDuration() end,
  LuaFunctionContainer = function() return _G.C_FunctionContainers.CreateCallback(function() end) end,
  LuaLocaleContext = function() return _G.C_Intl.CreateLocaleContext("enUS") end,
  LuaTimedSignalMapObject = function() return _G.C_Timer.NewTimedSignalMap(function() end) end,
  NumericRuleFormatter = function() return _G.C_StringUtil.CreateNumericRuleFormatter() end,
  SecondsFormatter = function() return _G.C_StringUtil.CreateSecondsFormatter() end,
  UnitHealPredictionCalculator = function() return _G.CreateUnitHealPredictionCalculator() end,
}

local expected = {
  AbbreviateConfig = { GetAbbreviateNumberData = true, SetAbbreviateNumberData = true },
  AbbreviatedNumberFormatter = { AddBreakpoint = true, ClearBreakpoints = true, Copy = true, FormatNumber = true, GetBreakpoints = true, ResetBreakpoints = true, SetBreakpoints = true },
  DurationTextBinding = { Assign = true, CanFormatText = true, CanUpdateFontString = true, ClearTextColorCurve = true, Copy = true, Disable = true, Enable = true, GetDuration = true, GetExpiredText = true, GetFontString = true, GetFormattedText = true, GetFormattedTextColor = true, GetTextColorCurve = true, GetTimeModifier = true, GetUpdateInterval = true, GetZeroDurationText = true, HasSecretValues = true, IsEnabled = true, SetDuration = true, SetEnabled = true, SetExpiredText = true, SetFontString = true, SetFormatter = true, SetTextColorCurve = true, SetTextFormat = true, SetTimeModifier = true, SetToDefaults = true, SetUpdateInterval = true, SetZeroDurationText = true, UpdateFontString = true },
  LuaColorCurveObject = { AddPoint = true, ClearPoints = true, Copy = true, Evaluate = true, EvaluateUnpacked = true, GetPoint = true, GetPointCount = true, GetPoints = true, GetType = true, HasSecretValues = true, RemovePoint = true, SetPoints = true, SetToDefaults = true, SetType = true },
  LuaCurveObject = { AddPoint = true, ClearPoints = true, Copy = true, Evaluate = true, GetPoint = true, GetPointCount = true, GetPoints = true, GetType = true, HasSecretValues = true, RemovePoint = true, SetPoints = true, SetToDefaults = true, SetType = true },
  LuaDurationManualClock = { AdvanceTime = true, GetTime = true, ResetTime = true, RewindTime = true, SetTime = true },
  LuaDurationObject = { Assign = true, Copy = true, EvaluateElapsedDuration = true, EvaluateElapsedPercent = true, EvaluateRemainingDuration = true, EvaluateRemainingPercent = true, EvaluateTotalDuration = true, FormatElapsedDuration = true, FormatRemainingDuration = true, FormatTotalDuration = true, GetClock = true, GetClockTime = true, GetElapsedDuration = true, GetElapsedPercent = true, GetEndTime = true, GetModRate = true, GetRemainingDuration = true, GetRemainingPercent = true, GetStartTime = true, GetTotalDuration = true, HasExpired = true, HasSecretValues = true, HasStarted = true, IsActive = true, IsZero = true, Reset = true, SetClock = true, SetTimeFromEnd = true, SetTimeFromStart = true, SetTimeSpan = true, SetToDefaults = true },
  LuaFunctionContainer = { Cancel = true, Invoke = true, IsCancelled = true },
  LuaLocaleContext = { CompareStrings = true, FindBreaks = true, FindStringMatches = true, FoldCase = true, FormatCurrency = true, FormatDate = true, FormatDateTime = true, FormatNumber = true, FormatTime = true, GetCurrencyName = true, GetDisplayName = true, GetLocale = true, GetSortKey = true, Length = true, ParseCurrency = true, ParseNumber = true, SelectPlural = true, SetLocale = true, ToLower = true, ToTitle = true, ToUpper = true, TransformLocale = true },
  LuaTimedSignalMapObject = { CancelAllSignals = true, CancelSignal = true, GetNextSignal = true, GetSignalCount = true, GetSignalTime = true, HasSignal = true, SignalAfter = true, SignalAt = true },
  NumericRuleFormatter = { AddBreakpoint = true, ClearBreakpoints = true, Copy = true, FormatNumber = true, GetBreakpoints = true, SetBreakpoints = true },
  SecondsFormatter = { CanApproximate = true, CanRoundUpIntervals = true, CanRoundUpLastUnit = true, EvaluateDesiredUnitCount = true, EvaluateMaxInterval = true, EvaluateMinInterval = true, Format = true, FormatNumber = true, FormatZero = true, GetApproximationSeconds = true, GetConvertToLower = true, GetDefaultAbbreviation = true, GetDesiredUnitCount = true, GetDesiredUnitCountCurve = true, GetMaxInterval = true, GetMaxIntervalCurve = true, GetMillisecondsThreshold = true, GetMinInterval = true, GetMinIntervalCurve = true, GetRounding = true, GetStripIntervalWhitespace = true, Reset = true, SetApproximationSeconds = true, SetCanRoundUpIntervals = true, SetCanRoundUpLastUnit = true, SetConvertToLower = true, SetDefaultAbbreviation = true, SetDesiredUnitCount = true, SetDesiredUnitCountCurve = true, SetMaxInterval = true, SetMaxIntervalCurve = true, SetMillisecondsThreshold = true, SetMinInterval = true, SetMinIntervalCurve = true, SetRounding = true, SetStripIntervalWhitespace = true },
  UnitHealPredictionCalculator = { EvaluateCurrentHealthPercent = true, EvaluateMissingHealthPercent = true, GetCurrentHealth = true, GetCurrentHealthPercent = true, GetDamageAbsorbClampMode = true, GetDamageAbsorbs = true, GetHealAbsorbClampMode = true, GetHealAbsorbMode = true, GetHealAbsorbs = true, GetIncomingHealClampMode = true, GetIncomingHealOverflowPercent = true, GetIncomingHeals = true, GetMaximumDamageAbsorbs = true, GetMaximumHealAbsorbs = true, GetMaximumHealth = true, GetMaximumHealthMode = true, GetMaximumIncomingHeals = true, GetMissingHealth = true, GetMissingHealthPercent = true, GetPredictedValues = true, GetTotalDamageAbsorbs = true, GetTotalHealAbsorbs = true, GetTotalIncomingHeals = true, GetTotalIncomingHealsFromHealer = true, HasSecretValues = true, Reset = true, ResetPredictedValues = true, SetDamageAbsorbClampMode = true, SetHealAbsorbClampMode = true, SetHealAbsorbMode = true, SetIncomingHealClampMode = true, SetIncomingHealOverflowPercent = true, SetMaximumHealthMode = true, SetPredictedValues = true, SetToDefaults = true },
}

local all_method_names = {}
for _, names in pairs(expected) do
  for name in pairs(names) do all_method_names[name] = true end
end

local function assert_readonly_error(err, key)
  local message = "Attempted to assign to read-only key " .. key
  assert(string.sub(tostring(err), -#message) == message, tostring(err))
end

local metamethods = { __eq = true, __index = true, __metatable = true, __newindex = true, __tostring = true }
local unknown_candidates = { "GetEffectiveHealth", "SetClock", "GetPoint", "GetTime", "WowlessStuff", "type" }

local objects = {}
for ty, factory in pairs(factories) do
  local o1, o2 = factory(), factory()
  objects[ty] = o1
  assert(type(o1) == "userdata", ty .. " must be userdata")
  assert(o1 ~= o2, ty .. " instances must differ")
  local text1, text2 = tostring(o1), tostring(o2)
  assert(text1 ~= text2, ty .. " tostring must identify distinct instances")
  assert(text1:match("^" .. ty .. ": [0-9a-fA-Fx]+$"), text1)
  assert(getmetatable(o1) == false, ty .. " metatable must be hidden")
  for key in pairs(metamethods) do
    assert(o1[key] == nil, ty .. " exposes metamethod " .. key)
    local ok, err = pcall(function() o1[key] = 1 end)
    assert(not ok, ty .. " accepted metamethod write " .. key)
    assert_readonly_error(err, key)
  end
  local seen = {}
  for name in pairs(expected[ty]) do
    local method = o1[name]
    assert(type(method) == "function", ty .. "." .. name)
    assert(method == o2[name], ty .. "." .. name .. " must be shared between instances")
    assert(not pcall(coroutine.create, method), ty .. "." .. name .. " must not be a Lua closure")
    assert(seen[method] == nil, ty .. "." .. name .. " duplicates another method identity")
    seen[method] = name
    local ok, err = pcall(function() o1[name] = function() end end)
    assert(not ok, ty .. " accepted method write " .. name)
    assert_readonly_error(err, name)
  end
  for name in pairs(all_method_names) do
    if not expected[ty][name] then
      assert(o1[name] == nil, ty .. " exposes undeclared method " .. name)
      o1[name] = "field:" .. name
      assert(o1[name] == "field:" .. name, ty .. " lost undeclared field " .. name)
      assert(o2[name] == nil, ty .. " leaked undeclared field " .. name)
      o1[name] = nil
      assert(o1[name] == nil, ty .. " could not clear undeclared field " .. name)
    end
  end
  for _, name in ipairs(unknown_candidates) do
    if not expected[ty][name] then
      assert(o1[name] == nil, ty .. " exposes unexpected field " .. name)
      local marker = {}
      o1[name] = marker
      assert(o1[name] == marker, ty .. " lost field " .. name)
      assert(o2[name] == nil, ty .. " leaked field " .. name)
      o1[name] = nil
      assert(o1[name] == nil, ty .. " could not clear field " .. name)
    end
  end
  o1.WowlessStuff = "wowless"
  assert(o1.WowlessStuff == "wowless" and o2.WowlessStuff == nil)
  assert(o1.type == nil, ty .. " field_type")
end

local seconds = objects.SecondsFormatter
local abbreviated = objects.AbbreviatedNumberFormatter
local numeric = objects.NumericRuleFormatter
assert(seconds.FormatNumber == abbreviated.FormatNumber)
assert(abbreviated.FormatNumber == numeric.FormatNumber)
assert(seconds.Format ~= seconds.FormatNumber)
assert(seconds.FormatZero ~= seconds.Format)
assert(seconds.GetType == nil)

local scalar = objects.LuaCurveObject
local color = objects.LuaColorCurveObject
assert(scalar.GetType == color.GetType)
assert(scalar.SetType == color.SetType)
assert(scalar.HasSecretValues == color.HasSecretValues)
assert(scalar.Evaluate ~= color.Evaluate)
assert(not pcall(scalar.AddPoint, color, 0, 7), "scalar method accepted color receiver")
assert(not pcall(color.AddPoint, scalar, 0, { r = 1, g = 0, b = 0, a = 1 }), "color method accepted scalar receiver")

-- Scalar curve behavior and collection methods must be live, not placeholders.
local curve = C_CurveUtil.CreateCurve()
assert(curve:GetType() == 0 and curve:HasSecretValues() == false)
curve:AddPoint(10, 20)
curve:AddPoint(0, 10)
assert(curve:GetPointCount() == 2)
assert(curve:Evaluate(5) == 15)
local point = curve:GetPoint(1)
assert(point.x == 0 and point.y == 10)
local pointX, pointY = point:GetXY()
assert(pointX == 0 and pointY == 10, "scalar point must expose Vector2DMixin GetXY")
local points = curve:GetPoints()
assert(#points == 2 and points[2].x == 10 and points[2].y == 20)
local copied = curve:Copy()
assert(copied ~= curve and copied:GetPointCount() == 2)
copied:SetType(1)
assert(copied:GetType() == 1 and curve:GetType() == 0)
copied:SetPoints({ { x = 2, y = 4 } })
assert(copied:GetPointCount() == 1 and copied:Evaluate(2) == 4)
copied:SetToDefaults()
assert(copied:GetType() == 0 and copied:GetPointCount() == 0)
curve:RemovePoint(1)
assert(curve:GetPointCount() == 1 and curve:GetPoint(1).x == 10)
curve:ClearPoints()
assert(curve:GetPoint(1) == nil and curve:GetPointCount() == 0)
local secret_curve = C_CurveUtil.CreateCurve()
secret_curve:SetPoints({ { x = 0, y = secretwrap(7) }, { x = 1, y = 9 } })
assert(secret_curve:HasSecretValues() == true)
local secret_value = secret_curve:Evaluate(2)
assert(issecretvalue(secret_value) and secretunwrap(secret_value) == 9,
  "secret configured curve produced a public result")
secret_curve:SetPoints({ { x = 0, y = 7 }, { x = 1, y = 9 } })
assert(secret_curve:HasSecretValues() == true, "replacement cleared secret marker")
local replaced_value = secret_curve:Evaluate(2)
assert(issecretvalue(replaced_value) and secretunwrap(replaced_value) == 9,
  "secret marker did not keep replaced curve result secret")
secret_curve:ClearPoints()
assert(secret_curve:HasSecretValues() == true, "ClearPoints cleared secret marker")
secret_curve:SetToDefaults()
assert(secret_curve:HasSecretValues() == false, "SetToDefaults kept marker state 1")
local plain_curve = C_CurveUtil.CreateCurve()
plain_curve:SetPoints({ { x = 0, y = 7 }, { x = 1, y = 9 } })
local query_secret = plain_curve:Evaluate(secretwrap(0.5))
assert(issecretvalue(query_secret) and secretunwrap(query_secret) == 8,
  "secret query did not yield a secret result")
assert(plain_curve:HasSecretValues() == false, "evaluation wrote the secret marker")
assert(not pcall(plain_curve.AddPoint, plain_curve, 0, secretwrap('bad')),
  "invalid secret input was accepted")
assert(plain_curve:HasSecretValues() == false, "rejected secret input set the marker")
local public_value = plain_curve:Evaluate(2)
assert(not issecretvalue(public_value) and public_value == 9, "plain curve remained secret")
local secret_color = C_CurveUtil.CreateColorCurve()
secret_color:SetPoints({ {x=0, y=secretwrap({ r = 0, g = 1, b = 0, a = 1 })} })
assert(secret_color:HasSecretValues() == true)
secret_color:SetPoints({ {x=0, y={ r = 0, g = 1, b = 0, a = 1 }} })
assert(secret_color:HasSecretValues() == true, "color replacement cleared marker")
secret_color:ClearPoints()
assert(secret_color:HasSecretValues() == true, "color ClearPoints cleared marker")
local sr = secret_color:EvaluateUnpacked(0)
assert(issecretvalue(sr) and secretunwrap(sr) == 0, "color marker did not protect empty result")
secret_color:SetToDefaults()
assert(secret_color:HasSecretValues() == false)

local color_curve = C_CurveUtil.CreateColorCurve()
color_curve:AddPoint(0, { r = 1, g = 0, b = 0, a = 1 })
color_curve:AddPoint(3, { r = 0, g = 1, b = 0, a = 1 })
local r, g, b, a = color_curve:EvaluateUnpacked(1)
assert(math.abs(r - 170 / 255) < 1e-12 and math.abs(g - 85 / 255) < 1e-12
  and b == 0 and a == 1, "linear color channels were not byte-normalized")

-- Manual clock exposes methods only; lowercase time is plain per-instance storage.
local clock = C_DurationUtil.CreateManualClock(2)
assert(clock.time == nil)
clock:AdvanceTime(3)
assert(clock:SetTime(7) == nil and clock:GetTime() == 7 and clock.time == nil)
clock.time = 99
assert(clock.time == 99 and clock:GetTime() == 7)
clock.time = nil
assert(clock.time == nil)
clock:RewindTime(2)
assert(clock:GetTime() == 5)
assert(not pcall(function() clock.GetTime = function() return 999 end end))
clock:ResetTime()
assert(clock:GetTime() == 0)

-- Duration objects are userdata and process formatting natively.
local duration = C_DurationUtil.CreateDuration()
duration:SetClock(C_DurationUtil.CreateManualClock(0))
duration:SetTimeFromStart(0, 12)
assert(duration:GetTotalDuration() == 12)
local formatter = C_StringUtil.CreateSecondsFormatter()
formatter:SetDefaultAbbreviation(2)
formatter:SetStripIntervalWhitespace(1)
local formatted = duration:FormatTotalDuration(formatter)
assert(formatted == "12s", tostring(formatted))

-- Heal prediction includes the 12.0.1 methods and computes from stored state.
local prediction = CreateUnitHealPredictionCalculator()
prediction:SetPredictedValues({ health = 25, healthMax = 100 })
assert(prediction:GetMissingHealth() == 75)
assert(math.abs(prediction:GetCurrentHealthPercent() - 0.25) < 1e-9)
assert(math.abs(prediction:GetMissingHealthPercent() - 0.75) < 1e-9)

-- Binding exposes only declared methods and stores arbitrary fields.
local binding = C_DurationUtil.CreateDurationTextBinding()
for _, name in ipairs({ "GetClock", "SetClock", "HasExpired", "HasStarted", "IsActive" }) do
  assert(binding[name] == nil, "undeclared binding method " .. name)
end
assert(binding.enabled == true)
binding.custom = "binding-field"
assert(binding.custom == "binding-field")

return "ok"
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn luaobjects_userdata_protocol_and_dispatch() {
    let env = WowLuaEnv::new().expect("lua env");
    let result: String = env.eval(LUAOBJECT_PROTOCOL).expect("luaobjects protocol");
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_curve_marker_state_two_rejects_secret_input_and_survives_defaults() {
    let env = WowLuaEnv::new().expect("lua env");
    env.exec(
        r#"
        local function curve_state(object)
            local registry = debug.getregistry().__wow_curve_objects
            for key, value in pairs(registry) do
                if key == object then return value end
            end
            error('curve state missing')
        end
        local curve = C_CurveUtil.CreateCurve()
        local state = curve_state(curve)
        state.secretMarker = 2
        assert(not pcall(curve.AddPoint, curve, 0, secretwrap(1)))
        assert(curve:GetPointCount() == 0 and state.secretMarker == 2)
        curve:SetToDefaults()
        assert(state.secretMarker == 2 and curve:HasSecretValues() == false)
        local color = C_CurveUtil.CreateColorCurve()
        state = curve_state(color)
        state.secretMarker = 2
        assert(not pcall(color.SetPoints, color, {
            {x=0, y=secretwrap({ r = 1, g = 0, b = 0, a = 1 })},
        }))
        assert(color:GetPointCount() == 0 and state.secretMarker == 2)
    "#,
    )
    .expect("Forever marker state 2 rejects secret curve inputs and survives SetToDefaults");
}
