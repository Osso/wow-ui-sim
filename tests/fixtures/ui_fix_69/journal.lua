EncounterJournal_LoadUI()
assert(C_AddOns.IsAddOnLoaded('Blizzard_EncounterJournal'))
EncounterJournal_OpenJournal(nil, instance); tick()
local journal = EncounterJournal
assert(journal:IsVisible() and journal.instanceID == instance)
local info = journal.encounter.info
assert(info.lootTab:IsVisible() and info.lootTab:IsEnabled())
info.lootTab:Click(); tick()
local loot = info.LootContainer
assert(loot:IsVisible() and loot.slotFilter:IsVisible())
local types = Enum.ItemSlotFilterType
local function pick(filter)
    loot.slotFilter:OpenMenu(); tick()
    assert(loot.slotFilter.menu:IsVisible(), 'loot slot menu is not visible')
    for _, option in loot.slotFilter:GetMenuDescription():EnumerateElementDescriptions() do
        if option:GetData() == filter then
            loot.slotFilter:Pick(option, MenuInputContext.MouseButton, 'LeftButton'); tick()
            assert(C_EncounterJournal.GetSlotFilter() == filter)
            return
        end
    end
    error('loot menu does not offer slot filter ' .. filter)
end
local function check_rows(label, count, itemID)
    local found = false
    loot.ScrollBox:ForEachFrame(function(row)
        if row:IsVisible() and row.itemID and row.slot then
            found = found or row.itemID == itemID
            assert(row.slot:GetText() == label, 'visible loot is not restricted to ' .. label)
        end
    end)
    assert(found and EJ_GetNumLoot() == count, 'wrong loot rows for ' .. label)
end
local first = C_EncounterJournal.GetLootInfoByIndex(1)
assert(EJ_GetNumLoot() == total and first.itemID == trinket and first.slot == 'Trinket')
pick(types.Head)
check_rows(INVTYPE_HEAD, heads, headItem)
pick(types.Wrist)
check_rows(INVTYPE_WRIST, wrists, wristItem)
pick(types.NoFilter)
assert(EJ_GetNumLoot() == total and C_EncounterJournal.GetLootInfoByIndex(1).itemID == trinket)
local restored = false
loot.ScrollBox:ForEachFrame(function(row)
    if row:IsVisible() and row.itemID == trinket and row.slot:GetText() == INVTYPE_TRINKET then restored = true end
end)
assert(restored, 'All Slots did not restore the visible trinket')
local expected = { [headItem] = types.Head, [wristItem] = types.Wrist, [nativeTrinket] = types.Trinket }
for index = 1, EJ_GetNumLoot() do
    local row = C_EncounterJournal.GetLootInfoByIndex(index)
    if expected[row.itemID] then
        assert(row.filterType == expected[row.itemID], 'wrong filter type for ' .. row.itemID)
        expected[row.itemID] = nil
    end
end
assert(not next(expected), 'All Slots omitted a known item')
