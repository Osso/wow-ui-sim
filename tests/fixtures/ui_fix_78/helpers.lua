
local function find_visible(predicate)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and predicate(f) then return f end
        f = EnumerateFrames(f)
    end
end
local function listing(list, predicate)
    return assert(find_visible(function(f)
        if not (f.GetItemList and f.GetRowData and f.OnLineEnter) then return false end
        local data = f:GetRowData()
        return f:GetItemList() == list and data and predicate(data)
    end), 'visible auction row missing')
end
local function market(id, level, quantity)
    A_Admin.ClearAuctionBrowseResults(); A_Admin.ClearAuctionItemSearchResults(); A_Admin.SetMoney(500000)
    A_Admin.AddAuctionBrowseResult(id, level, 2200, quantity, false, 7001)
end
local function browse(id)
    ShowAuctionHouseFrame(); tick(); AuctionHouseFrame.SearchBar.SearchButton:Click(); tick()
    assert(C_AddOns.IsAddOnLoaded('Blizzard_AuctionHouseUI'))
    return listing(AuctionHouseFrame.BrowseResultsFrame.ItemList, function(d) return d.itemKey and d.itemKey.itemID == id end)
end
local function open_listing(line)
    line:Click('LeftButton'); tick()
    assert(AuctionHouseFrame.ItemBuyFrame:IsVisible())
    return AuctionHouseFrame.ItemBuyFrame.ItemList
end
local function close_auction()
    GameTooltip:Hide(); CloseAllBags(); HideUIPanel(AuctionHouseFrame); tick()
end
local function hover_line(line)
    GameTooltip:Hide(); A_Admin.SetMouseOverFrame(line); line:OnLineEnter(); tick()
    assert(GameTooltip:IsVisible())
end
