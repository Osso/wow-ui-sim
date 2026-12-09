assert(GetNumQuestChoices() == 3)
QuestInfo_Display(QUEST_TEMPLATE_REWARD, QuestRewardScrollChildFrame, QuestFrameCompleteQuestButton, QuestFrame_GetMaterial())
local shown = {}
for _, row in ipairs(QuestInfoFrame.rewardsFrame.activeRewardElements) do
    if row:IsShown() and row.type == 'choice' then
        shown[row:GetID()] = row
    end
end
assert(shown[1] and shown[1].objectType ~= 'currency', 'first mixed choice must not be a currency')
local scaled, unscaled = assert(shown[2]), assert(shown[3])
assert(scaled.currencyInfo.currencyID == 3468 and unscaled.currencyInfo.currencyID == 515)
assert(scaled.Count:GetText() == '3' and unscaled.Count:GetText() == '350',
    ('original mixed reward counts: %s and %s'):format(scaled.Count:GetText(), unscaled.Count:GetText()))
local function assertFixed(index, expectedBase, expectedBonus, expectedTotal)
    local row = assert(C_QuestOffer.GetQuestRewardCurrencyInfo('reward', index))
    assert(row.baseRewardAmount == expectedBase and row.bonusRewardAmount == expectedBonus and row.totalRewardAmount == expectedTotal,
        ('fixed reward at %d: %d/%d/%d'):format(index, row.baseRewardAmount, row.bonusRewardAmount, row.totalRewardAmount))
end
assertFixed(2, 1, 1, 3)
assertFixed(3, 150, 150, 300)
local honor = assert(C_QuestOffer.GetQuestRewardCurrencyInfo('reward', 4))
assert(honor.currencyID == 1792 and honor.texture == nil)
assert(C_QuestOffer.GetQuestRewardCurrencyInfo('reward', 5) == nil)
assert(C_QuestOffer.GetQuestRewardCurrencyInfo('choice', 1) == nil)
