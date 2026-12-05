A_Admin.SetLFDDungeonHeader(1201,-1)
A_Admin.SetLFDDungeonHeader(1203,-1)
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
    local head=assert(dungeonRow(-1)); local button
    for _,c in ipairs({head:GetChildren()}) do
        if c:IsVisible() and c:IsObjectType('Button') and not c:IsObjectType('CheckButton') then button=c end
    end
    assert(button and button:IsEnabled()); button:Click(); tick()
    local saved=GetLFDChoiceCollapseState()
    assert(saved[-1]==collapsed and saved[1201]==collapsed and saved[1203]==collapsed)
    assert((dungeonRow(1201)==nil)==collapsed and (dungeonRow(1203)==nil)==collapsed)
end
