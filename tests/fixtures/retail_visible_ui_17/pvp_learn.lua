local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.SetPvpTalentUiAvailability(true, '')
A_Admin.SetPvpTalentInfo(123, 'Audit First Talent', 135920, false, true, 1001, true, true, false, false, nil, 2, 3)
A_Admin.SetPvpTalentInfo(456, 'Audit Second Talent', 135921, false, true, 1002, true, true, false, false, nil, 4, 5)
A_Admin.SetSelectedPvpTalentIDs({})
for i = 1, 3 do A_Admin.SetPvpTalentSlotInfo(i, true, 60, {123, 456}) end
PlayerSpellsUtil.ToggleClassTalentFrame()
A_Admin.AdvanceTime(.3)
local f = PlayerSpellsFrame.TalentsFrame
local slot = f.PvPTalentSlotTray.TalentSlot1
local list = f.PvPTalentList
for _, id in ipairs({123, 456}) do
    assert(slot:IsVisible() and slot:IsEnabled())
    slot:Click()
    A_Admin.AdvanceTime(.3)
    local selected
    list.ScrollBox:ForEachFrame(function(b) if b.talentID == id and b:IsVisible() then selected = b end end)
    assert(selected and selected:IsEnabled())
    selected:Click()
    A_Admin.AdvanceTime(.5)
    assert(not list:IsVisible() and slot:GetSelectedTalent() == id)
    assert(C_SpecializationInfo.GetPvpTalentSlotInfo(1).selectedTalentID == id)
end
