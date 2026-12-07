local observed = {}
for _, offer in ipairs({{159, 25, 3}, {2840, 125, 8}}) do
    local item, price, partial = unpack(offer)
    A_Admin.ClearBags()
    local balance = 1000000
    A_Admin.SetMoney(balance)
    A_Admin.SetMerchantItems({item})
    A_Admin.SetMerchantOfferCost(1, price, {}, {})
    for bagID = 0, 4 do
        for slot = 1, C_Container.GetContainerNumSlots(bagID) do
            if bagID == 0 and slot == 2 then
                A_Admin.AddBagItem(bagID, slot, item, partial)
            else
                A_Admin.AddBagItem(bagID, slot, 6948, 1)
            end
        end
        assert(C_Container.GetContainerNumFreeSlots(bagID) == 0)
    end
    OpenBackpack(); tick()
    A_Admin.OpenMerchant(false); tick()
    local button = MerchantItem1ItemButton
    assert(MerchantFrame:IsVisible() and button:IsVisible() and button:IsEnabled())
    assert(tonumber(bag(2).Count:GetText()) == partial)
    button:Click('RightButton'); tick()
    observed[#observed + 1] = ("%d:%d:%s"):format(item, balance - GetMoney(), bag(2).Count:GetText())
    HideUIPanel(MerchantFrame); CloseBackpack(); tick()
end
local actual = table.concat(observed, ', ')
assert(actual == '159:25:4, 2840:125:9', 'item:debit:bag badge = ' .. actual)
