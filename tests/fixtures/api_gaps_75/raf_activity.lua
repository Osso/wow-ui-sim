local acceptance, id, expected, claim = ...
local row = CreateFrame('Frame', nil, UIParent)
local button = CreateFrame('Button', nil, row, 'RecruitActivityButtonTemplate')
local states = Enum.RafRecruitActivityState
button:Setup({activityID=id, rewardQuestID=0, state=states.Complete},
    {acceptanceID=acceptance, nameText='Audit Recruit', subStatus=Enum.RafRecruitSubStatus.Active})
if claim then
    button:Click('LeftButton')
    A_Admin.AdvanceTime(0.4)
    assert(button.activityInfo.state == expected)
else
    button.questName = 'Audit Quest'
    button:GetScript('OnEnter')(button)
    assert(EmbeddedItemTooltip:IsShown())
    assert(EmbeddedItemTooltip:GetLeftLine(3):GetText() == expected)
    EmbeddedItemTooltip:Hide()
end
