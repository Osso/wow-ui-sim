A_Admin.ClearBags()
A_Admin.AddBagItem(0, 1, 2840, 3)
A_Admin.AddBagItem(0, 2, 2835, 5)
for _, case in ipairs({
    {'{"currencies":[2032],"baseItems":[2840],"modifierItems":[2840],"legendaryItems":[2840,2835],"maxLevelItems":[2835]}', 1, 1, 1, false},
    {'{"currencies":[2032,2245],"baseItems":[2840,2835],"modifierItems":[2840,2835],"legendaryItems":[2840,2835],"maxLevelItems":[2840,2835]}', 2, 2, 2, true},
}) do
    A_Admin.SetRuneforgeAvailability(case[1])
    A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED', false)
    local f = RuneforgeFrame
    assert(f:IsVisible())
    assert(f:GetNumAvailableModifierTypes() == case[3])
    local count = 0
    for row in f.CurrencyDisplay.currencyFramePool:EnumerateActive() do
        assert(row:IsVisible())
        count = count + 1
    end
    assert(count == case[2])
    local results = {}
    local settings = f.CraftingFrame.flyoutTypeToSettings[RuneforgeUtil.FlyoutType.BaseItem]
    f.CraftingFrame:GetRuneforgeFlyoutItemsCallback(settings.filterFunction, results)
    count = 0
    for _ in pairs(results) do count = count + 1 end
    assert(count == case[4])
    assert(f:HasOnlyMaxLevelRuneforgeLegendaries() == case[5])
    local first = ItemLocation:CreateFromBagAndSlot(0, 1)
    local second = ItemLocation:CreateFromBagAndSlot(0, 2)
    assert(RuneforgeUtil.IsUpgradeableRuneforgeLegendary(first) == not case[5])
    assert(not RuneforgeUtil.IsUpgradeableRuneforgeLegendary(second))
    HideUIPanel(f)
end
A_Admin.SetRuneforgeAvailability('{"currencies":[2032],"legendaryItems":[2835],"maxLevelItems":[]}')
A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED', true)
assert(RuneforgeUtil.IsUpgradeableRuneforgeLegendary(ItemLocation:CreateFromBagAndSlot(0, 2)))
assert(not RuneforgeUtil.IsUpgradeableRuneforgeLegendary(ItemLocation:CreateFromBagAndSlot(0, 1)))
HideUIPanel(RuneforgeFrame)
