A_Admin.SetMoney(price); tick()
local dialog = openBuyout(); dialog:GetButton1():Click(); tick()
assertPurchased(dialog)
HideUIPanel(AuctionHouseFrame); tick()
A_Admin.OpenMailbox(); tick()
assert(InboxFrame:IsVisible() and MailItem1Button:IsVisible())
MailItem1Button:Click('LeftButton'); tick()
assert(OpenMailFrame:IsVisible() and InboxFrame.openMailID == 1)
local name, itemID, _, quantity = GetInboxItem(1,1)
assert(itemID == 1728 and quantity == count and OpenMailAttachmentButton1:IsVisible())
assert(OpenMailInvoiceFrame:IsVisible(), 'buyer invoice is hidden for listing '..id)
local item = count > 1 and AUCTION_MAIL_ITEM_STACK:format(name, count) or name
assert(OpenMailInvoiceItemLabel:GetText() == ITEM_PURCHASED_COLON..' '..item)
assert(OpenMailInvoiceAmountReceived:GetText() == AMOUNT_PAID_COLON)
assert(OpenMailTransactionAmountMoneyFrame.staticMoney == price)
assert(not OpenMailInvoicePurchaser:GetText():find(seller, 1, true))
local function checkInvoice(...)
    assert(select('#', ...) == 12)
    local kind, itemName, player, paid, _, _, _, _, etaHour, etaMinute, quantity, commerce = ...
    assert(kind == 'buyer' and itemName == name and player == nil)
    assert(paid == price and quantity == count and commerce == false)
    assert(etaHour == 0 and etaMinute == 0, 'immediate delivery has no scheduled ETA')
    for i = 4, 11 do assert(type(select(i, ...)) == 'number') end
end
checkInvoice(GetInboxInvoiceInfo(1))
A_Admin.AddMail('Test Sender', 'Ordinary mail', 'Regular message', 0)
local function checkRejected(...)
    assert(select('#', ...) == 7)
    for i = 1, 3 do assert(select(i, ...) == nil) end
    for i = 4, 7 do assert(select(i, ...) == 0) end
end
local foundOrdinaryMail = false
for index = 1, 2 do
    if select(3, GetInboxHeaderInfo(index)) == 'Test Sender' then
        foundOrdinaryMail = true
        assert(not select(5, GetInboxText(index)))
        checkRejected(GetInboxInvoiceInfo(index))
    end
end
assert(foundOrdinaryMail, 'ordinary mail should be present for the rejected-invoice control')
