for _, sample in ipairs({{1728, 77, 'weapon'}, {221125, 620, 'armor'}, {1728, 61, 'weapon'}}) do
    local id, level, category = unpack(sample)
    market(id, level, 1)
    ShowAuctionHouseFrame(); tick()
    assert(C_AddOns.IsAddOnLoaded('Blizzard_AuctionHouseUI'))
    local auction = AuctionHouseFrame
    auction.BuyTab:Click(); tick()
    local selector = assert(find_visible(function(f)
        local text = f.Text and f.Text:GetText()
        return f.type == 'category' and text and text:lower():find(category, 1, true) and f:IsObjectType('Button')
    end))
    selector:Click(); tick(); auction.SearchBar.SearchButton:Click(); tick()
    local line = listing(auction.BrowseResultsFrame.ItemList, function(d) return d.itemKey.itemID == id end)
    local cell = assert(find_visible(function(f)
        return f:GetParent() == line and f.UpdateDisplay == AuctionHouseTableCellLevelMixin.UpdateDisplay
    end), 'dedicated iLvl cell missing')
    assert(line:GetRowData().itemKey.itemLevel == level)
    hover_line(line)
    assert(tooltip_has(ITEM_LEVEL:format(level)), 'tooltip lost the supplied level')
    assert(tonumber(cell.Text:GetText()) == level,
        ('item %d level %d: dedicated iLvl was %q'):format(id, level, cell.Text:GetText() or 'nil'))
    line:OnLineLeave(); close_auction()
end
