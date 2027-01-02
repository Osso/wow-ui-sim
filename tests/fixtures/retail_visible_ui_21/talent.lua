A_Admin.SetPlayerClass(2); A_Admin.SetSpec(2); A_Admin.ResetTalents(); tick()
PlayerSpellsUtil.ToggleClassTalentFrame(); tick()
local f=PlayerSpellsFrame.TalentsFrame; local config=f:GetConfigID(); local tree=f:GetTalentTreeID()
local used={}
for i=1,2 do
    local candidate
    for _,node in ipairs(C_Traits.GetTreeNodes(tree)) do
        local b=f:GetTalentButtonByNodeID(node)
        if b and b:IsVisible() and not used[node] and b:GetNodeInfo().type~=Enum.TraitNodeType.Selection and b:CanPurchaseRank() and b:GetNodeInfo().ranksPurchased==0 then
            local costs=C_Traits.GetNodeCost(config,node)
            if costs[1] and (costs[1].ID==f.treeCurrencyInfo[1].traitCurrencyID or costs[1].ID==f.treeCurrencyInfo[2].traitCurrencyID) then candidate=b; break end
        end
    end
    assert(candidate,'purchase-ready node '..i); local node=candidate:GetNodeID(); used[node]=true
    candidate:Click('LeftButton'); tick(); assert(f.ApplyButton:IsEnabled() and C_Traits.GetNodeInfo(config,node).ranksPurchased==1)
    f.ApplyButton:Click(); tick(); assert(not C_Traits.ConfigHasStagedChanges(config) and f.ResetButton:IsEnabled())
    f.ResetButton:OpenMenu(); tick(); row(TALENT_FRAME_RESET_BUTTON_DROPDOWN_ALL):Click(); tick()
    assert(C_Traits.GetNodeInfo(config,node).ranksPurchased==0 and C_Traits.ConfigHasStagedChanges(config))
    f.ApplyButton:Click(); tick(); assert(not C_Traits.ConfigHasStagedChanges(config))
end
