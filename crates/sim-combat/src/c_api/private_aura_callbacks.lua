C_UnitAurasPrivate = C_UnitAurasPrivate or {}

-- Strong, environment-local ownership: registered callbacks survive GC until
-- removed/replaced.
local callbacksByUnit = {}
local raidBossCallback
local showDispelTypeCallback

local function CopyPayload(value, seen)
    if type(value) ~= "table" then return value end
    seen = seen or {}
    if seen[value] then return seen[value] end
    local copy = {}
    seen[value] = copy
    for key, nested in pairs(value) do
        copy[CopyPayload(key, seen)] = CopyPayload(nested, seen)
    end
    local mt = getmetatable(value)
    if type(mt) == "table" then setmetatable(copy, mt) end
    return copy
end

function C_UnitAurasPrivate.AddPrivateAuraUpdateCallback(unitToken, callback)
    local key = tostring(unitToken or "")
    local callbacks = callbacksByUnit[key]
    if callbacks == nil then
        callbacks = {}
        callbacksByUnit[key] = callbacks
    end
    callbacks[#callbacks + 1] = callback
end

-- Simulator-authored injection; containers consume updateInfo first.
function A_Admin.TriggerPrivateAuraUpdate(unitToken, _privateSource, updateInfo)
    local fired = 0
    for _, callback in ipairs(callbacksByUnit[tostring(unitToken or "")] or {}) do
        local info = CopyPayload(updateInfo)
        callback:Invoke(info)
        fired = fired + 1
    end
    return fired
end

if known then
    function C_UnitAurasPrivate.RemovePrivateAuraUpdateCallback(unitToken, callback)
        local key = tostring(unitToken or "")
        local callbacks = callbacksByUnit[key]
        if callbacks == nil then return end
        for index = #callbacks, 1, -1 do
            if callbacks[index] == callback then table.remove(callbacks, index) end
        end
        if #callbacks == 0 then callbacksByUnit[key] = nil end
    end

    function C_UnitAurasPrivate.SetPrivateRaidBossMessageCallback(callback)
        raidBossCallback = callback
    end

    function C_UnitAurasPrivate.SetShowDispelTypeCallback(callback)
        showDispelTypeCallback = callback
    end

    if hasShowDispelTypeTrigger then
        function C_UnitAuras.TriggerPrivateAuraShowDispelType(showDispelType)
            if showDispelTypeCallback ~= nil then showDispelTypeCallback:Invoke(showDispelType) end
        end
    end

    -- Simulator-authored dispatch.
    function A_Admin.TriggerPrivateRaidBossMessage(...)
        if raidBossCallback ~= nil then raidBossCallback:Invoke(...) end
    end
end
