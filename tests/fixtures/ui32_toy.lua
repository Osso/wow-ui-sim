A_Admin.SetManualClock(100); ToggleCollectionsJournal(3); A_Admin.AdvanceTime(.4)
for _,id in ipairs({166779,13379}) do
    local choice; local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f:IsObjectType('Button') and f.itemID==id and f:GetScript('OnDragStart') then choice=f end
        f=EnumerateFrames(f)
    end
    assert(choice and choice:IsEnabled() and PlayerHasToy(id))
    assert(GetCursorInfo()==nil)
    choice:GetScript('OnDragStart')(choice)
    local kind,item=GetCursorInfo(); assert(kind=='item' and item==id)
    ClearCursor(); assert(GetCursorInfo()==nil)
end
