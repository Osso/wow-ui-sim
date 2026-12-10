
local errors = {}
for _, sample in ipairs({{1728,77,"Teebu's Blazing Longsword"}, {2852,61,'Copper Chain Pants'}, {6948,1,'Hearthstone'}}) do
    local id, level, name = unpack(sample)
    market(id,level,1)
    local line = browse(id)
    local cell = assert(find_visible(function(f) return f:GetParent() == line and f.Text and f.hideItemLevel == false end))
    local key = line:GetRowData().itemKey
    local info = C_AuctionHouse.GetItemKeyInfo(key)
    local equipment = id ~= 6948
    local expected = equipment and AUCTION_HOUSE_EQUIPMENT_RESULT_FORMAT:format(name,level) or name
    local actual = cell.Text:GetText()
    if info.isEquipment ~= equipment or not actual:find(expected,1,true) then
        errors[#errors+1] = name..': '..actual..' equipment='..tostring(info.isEquipment)
    end
    local hidden = AuctionHouseUtil.GetItemDisplayTextFromItemKey(key,info,true)
    assert(hidden:find(name,1,true) and not hidden:find(AUCTION_HOUSE_EQUIPMENT_RESULT_FORMAT:format(name,level),1,true))
    close_auction()
end
assert(#errors == 0, table.concat(errors, '; '))
