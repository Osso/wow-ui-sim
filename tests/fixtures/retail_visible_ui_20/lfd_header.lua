-- Altar of Fangs and Den of Nalorakk below Midnight Normal
A_Admin.SetPlayerLevel(90)
ToggleLFDParentFrame(); tick()
LFDQueueFrame.TypeDropdown:OpenMenu(); tick()
local b=row(SPECIFIC_DUNGEONS)
A_Admin.FireEvent('LFG_LOCK_INFO_RECEIVED'); tick(); b:Click(); tick()
local function dungeonRow(id)
    local result
    LFDQueueFrame.Specific.ScrollBox:ForEachFrame(function(r) if r:IsVisible() and r.id==id then result=r end end)
    return result
end
for _, collapsed in ipairs({true,false}) do
    local head=assert(dungeonRow(-188)); local button
    for _,c in ipairs({head:GetChildren()}) do
        if c:IsVisible() and c:IsObjectType('Button') and not c:IsObjectType('CheckButton') then button=c end
    end
    assert(button and button:IsEnabled()); button:Click(); tick()
    local saved=GetLFDChoiceCollapseState()
    assert(saved[-188]==collapsed and saved[3191]==collapsed and saved[3051]==collapsed)
    assert((dungeonRow(3191)==nil)==collapsed and (dungeonRow(3051)==nil)==collapsed)
end
