A_Admin.SetManualClock(100)
A_Admin.SetPvpTalentUiAvailability(true, '')
A_Admin.SetPvpTalentInfo(123, 'Audit First Talent', 135920, false, true, 1001, true, true, false, false, nil, 2, 3)
A_Admin.SetPvpTalentInfo(456, 'Audit Second Talent', 135921, false, true, 1002, true, true, false, false, nil, 4, 5)
A_Admin.SetSelectedPvpTalentIDs({})
for i = 1, 3 do A_Admin.SetPvpTalentSlotInfo(i, true, 60, {123, 456}) end
PlayerSpellsUtil.ToggleClassTalentFrame()
A_Admin.AdvanceTime(.3)
local talents = PlayerSpellsFrame.TalentsFrame
local slot = talents.PvPTalentSlotTray.TalentSlot1
assert(slot:IsVisible() and slot:IsEnabled())
slot:Click()
A_Admin.AdvanceTime(.3)
local box = ChatFrame1.editBox or ChatFrame1EditBox
ChatFrameUtil.ActivateChat(box)
local function insert(id, label)
    box:SetText('Audit link: ')
    local button
    talents.PvPTalentList.ScrollBox:ForEachFrame(function(row)
        if row.talentID == id and row:IsVisible() then button = row end
    end)
    assert(button and button:IsEnabled() and box:HasFocus())
    A_Admin.SetShiftKeyDown(true)
    button:Click('LeftButton')
    A_Admin.SetShiftKeyDown(false)
    local text = box:GetText()
    assert(text:find('|Hpvptal:' .. id .. '|h', 1, true) and text:find('[' .. label .. ']', 1, true), text)
    assert(not slot:GetSelectedTalent() and talents.PvPTalentList:IsVisible())
end
insert(123, 'Audit First Talent')
insert(456, 'Audit Second Talent')
