for _, sample in ipairs({{1728, 29}, {2852, 4}}) do
    local id, level = unpack(sample)
    market(id, level, 2)
    A_Admin.ClearOwnedAuctions()
    local band = Enum.AuctionHouseTimeLeftBand.Medium
    A_Admin.AddOwnedAuction(101, id, level, 1, 1100, 2500, Enum.AuctionStatus.Active, band, 1800)
    A_Admin.AddAuctionItemSearchResult(id, level, 101, 1, 1000, 1100, 2500, band, 1800, 'player')
    A_Admin.AddAuctionItemSearchResult(id, level, 102, 1, 2000, 2100, 3500, band, 1800, 'OtherSeller')
    local list = open_listing(browse(id))
    local buy = AuctionHouseFrame.ItemBuyFrame
    for _, number in ipairs({101, 102}) do
        local line = listing(list, function(d) return d.auctionID == number end)
        line:Click('LeftButton'); tick(); hover_line(line)
        local owned = number == 101
        local seller = owned and GREEN_FONT_COLOR:WrapTextInColorCode(AUCTION_HOUSE_SELLER_YOU) or 'OtherSeller'
        assert(tooltip_has(AUCTION_HOUSE_TOOLTIP_SELLER_FORMAT:format(seller)), 'wrong seller for ' .. number)
        assert(line:GetRowData().auctionID == number)
        local bid, buyout = buy.BidFrame.BidButton, buy.BuyoutFrame.BuyoutButton
        assert(bid:IsVisible() and buyout:IsVisible())
        assert(bid:IsEnabled() == not owned and buyout:IsEnabled() == not owned,
            ('item %d auction %d: wrong bid/buyout controls'):format(id, number))
        line:OnLineLeave()
    end
    close_auction()
end
