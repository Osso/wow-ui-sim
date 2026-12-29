ToggleCollectionsJournal(5); tick(); WardrobeCollectionFrameTab2:Click(); tick()
local sf=WardrobeCollectionFrame.SetsCollectionFrame
assert(sf:IsVisible() and sf:GetSelectedSetID()==5446)
for _,case in ipairs({{296534,127385,false,7},{296546,127381,true,1}}) do
    local b=assert(findVisible(function(f) return f.sourceID==case[1] and f.invType and f:GetScript('OnEnter') end))
    hover(b)
    assert(b.invType==case[4]+1 and b.transmogSlot==case[4], 'wrong inventory slot')
    local sources=C_TransmogSets.GetSourcesForSlot(sf:GetSelectedSetID(),C_Transmog.GetSlotForInventoryType(b.invType))
    local matched=false
    for _,source in ipairs(sources) do
        if source.sourceID==case[1] then
            assert(source.visualID==case[2] and source.isCollected==case[3])
            matched=true
        end
    end
    assert(matched and hasLine(_G[TransmogUtil.GetSlotName(b.transmogSlot)]), 'missing selected slot tooltip')
    GameTooltip:Hide()
end
