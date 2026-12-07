local tier, firstID, secondID = ...
local button = CreateFrame('Button', 'Lfg75LinkReward', UIParent, 'LFGRewardsLootTemplate')
button.dungeonID = 1203
button.shortageIndex = tier
SetModifiedClick('CHATLINK', 'SHIFT')
local box = ChatFrame1.editBox or ChatFrame1EditBox
ChatFrameUtil.ActivateChat(box)
A_Admin.SetShiftKeyDown(true)
for index, id in ipairs({firstID, secondID}) do
    box:SetText('Audit reward: ')
    button:SetID(index)
    button:Click('LeftButton')
    assert(box:GetText():find('|Hitem:' .. id, 1, true), box:GetText())
end
A_Admin.SetShiftKeyDown(false)
