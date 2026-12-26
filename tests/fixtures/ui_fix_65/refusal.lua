local dialog = openBuyout()
local observer = CreateFrame('Frame')
observer:RegisterEvent('AUCTION_HOUSE_SHOW_ERROR')
observer:RegisterEvent('AUCTION_HOUSE_PURCHASE_COMPLETED')
local rejection, completions = nil, 0
observer:SetScript('OnEvent', function(_, event, payload)
    if event == 'AUCTION_HOUSE_SHOW_ERROR' then rejection = payload
    else completions = completions + 1 end
end)
local shownErrors = {}
hooksecurefunc(UIErrorsFrame, 'AddMessage', function(_, text) shownErrors[#shownErrors+1] = text end)
A_Admin.SetMoney(price - 1); tick()
local accept = dialog:GetButton1()
assert(dialog:IsVisible() and accept:IsEnabled())
accept:Click()
assert(dialog:IsVisible() and not accept:IsEnabled(), 'buyout did not enter its pending state')
tick()
local key = C_AuctionHouse.MakeItemKey(1728,29)
local retained = false
for row = 1, C_AuctionHouse.GetNumItemSearchResults(key) do
    if C_AuctionHouse.GetItemSearchResultInfo(key,row).auctionID == id then retained = true end
end
assert(retained and GetMoney() == price - 1 and GetInboxNumItems() == 0 and completions == 0)
assert(not dialog:IsVisible(), 'refused buyout left the confirmation busy: '..id)
assert(rejection == Enum.AuctionHouseError.NotEnoughMoney)
assert(shownErrors[#shownErrors] == ERR_NOT_ENOUGH_MONEY)
A_Admin.SetMoney(price); tick()
dialog = openBuyout(); dialog:GetButton1():Click(); tick()
assertPurchased(dialog)
assert(completions == 1)
