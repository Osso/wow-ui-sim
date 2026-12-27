A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.AdvanceTime(.4)
A_Admin.SetPlayerClass(3)
A_Admin.SetSpec(1)
local ids={FIRST_ID,SECOND_ID}
for slot,id in ipairs(ids) do
    local info=assert(C_Spell.GetSpellInfo(id))
    local data=assert(C_TooltipInfo.GetSpellByID(id))
    assert(#data.lines>=2 and data.lines[1].leftText==info.name)
    A_Admin.SetPetActionSlot(slot,info.name,tostring(info.iconID),id,false,false)
end
A_Admin.AdvanceTime(.4)
local button=PetActionBar.actionButtons[SLOT]
local id=ids[SLOT]
local name=assert(C_Spell.GetSpellInfo(id)).name
assert(button:IsVisible() and button.tooltipName==name and GetPetActionInfo(SLOT)==name)
local function hover(uber)
    SetCVar('UberTooltips',uber)
    A_Admin.AdvanceTime(.4)
    GameTooltip:Hide()
    GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button,true)
    A_Admin.AdvanceTime(.4)
    assert(GameTooltip:IsVisible(), 'original pet action hover must show tooltip, UberTooltips='..uber)
    assert(GameTooltip:GetLeftLine(1):GetText()==name, 'pet action title follows selected slot')
end
hover(0) -- report's simple-hover control
hover(1)
local expected=assert(C_TooltipInfo.GetSpellByID(id))
local actual=assert(C_TooltipInfo.GetPetAction(SLOT))
assert(actual.id==id and #actual.lines==#expected.lines)
for index,line in ipairs(expected.lines) do
    assert(actual.lines[index].leftText==line.leftText)
end
assert(GameTooltip:NumLines()>=2, 'rich hover displays more than the simple title')
assert(C_TooltipInfo.GetPetAction(3)==nil, 'unsupplied action has no spell tooltip')
