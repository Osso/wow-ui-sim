ToggleCollectionsJournal(1); tick()
assert(C_AddOns.IsAddOnLoaded('Blizzard_Collections'))
local function check(id, title, description)
    local row=assert(MountJournal.ScrollBox:FindFrameByPredicate(function(f) return f.spellID==id end))
    local button=row.DragButton
    assert(row:IsVisible() and button:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines(); A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button); tick()
    assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()==title)
    local found=false
    for i=2,GameTooltip:NumLines() do
        local line=GameTooltip:GetLeftLine(i)
        if line and line:GetText()==description then found=true end
    end
    assert(found, 'missing visible mount description '..id)
    button:GetScript('OnLeave')(button)
end
check(spell, title, 'Summons this mount.')
check(458, 'Brown Horse', 'Summons and dismisses a rideable Brown Horse.')
