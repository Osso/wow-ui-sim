A_Admin.SetManualClock(100)
local weapon = C_Item.GetItemNameByID(WEAPON)
assert(type(weapon) == 'string' and weapon ~= '' and weapon ~= 'Unknown')
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
SetCVar('instantQuestText', 1)
A_Admin.AdvanceTime(.4)
local function hover(button)
    assert(button and button:IsVisible(), 'original quest button visible')
    GameTooltip:Hide()
    GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true)
    A_Admin.AdvanceTime(.4)
    assert(GameTooltip:IsVisible(), 'original quest item hover must show tooltip')
    return GameTooltip:GetLeftLine(1):GetText()
end

-- Reward control: same original NPC, same Copper Bar catalog item.
A_Admin.SetQuestLogEntry(80001, 'Audit reward quest', true)
A_Admin.SetQuestLogRewardItems(80001, {{name='Copper Bar', texture='Interface\\Icons\\INV_Ingot_02', count=8, quality=1, isUsable=true, itemID=2840}})
A_Admin.OpenMultiQuestNpc()
SelectActiveQuest(1)
A_Admin.AdvanceTime(.4)
local reward
for i=1,20 do
    local button=_G['QuestInfoRewardsFrameQuestInfoItem'..i]
    if button and button:IsVisible() and button.type=='reward' then reward=button; break end
end
if not reward then
    for _,button in ipairs({QuestInfoRewardsFrame:GetChildren()}) do
        if button:IsVisible() and button.type=='reward' and button.objectType=='item' then reward=button; break end
    end
end
assert(hover(reward)=='Copper Bar', 'reward tooltip remains populated')
assert(C_TooltipInfo.GetQuestItem('required', INDEX)==nil, 'reward dialog is not a requirement source')
A_Admin.CloseQuestNpc()

A_Admin.OpenMultiQuestNpc()
assert(A_Admin.SetQuestProgressRequirements(80000, {money=234567, hideRequiredItems=false, text='Bring the requested supplies.', items={
    {name='Copper Bar', texture='Interface\\Icons\\INV_Ingot_02', requiredAmount=4, hidden=false},
    {name=weapon, texture='Interface\\Icons\\INV_Sword_11', requiredAmount=1, hidden=false},
}, currencies={}, portraitDisplayID=0, portraitName='', portraitText=''}))
SelectActiveQuest(2)
A_Admin.AdvanceTime(.4)
assert(GetQuestID()==80000 and QuestFrameProgressPanel:IsVisible())
local name, amount = ({'Copper Bar', weapon})[INDEX], ({4,1})[INDEX]
local button = _G['QuestProgressItem'..INDEX]
local rowName, _, count = GetQuestItemInfo('required', INDEX)
assert(rowName==name and count==amount and button.objectType=='item' and button.type=='required' and button:GetID()==INDEX)
assert(hover(button)==name, 'required item title follows the selected requirement')
local data=assert(C_TooltipInfo.GetQuestItem('required', INDEX))
assert(data.lines[1].leftText==name and data.id==({2840,WEAPON})[INDEX])
assert(C_TooltipInfo.GetQuestItem('required', 3)==nil, 'out-of-range row has no tooltip')
A_Admin.CloseQuestNpc()
assert(C_TooltipInfo.GetQuestItem('required', INDEX)==nil, 'closed dialog has no required item tooltip')
