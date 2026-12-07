local button = CreateFrame('Frame', 'Lfg75ReadyReward', UIParent, 'LFGDungeonReadyRewardTemplate')
for tier, id in ipairs({6948, 159}) do
    button.texture:SetTexture(134400)
    LFGDungeonReadyDialogReward_SetReward(button, 1203, 1, 'shortage', tier)
    local expectedIcon = C_Item.GetItemIconByID(id)
    assert(expectedIcon and expectedIcon ~= 134400)
    assert(button:IsShown() and button.texture:GetTexture() == expectedIcon)
end
