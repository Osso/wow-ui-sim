A_Admin.SetManualClock(100)
A_Admin.ClearBags()
A_Admin.ClearItemUpgradeEligibility()
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.ItemUpgrade)
local function selectItem(equipped)
    if equipped then A_Admin.EquipItem(slot, id) else A_Admin.AddBagItem(0, 2, id, 1) end
    local loc = equipped and ItemLocation:CreateFromEquipmentSlot(slot) or ItemLocation:CreateFromBagAndSlot(0,2)
    A_Admin.SetItemUpgradePreview(id, string.format([==[{"currentItemLevel":%d,"isPvpItemLevel":false,"info":{"iconID":%d,"name":"%s","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":200,"maxItemLevel":204,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":4,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]==], level, icon, name))
    A_Admin.SetItemUpgradeEligibility(loc, true)
    assert(C_ItemUpgrade.CanUpgradeItem(loc) and C_Item.GetItemID(loc) == id)
    local panel = ItemUpgradeFrame
    assert(panel:IsVisible() and panel.UpgradeItemButton:IsVisible())
    panel.UpgradeItemButton:Click('LeftButton')
    A_Admin.AdvanceTime(.4)
    assert(EquipmentFlyoutFrame:IsVisible())
    local selected
    for _, b in ipairs(EquipmentFlyoutFrame.buttons or {}) do
        if b:IsVisible() then
            local l = b:GetItemLocation()
            if l and C_Item.GetItemID(l) == id and (equipped and l.equipmentSlotIndex == slot or not equipped and l.bagID == 0 and l.slotIndex == 2) then selected = b; break end
        end
    end
    assert(selected and selected:IsEnabled(), 'missing eligible flyout row for '..name)
    A_Admin.SetMouseOverFrame(selected)
    assert(selected:IsMouseOver())
    selected:GetScript('OnEnter')(selected, true)
    assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText():find(itemName, 1, true))
    selected:Click('LeftButton')
    A_Admin.AdvanceTime(.5)
    assert(not EquipmentFlyoutFrame:IsVisible())
    assert(panel.ItemInfo.ItemName:IsVisible() and panel.ItemInfo.ItemName:GetText():find(name, 1, true), 'missing selection for '..name)
    assert(C_ItemUpgrade.GetItemUpgradeCurrentLevel() == level and panel.UpgradeButton:IsEnabled())
    assert(C_ItemUpgrade.GetItemHyperlink() == C_Item.GetItemLink(loc))
    C_ItemUpgrade.ClearItemUpgrade()
    if equipped then A_Admin.UnequipItem(slot) else A_Admin.RemoveBagItem(0,2) end
end
selectItem(false)
selectItem(true)
