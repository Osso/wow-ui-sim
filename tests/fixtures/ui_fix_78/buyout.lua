
local errors = {}
for _, sample in ipairs({{1728,29},{2852,4}}) do
    local id,level=unpack(sample)
    market(id,level,2)
    A_Admin.AddAuctionItemSearchResult(id,level,201,1,1000,1100,0,1,1800,'BidOnly')
    A_Admin.AddAuctionItemSearchResult(id,level,202,1,1200,1300,3000,2,3600,'Instant')
    local list = open_listing(browse(id))
    for _, aid in ipairs({201,202}) do
        local line = listing(list,function(d) return d.auctionID == aid end)
        local cell = assert(find_visible(function(f) return f:GetParent() == line and f.Populate == AuctionHouseTableCellBuyoutMixin.Populate end))
        local shown = cell.MoneyDisplay:IsVisible()
        local expected = aid == 202
        if shown ~= expected or (expected and cell.MoneyDisplay:GetAmount() ~= 3000) then
            errors[#errors+1] = id..'/'..aid..': '..tostring(shown)..' amount '..cell.MoneyDisplay:GetAmount()
        end
        assert(line:GetRowData().bidAmount == (expected and 1300 or 1100))
    end
    close_auction()
end
assert(#errors == 0, table.concat(errors, '; '))

-- R88h263 preservation: a supplied numeric zero is not necessarily absent.
for _, sample in ipairs({{1728,29},{2852,4}}) do
    local id,level=unpack(sample)
    market(id,level,2)
    A_Admin.AddAuctionItemSearchResult(id,level,301,1,nil,0,0,1,1800,'ExplicitZero')
    A_Admin.AddAuctionItemSearchResult(id,level,302,1,0,nil,3000,2,3600,'BuyoutOnly')
    local list = open_listing(browse(id))
    local zero = listing(list,function(d) return d.auctionID == 301 end)
    local positive = listing(list,function(d) return d.auctionID == 302 end)
    local zeroCell = assert(find_visible(function(f) return f:GetParent() == zero and f.Populate == AuctionHouseTableCellBuyoutMixin.Populate end))
    assert(zeroCell.MoneyDisplay:IsVisible() and zeroCell.MoneyDisplay:GetAmount() == 0)
    assert(zero:GetRowData().minBid == nil and zero:GetRowData().bidAmount == 0)
    assert(positive:GetRowData().minBid == 0 and positive:GetRowData().bidAmount == nil and positive:GetRowData().buyoutAmount == 3000)
    close_auction()
end
