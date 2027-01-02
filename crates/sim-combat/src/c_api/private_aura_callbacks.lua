-- Simulator-authored dispatch of the callbacks that `private_aura_callbacks.rs` stores.
local callbacks = debug.getregistry()["__private_aura_callbacks"]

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

-- The containers consume updateInfo, so each gets its own copy.
function A_Admin.TriggerPrivateAuraUpdate(unitToken, _privateSource, updateInfo)
    local fired = 0
    for _, callback in ipairs(callbacks.units[unitToken] or {}) do
        callback:Invoke(CopyPayload(updateInfo))
        fired = fired + 1
    end
    return fired
end

function A_Admin.TriggerPrivateRaidBossMessage(...)
    if callbacks.raidBossMessage ~= nil then callbacks.raidBossMessage:Invoke(...) end
end

if hasShowDispelTypeTrigger then
    function C_UnitAuras.TriggerPrivateAuraShowDispelType(showDispelType)
        if callbacks.showDispelType ~= nil then callbacks.showDispelType:Invoke(showDispelType) end
    end
end
