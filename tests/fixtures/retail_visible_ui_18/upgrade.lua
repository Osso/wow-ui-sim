A_Admin.SetManualClock(100)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.ItemUpgrade)
A_Admin.SetItemLocationInputs(16, false, {})
local function bagButton(slot)
    local b = EnumerateFrames()
    while b do
        if b:IsVisible() and b.GetBagID and b.GetItemLocation and b:GetBagID() == 0 and b:GetID() == slot then return b end
        b = EnumerateFrames(b)
    end
    error('Missing original bag button')
end
local function selectItem(slot, id, level, name, icon)
    A_Admin.AddBagItem(0, slot, id, 1)
    A_Admin.SetItemUpgradePreview(id, string.format([==[{"currentItemLevel":%d,"isPvpItemLevel":false,"info":{"iconID":%d,"name":"%s","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":200,"maxItemLevel":204,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":4,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]==], level, icon, name))
    A_Admin.SetItemUpgradeEligibility({bagID = 0, slotIndex = slot}, true)
    OpenBackpack()
    A_Admin.AdvanceTime(.4)
    local panel = ItemUpgradeFrame
    local button = panel.UpgradeItemButton
    assert(panel:IsVisible() and button:IsEnabled())
    local b = bagButton(slot)
    b:GetScript('OnDragStart')(b)
    assert(select(2, GetCursorInfo()) == id)
    button:Click('LeftButton')
    assert(not GetCursorInfo() and C_Container.GetContainerItemID(0, slot) == id)
    assert(panel.ItemInfo.ItemName:IsVisible() and panel.ItemInfo.ItemName:GetText():find(name, 1, true))
    assert(C_ItemUpgrade.GetItemUpgradeCurrentLevel() == level)
end
selectItem(2, 19019, 200, 'Audit Thunderfury', 135349)
selectItem(3, 6948, 203, 'Audit Hearthstone', 134414)
