A_Admin.SetCurrencyQuantityObservation(([=[{
    "currencyId":%d,"quantity":%d,"maxQuantity":1000,"quantityEarnedThisWeek":0,
    "maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false
}]=]):format(id, quantity))
ToggleCharacter('TokenFrame')
tick()
assert(TokenFrame:IsVisible())
local function findRow(match)
    return assert(TokenFrame.ScrollBox:FindFrameByPredicate(function(_, data) return match(data) end))
end
local function currencyRow()
    return findRow(function(data) return not data.isHeader and data.currencyID == id end)
end
local function assertDetails()
    local pane = TokenFrame.DetailFrame
    assert(pane:IsVisible() and pane.Title:IsVisible() and pane.Subtitle:IsVisible())
    local shownTitle, balance = pane.Title:GetText(), pane.Subtitle:GetText()
    assert(shownTitle == title and balance:match('%s' .. quantity .. '$'),
        ('expected %s (%d) in detail pane; got %s (%s)'):format(title, quantity, shownTitle, balance))
end
local row = currencyRow()
assert(row:IsVisible())
row:Click('LeftButton')
tick()
assertDetails()
local index = row.elementData.currencyIndex
local header = findRow(function(data) return data.isHeader and data.name == 'Miscellaneous' end)
assert(header:IsVisible() and not header:IsCollapsed())
header:Click('LeftButton')
tick()
row = currencyRow()
assert(row:IsVisible() and row:IsSelected() and row.Content.BackgroundHighlight:GetAlpha() > 0)
assert(row.elementData.currencyIndex == index - 1 and row.Content.Count:GetText() == tostring(quantity))
assertDetails()
