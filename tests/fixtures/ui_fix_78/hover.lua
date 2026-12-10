
local errors = {}
for _, sample in ipairs({{1728,77,"Teebu's Blazing Longsword",'One-Hand'}, {2852,61,'Copper Chain Pants','Legs'}}) do
    local id, level, name, slot = unpack(sample)
    market(id,level,1)
    local seller = 'Seller'..id
    A_Admin.AddAuctionItemSearchResult(id,level,101,1,1000,1100,2500,1,1800,seller)
    local line = browse(id)
    hover_line(line)
    local expected = 'Item Level '..level
    assert(tooltip_has(expected), 'browse tooltip control')
    line:OnLineLeave(); tick()
    local list = open_listing(line)
    local specific = listing(list,function(d) return d.auctionID == 101 end)
    hover_line(specific)
    local actual = GameTooltip:GetLeftLine(2):GetText()
    if not (actual == expected and tooltip_has(name) and tooltip_has(slot)
        and tooltip_has('Seller: |cffffffff'..seller..'|r')
        and tooltip_has('Time Left: |cffffffff30 min - 2 hr|r')) then
        errors[#errors+1] = name..': '..tostring(actual)
    end
    specific:OnLineLeave(); close_auction()
end
assert(#errors == 0, table.concat(errors, '; '))
