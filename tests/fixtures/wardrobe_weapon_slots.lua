ToggleCollectionsJournal(5)
CollectionsJournal_SetTab(CollectionsJournal, 5)
local items = WardrobeCollectionFrame.ItemsCollectionFrame
for _, slot in ipairs({'HEADSLOT', 'MAINHANDSLOT', 'SECONDARYHANDSLOT'}) do
    -- A new weapon slot starts at its first valid type, not at the last used one.
    items.lastWeaponCategory = nil
    items:SetActiveSlot(TransmogUtil.GetTransmogLocation(slot, Enum.TransmogType.Appearance, false))
    local first = items.filteredVisualsList[1]
    assert(first, slot .. ' lists no look')
    assert(first.isCollected, slot .. ' starts with a collected look')
    assert(items.Models[1]:IsShown(), slot .. ' shows no model')
    if slot ~= 'HEADSLOT' then
        local source = C_TransmogCollection.GetAppearanceSources(first.visualID)[1]
        assert(source.name and not source.name:find('^Item %d'), slot .. ' source has no item name')
        assert(C_TransmogCollection.GetAppearanceSourceInfo(source.sourceID).icon > 0, slot .. ' source has no icon')
    end
end
