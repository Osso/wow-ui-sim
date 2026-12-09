A_Admin.SetTarget('Audit Partner', 20, 8, false)
A_Admin.RequestTrade('Audit Partner')
assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
tick()
assert(TradeFrame:IsVisible())
open_bag()
find_bag(2):Click('LeftButton')
assert(select(2, GetCursorInfo()) == item)
local offer = TradePlayerItem1ItemButton
assert(offer:IsVisible() and offer:IsEnabled())
offer:Click('LeftButton')
tick()
assert(GetTradePlayerItemLink(1) and not CursorHasItem())
assert(hover(offer).id == item)
if checkLevel then
    local actual = GameTooltip:GetLeftLine(2):GetText()
    assert(actual == ITEM_LEVEL:format(upgraded), 'trade offer level: '..actual)
else
    local data = GameTooltip:GetPrimaryTooltipData()
    local found
    for _, line in ipairs(data.lines) do
        if line.type == Enum.TooltipDataLineType.GemSocket then found = line end
    end
    assert(found, 'trade offer is missing '..kind..' socket')
    local bagSocket
    for _, line in ipairs(originalTip.lines) do
        if line.type == Enum.TooltipDataLineType.GemSocket then bagSocket = line end
    end
    assert(bagSocket and found.leftText == bagSocket.leftText, 'trade socket text differs from bag')
    for _, region in ipairs({GameTooltip:GetRegions()}) do
        if region:IsObjectType('Texture') and region:IsVisible()
            and region:GetTextureFilePath() == [[Interface\Icons\INV_Misc_Gem_01]] then return end
    end
    error('trade offer is missing its socket icon')
end
