A_Admin.ClearInbox()
A_Admin.ClearAuctionBrowseResults()
A_Admin.ClearAuctionItemSearchResults()
A_Admin.SetMoney(500000)
A_Admin.AddAuctionBrowseResult(1728,29,2500,2,false,7001)
A_Admin.AddAuctionItemSearchResult(1728,29,101,1,1000,1100,2500,1,1800,'SellerOne')
A_Admin.AddAuctionItemSearchResult(1728,29,102,2,1200,1300,2700,2,3600,'SellerTwo')
ShowAuctionHouseFrame(); tick()
AuctionHouseFrame.SearchBar.SearchButton:Click(); tick()
local function clickRow(matches)
    local frame = EnumerateFrames()
    while frame do
        if frame:IsVisible() and frame.rowData and frame.Click and matches(frame.rowData) then
            frame:Click('LeftButton'); tick(); return
        end
        frame = EnumerateFrames(frame)
    end
    error('visible original auction row is missing')
end
clickRow(function(row) return row.itemKey and row.itemKey.itemID == 1728 end)
local function openBuyout()
    clickRow(function(row) return row.auctionID == id end)
    local button = AuctionHouseFrame.ItemBuyFrame.BuyoutFrame.BuyoutButton
    assert(button:IsVisible() and button:IsEnabled())
    button:Click()
    return assert(StaticPopup_FindVisible('BUYOUT_AUCTION'))
end
local function assertPurchased(dialog)
    assert(not dialog:IsVisible() and GetMoney() == 0 and GetInboxNumItems() == 1,
        'successful buyout did not settle and close: '..id)
end
