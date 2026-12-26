local namespaces = {
    "C_DelvesUI",
    "C_EncounterEvents",
    "C_EventScheduler",
    "C_ItemSocketInfo",
    "C_PetInfo",
    "C_UnitAuras",
    "C_ZoneAbility",
}

local function assertNoInternalNamespaceFields(context)
    for _, namespaceName in ipairs(namespaces) do
        for key in pairs(_G[namespaceName]) do
            if type(key) == "string" and key:sub(1, 1) == "_" then
                error(("%s exposed %s.%s"):format(context, namespaceName, key), 0)
            end
        end
    end
end

assertNoInternalNamespaceFields("startup")
C_UnitAuras.AddBlockedAura("player", 1)
C_UnitAuras.SwitchAuraDataProvider()
C_EventScheduler.SetReminder("probe")
C_DelvesUI.SelectDelveEntranceTier(2)
C_EncounterEvents.SetEventColor(1, 0, { r = 0, g = 1, b = 0, a = 1 })
assertNoInternalNamespaceFields("after namespace updates")

assert(C_EventScheduler.HasSavedReminders(), "reminder state was not retained")
assert(C_DelvesUI.GetActiveDelveTier().tier == 2, "selected delve tier was not retained")
C_EventScheduler.RequestEvents()
assert(not C_EventScheduler.HasSavedReminders(), "RequestEvents did not reset hidden state")
assertNoInternalNamespaceFields("after scheduler reset")
