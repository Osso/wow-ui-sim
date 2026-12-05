A_Admin.ClearBags()
A_Admin.AddBagItem(0, 1, 2840, 1)
A_Admin.AddBagItem(0, 2, 2835, 1)
A_Admin.AddBagItem(0, 3, 2770, 1)
A_Admin.SetRuneforgeAvailability([[{
 "currencies":[2032], "baseItems":[2840,2835], "legendaryItems":[2840,2835],
 "baseCosts":{"2840":[{"currencyID":2032,"amount":11}],"2835":[{"currencyID":2032,"amount":23}]},
 "upgradeOffers":[{"legendaryItemId":2840,"upgradeItemId":2770,"costs":[{"currencyID":2032,"amount":31}]},
 {"legendaryItemId":2835,"upgradeItemId":2840,"costs":[{"currencyID":2032,"amount":47}]}],
 "powers":{"501":{"runeforgePowerID":501,"state":0,"name":"Power A","descriptionSpellID":35395,"description":"Description A","iconFileID":135891,"matchesSpec":true,"matchesCovenant":true,"slots":["Head"]},
 "502":{"runeforgePowerID":502,"state":1,"name":"Power B","descriptionSpellID":20271,"description":"Description B","iconFileID":135959,"matchesSpec":false,"matchesCovenant":true,"slots":["Hands","Feet"]}}
}]])
A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED', false)
local f = RuneforgeFrame
assert(f:IsVisible())
local craft = f.CraftingFrame
-- Use the original slot's location setter to supply a selection without triggering
-- the unrelated preview and craft-description producers on BaseItemChanged.
for _, case in ipairs({{1, 11}, {2, 23}}) do
    craft.BaseItemSlot:SetItemLocation(ItemLocation:CreateFromBagAndSlot(0, case[1]))
    local cost = f:GetCost()
    assert(#cost == 1 and cost[1].currencyID == 2032 and cost[1].amount == case[2])
end
craft.BaseItemSlot:SetItemLocation(nil)
HideUIPanel(f)
A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED', true)
for _, case in ipairs({{1, 3, 2, 31}, {2, 1, 3, 47}}) do
    craft.BaseItemSlot:SetItemLocation(ItemLocation:CreateFromBagAndSlot(0, case[1]))
    local upgrade = ItemLocation:CreateFromBagAndSlot(0, case[2])
    local invalid = ItemLocation:CreateFromBagAndSlot(0, case[3])
    assert(f:IsUpgradeItemValidForRuneforgeLegendary(upgrade))
    assert(not f:IsUpgradeItemValidForRuneforgeLegendary(invalid))
    craft.UpgradeItemSlot:SetItemLocation(upgrade)
    local cost = f:GetCost()
    assert(#cost == 1 and cost[1].currencyID == 2032 and cost[1].amount == case[4])
end
craft.UpgradeItemSlot:SetItemLocation(nil)
craft.BaseItemSlot:SetItemLocation(nil)
for _, case in ipairs({{501, 135891, false, 'Head'}, {502, 135959, true, 'Hands,Feet'}}) do
    local button = CreateFrame('Button', nil, f, 'RuneforgePowerButtonTemplate')
    button:SetPowerID(case[1])
    assert(button.Icon:GetTexture() == case[2])
    assert(button.Icon:IsDesaturated() == case[3])
    button:OnEnter()
    assert(table.concat(button.slotNames, ',') == case[4])
    button:OnLeave()
    button:Hide()
end
HideUIPanel(f)
