A_Admin.ClearBags()
A_Admin.AddBagItem(0, 2, item, 1)
local iconPath = ([[Interface\Icons\INV_Misc_Gem_%02d]]):format(gem)
A_Admin.SetItemTooltipSocketProjection(0, 2, {{socketType=kind, gemIcon=iconPath}})
A_Admin.SetItemLocationInputs(16, false, {})
local id = item
local loc = ItemLocation:CreateFromBagAndSlot(0,2)
local name, _, _, level = C_Item.GetItemInfo(id)
local icon = assert(C_Item.GetItemIconByID(id))
local upgraded = level + increase
A_Admin.SetItemUpgradeEligibility(loc,true)
A_Admin.SetItemUpgradePreview(id,string.format([=[{"currentItemLevel":%d,"isPvpItemLevel":false,"info":{"iconID":%d,"name":"%s","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":%d,"maxItemLevel":%d,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":%d,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]=],level,icon,name,level,upgraded,increase))
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemUpgrade)
local panel = ItemUpgradeFrame; tick()
assert(panel:IsVisible()); panel.UpgradeItemButton:Click('LeftButton'); tick()
assert(EquipmentFlyoutFrame:IsVisible())
local choice
for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
    if button:IsVisible() then
        local item = button:GetItemLocation()
        if item and item.bagID == 0 and item.slotIndex == 2 then choice = button; break end
    end
end
assert(choice and choice:IsEnabled()); choice:Click('LeftButton'); tick()
assert(panel.UpgradeButton:IsEnabled())
assert(C_ItemUpgrade.GetItemHyperlink() == C_Item.GetItemLink(loc))

panel.UpgradeButton:Click(); tick()
assert(StaticPopup_FindVisible('CONFIRM_UPGRADE_ITEM')):GetButton1():Click(); A_Admin.AdvanceTime(9)
assert(C_ItemUpgrade.GetItemUpgradeCurrentLevel()==upgraded)
local originalTip = C_TooltipInfo.GetBagItem(0, 2)
assert(originalTip.lines[2].leftText == ITEM_LEVEL:format(upgraded))
HideUIPanel(panel)
tick()
local function hover(button)
    GameTooltip:Hide()
    GameTooltip:ClearHandlerInfo()
    GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button)
    tick()
    assert(GameTooltip:IsVisible(), 'item tooltip is not visible')
    return assert(GameTooltip:GetPrimaryTooltipData())
end
