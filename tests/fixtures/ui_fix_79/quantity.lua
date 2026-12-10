for _, sample in ipairs({{2840, 3}, {2835, 7}}) do
    local id, count = unpack(sample)
    A_Admin.ClearBags(); A_Admin.ClearOwnedAuctions(); A_Admin.ClearAuctionCommoditySearchResults()
    A_Admin.SetMoney(500000); A_Admin.AddBagItem(0, 2, id, count)
    ShowAuctionHouseFrame(); tick()
    local auction = AuctionHouseFrame
    assert(C_AddOns.IsAddOnLoaded('Blizzard_AuctionHouseUI'))
    auction.SellTab:Click(); OpenBackpack(); tick()
    local bag = assert(find_visible(function(f) return f.GetBagID and f:GetBagID() == 0 and f:GetID() == 2 end))
    bag:Click('RightButton'); tick()
    local sell = auction.CommoditiesSellFrame
    assert(sell:IsVisible() and sell:GetItem():IsValid())
    assert(C_Container.GetContainerItemInfo(0, 2).stackCount == count)
    sell.QuantityInput.MaxButton:Click(); tick()
    assert(sell:GetQuantity() == count and tonumber(sell.QuantityInput.InputBox:GetText()) == count,
        ('item %d: Max gave %d, carried %d'):format(id, sell:GetQuantity(), count))
    assert(sell.PostButton:IsEnabled())
    close_auction()
end
