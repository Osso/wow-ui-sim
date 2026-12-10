local function menu_row(label)
    local dropdown = AuctionHouseFrame.SearchBar.FilterButton
    if not dropdown:IsMenuOpen() then dropdown:OpenMenu(); tick() end
    return assert(find_visible(function(f)
        return f.fontString and f.fontString:GetText() == label and f.GetElementDescription
            and f:IsObjectType('Button') and f:IsEnabled()
    end), 'missing filter checkbox: ' .. label)
end
local function toggle(filter)
    local row = menu_row(GetAHFilterName(filter))
    local before = row:GetElementDescription():IsSelected()
    row:Click(); tick()
    assert(menu_row(GetAHFilterName(filter)):GetElementDescription():IsSelected() ~= before)
end
local function assert_result(id, expected)
    local found = find_visible(function(f)
        if not (f.GetItemList and f.GetRowData) then return false end
        local row = f:GetRowData()
        return f:GetItemList() == AuctionHouseFrame.BrowseResultsFrame.ItemList and row and row.itemKey.itemID == id
    end)
    assert((found ~= nil) == expected, 'wrong browse visibility for ' .. id)
end
local filters = {Enum.AuctionHouseFilter.PoorQuality, Enum.AuctionHouseFilter.CommonQuality,
    Enum.AuctionHouseFilter.UncommonQuality, Enum.AuctionHouseFilter.RareQuality,
    Enum.AuctionHouseFilter.EpicQuality, Enum.AuctionHouseFilter.LegendaryQuality,
    Enum.AuctionHouseFilter.ArtifactQuality}
for _, sample in ipairs({{1728, 77, 251218, 108, 'weapon'}, {221125, 620, 228844, 623, 'armor'}}) do
    local id, level, control, controlLevel, category = unpack(sample)
    market(id, level, 1)
    A_Admin.AddAuctionBrowseResult(control, controlLevel, 2700, 1, false, 7002)
    ShowAuctionHouseFrame(); tick(); assert(C_AddOns.IsAddOnLoaded('Blizzard_AuctionHouseUI'))
    local a = AuctionHouseFrame
    a.BuyTab:Click(); tick(); a.SearchBar.FilterButton:Reset()
    local selector = assert(find_visible(function(f)
        local text = f.Text and f.Text:GetText()
        return f.type == 'category' and text and text:lower():find(category, 1, true) and f:IsObjectType('Button')
    end))
    selector:Click(); tick(); a.SearchBar.SearchButton:Click(); tick()
    local idQuality = C_AuctionHouse.GetItemKeyInfo(C_AuctionHouse.MakeItemKey(id,level)).quality
    local controlQuality = C_AuctionHouse.GetItemKeyInfo(C_AuctionHouse.MakeItemKey(control,controlLevel)).quality
    assert(idQuality ~= controlQuality, 'need distinct qualities')
    assert_result(id,true); assert_result(control,true)
    toggle(filters[idQuality+1])
    a.SearchBar.FilterButton:CloseMenu(); a.SearchBar.SearchButton:Click(); tick()
    assert_result(id,false); assert_result(control,true)
    toggle(filters[idQuality+1]); toggle(filters[controlQuality+1])
    a.SearchBar.FilterButton:CloseMenu(); a.SearchBar.SearchButton:Click(); tick()
    assert_result(id,true); assert_result(control,false)
    a.SearchBar.FilterButton:Reset(); close_auction()
end
