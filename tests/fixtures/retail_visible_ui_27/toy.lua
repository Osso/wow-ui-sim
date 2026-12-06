ToggleCollectionsJournal(3); tick()
for _,case in ipairs({
    {13379,'Play to invoke the spirit of dance in those around you.'},
    {119210,"Throw down a Hearthstone board, letting everyone know you're ready to play!"},
}) do
    local b=assert(findVisible(function(f) return f.itemID==case[1] and f:GetScript('OnEnter') and f:IsObjectType('Button') end))
    hover(b)
    assert(hasLine(case[2]), 'missing toy use description: '..case[1])
    GameTooltip:Hide()
end
