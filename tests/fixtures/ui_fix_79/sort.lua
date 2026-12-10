local function assert_order(list, get_row, expected)
    local visible = {}
    for _, line in list.ScrollBox:EnumerateFrames() do
        if line:IsVisible() and line.rowData then visible[#visible + 1] = line end
    end
    table.sort(visible, function(a, b) return a:GetTop() > b:GetTop() end)
    assert(#visible == #expected, 'wrong visible row count')
    for i, match in ipairs(expected) do
        local row = visible[i].rowData
        local api = assert(get_row(i))
        assert(row.auctionID == match[1] and row.buyoutAmount == match[2],
            ('wrong visible row %d: %d at %d; expected %d at %d'):format(i, row.auctionID, row.buyoutAmount, unpack(match)))
        assert(api.auctionID == match[1] and api.buyoutAmount == match[2], 'wrong API row ' .. i)
    end
end

local function check_sort(root, list, get_row, ascending)
    assert(root:IsVisible() and list:IsVisible())
    local header = assert(find_visible(function(f)
        return f.owner == root and f.sortOrder == Enum.AuctionHouseSortOrder.Buyout and f:IsObjectType('Button')
    end))
    assert(header:IsEnabled())
    header:Click(); tick(); assert_order(list, get_row, ascending)
    header:Click(); tick(); assert_order(list, get_row, {ascending[3], ascending[2], ascending[1]})
end

ShowAuctionHouseFrame(); tick()
assert(C_AddOns.IsAddOnLoaded('Blizzard_AuctionHouseUI'))
A_Admin.ClearOwnedAuctions(); A_Admin.ClearAuctionBids()
local band = Enum.AuctionHouseTimeLeftBand.Medium
for i, price in ipairs({7900, 1100, 4500}) do
    A_Admin.AddOwnedAuction(100+i, 1728, 29, 1, price-100, price, Enum.AuctionStatus.Active, band, 1800)
end
for i, price in ipairs({1500, 8300, 3200}) do
    A_Admin.AddAuctionBid(200+i, 2852, 4, 1, price-100, price, band, 1800, UnitGUID('player'))
end
AuctionHouseFrame.AuctionsTab:Click(); tick()
local root = AuctionHouseFrame.AuctionsFrame
check_sort(root, root.AllAuctionsList, C_AuctionHouse.GetOwnedAuctionInfo, {{102,1100},{103,4500},{101,7900}})
root.BidsTab:Click(); tick()
check_sort(root, root.BidsList, C_AuctionHouse.GetBidInfo, {{201,1500},{203,3200},{202,8300}})
