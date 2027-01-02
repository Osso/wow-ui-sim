-- Prediction methods operate on the same values populated by UnitGetDetailedHealPrediction.
local methods = healPredictionMethods

function methods:GetMissingHealth()
    return math.max(0, methods.GetMaximumHealth(self) - methods.GetCurrentHealth(self))
end

-- INFERRED: zero maximum health yields zero rather than NaN/inf.
function methods:GetCurrentHealthPercent()
    local maximum = methods.GetMaximumHealth(self)
    return maximum > 0 and methods.GetCurrentHealth(self) / maximum or 0
end

function methods:GetMissingHealthPercent()
    local maximum = methods.GetMaximumHealth(self)
    return maximum > 0 and methods.GetMissingHealth(self) / maximum or 0
end

function methods:EvaluateCurrentHealthPercent(curve)
    return curve:Evaluate(methods.GetCurrentHealthPercent(self))
end

function methods:EvaluateMissingHealthPercent(curve)
    return curve:Evaluate(methods.GetMissingHealthPercent(self))
end

function methods:GetTotalDamageAbsorbs()
    return self._predictedValues.totalDamageAbsorbs
end
function methods:GetTotalHealAbsorbs()
    return self._predictedValues.totalHealAbsorbs
end
function methods:GetTotalIncomingHeals()
    return self._predictedValues.totalIncomingHeals
end
function methods:GetTotalIncomingHealsFromHealer()
    return self._predictedValues.totalIncomingHealsFromHealer
end

function methods:GetMaximumHealAbsorbs()
    return methods.GetHealAbsorbClampMode(self) == 1 and methods.GetMaximumHealth(self) or methods.GetCurrentHealth(self)
end

function methods:GetMaximumIncomingHeals()
    if methods.GetIncomingHealClampMode(self) == 1 then
        return methods.GetMaximumHealth(self)
    end
    -- INFERRED: overflow factor expands the maximum-health boundary.
    return math.max(0, methods.GetMaximumHealth(self) * methods.GetIncomingHealOverflowPercent(self) - methods.GetCurrentHealth(self))
end

function methods:GetMaximumDamageAbsorbs()
    local mode = methods.GetDamageAbsorbClampMode(self)
    if mode == 2 then return methods.GetMaximumHealth(self) end
    local missing = methods.GetMissingHealth(self)
    if mode == 1 then return missing end
    local incoming = methods.GetTotalIncomingHeals(self)
    if methods.GetHealAbsorbMode(self) == 0 then
        incoming = math.max(0, incoming - methods.GetTotalHealAbsorbs(self))
    end
    return math.max(0, missing - math.min(incoming, methods.GetMaximumIncomingHeals(self)))
end

local function clampTo(value, boundary)
    return math.min(value, boundary), value > boundary
end

-- Mode 0 reduces heals and heal absorbs by each other; mode 1 keeps both.
local function reducedBy(self, value, other)
    return methods.GetHealAbsorbMode(self) == 0 and math.max(0, value - other) or value
end

function methods:GetIncomingHeals()
    local values = self._predictedValues
    local reduced = reducedBy(self, values.totalIncomingHeals, values.totalHealAbsorbs)
    local amount, clamped = clampTo(reduced, methods.GetMaximumIncomingHeals(self))
    local fromHealer = math.min(values.totalIncomingHealsFromHealer, amount)
    return amount, fromHealer, amount - fromHealer, clamped
end

function methods:GetHealAbsorbs()
    local values = self._predictedValues
    local reduced = reducedBy(self, values.totalHealAbsorbs, values.totalIncomingHeals)
    return clampTo(reduced, methods.GetMaximumHealAbsorbs(self))
end

function methods:GetDamageAbsorbs()
    return clampTo(self._predictedValues.totalDamageAbsorbs, methods.GetMaximumDamageAbsorbs(self))
end
