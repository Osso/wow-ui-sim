A_Admin.ClearBags(); A_Admin.ClearInbox()
for b=0,5 do for i=1,C_Container.GetContainerNumSlots(b) do A_Admin.AddBagItem(b,i,6948,1) end; assert(C_Container.GetContainerNumFreeSlots(b)==0) end
local name=assert(C_Item.GetItemNameByID(item)); A_Admin.AddMail('Audit Sender','Please collect '..name,'Audit note',0,{{item_id=item,count=1}})
A_Admin.OpenMailbox(); tick(); assert(MailItem1Button:IsVisible()); MailItem1Button:Click('LeftButton'); tick(); assert(OpenMailFrame:IsVisible())
local slot=OpenMailAttachmentButton1; assert(slot:IsVisible() and slot:IsEnabled()); assert(GetInboxItem(1,1)==name)
local feedback = {}
local listener = CreateFrame('Frame')
listener:RegisterEvent('UI_ERROR_MESSAGE')
listener:RegisterEvent('UI_INFO_MESSAGE')
listener:SetScript('OnEvent', function(_, event, code, message)
    feedback[#feedback+1] = {event, code, message}
end)
local countBefore = C_Item.GetItemCount(item)
assert(countBefore == 0)
slot:Click('LeftButton'); tick()
assert(C_Item.GetItemCount(item) == countBefore and GetInboxItem(1,1) == name)
assert(slot:IsVisible() and slot:IsEnabled(), 'failed claim disabled or hid the attachment')
assert(#feedback == 1, 'full bags did not report one claim refusal')
assert(feedback[1][1] == 'UI_ERROR_MESSAGE' and feedback[1][2] == LE_GAME_ERR_INV_FULL
    and feedback[1][3] == ERR_INV_FULL, 'wrong full-bag feedback')
local displayed = false
for index = 1, UIErrorsFrame:GetNumMessages() do
    displayed = displayed or UIErrorsFrame:GetMessageInfo(index) == ERR_INV_FULL
end
assert(UIErrorsFrame:IsVisible() and displayed, 'the original error frame did not show the refusal')
A_Admin.RemoveBagItem(0,1)
assert(C_Container.GetContainerNumFreeSlots(0) == 1)
slot:Click('LeftButton'); tick()
assert(C_Item.GetItemCount(item) == countBefore + 1 and C_Container.GetContainerItemID(0,1) == item)
assert(not GetInboxItem(1,1) and not slot:IsVisible() and #feedback == 1,
    'retry did not clear the attachment without another error')
