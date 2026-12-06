assert(debug.getinfo(ItemButtonUtil.GetItemContextMatchResultForItem,'S').source:find('ItemUtil.lua',1,true))
A_Admin.ClearBags()
A_Admin.SetItemLocationInputs(200, true, {})
A_Admin.AddBagItem(0, 1, 6948, 1)
A_Admin.AddBagItem(0, 2, 159, 1)
local a = ItemLocation:CreateFromBagAndSlot(0, 1)
local b = ItemLocation:CreateFromBagAndSlot(0, 2)
local match = ItemButtonUtil.ItemContextMatchResult
local check = ItemButtonUtil.GetItemContextMatchResultForItem
A_Admin.SetSpellItemConditionMatch(1719, a, true)
A_Admin.SetSpellItemConditionMatch(20154, b, true)
for _, scenario in ipairs({{1719, a, b}, {20154, b, a}}) do
    A_Admin.SetPendingTargetSpell(scenario[1], false, false, false, true)
    assert(check(scenario[2]) == match.Match and check(scenario[3]) == match.Mismatch, 'spell condition')
end
SpellStopTargeting()
for _, accepted in ipairs({6948,159}) do
    A_Admin.SetItemInteractionScenario(Enum.UIItemInteractionType.ItemConversion,{accepted},1,901,
        '{"titleText":"Conversion","buttonText":"Convert","description":"Select an item"}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemInteraction)
    assert(ItemInteractionFrame:IsVisible())
    assert(check(a) == (accepted == 6948 and match.Match or match.Mismatch))
    assert(check(b) == (accepted == 159 and match.Match or match.Mismatch))
    HideUIPanel(ItemInteractionFrame)
end
