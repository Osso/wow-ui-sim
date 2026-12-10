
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
