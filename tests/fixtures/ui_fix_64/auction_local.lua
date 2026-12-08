A_Admin.ClearOwnedAuctions(); A_Admin.SetMoney(1000000); A_Admin.ClearBags()
A_Admin.AddBagItem(0,1,1728,1); A_Admin.AddBagItem(0,2,2852,1)
C_AuctionHouse.PostItem(ItemLocation:CreateFromBagAndSlot(0,1),1,1,100,2500)
C_AuctionHouse.PostItem(ItemLocation:CreateFromBagAndSlot(0,2),2,1,200,5000)
assert(C_AuctionHouse.GetNumOwnedAuctions()==2)
ShowAuctionHouseFrame(); tick(); AuctionHouseFrame.AuctionsTab:Click(); tick()
local panel=AuctionHouseFrame.AuctionsFrame
for _,item in ipairs({1728,2852}) do
    local before=C_AuctionHouse.GetNumOwnedAuctions()
    local function find(_,index)
        local row=C_AuctionHouse.GetOwnedAuctionInfo(index); return row and row.itemKey.itemID==item
    end
    local row=assert(panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(find)); assert(row:IsVisible())
    row:Click('LeftButton'); tick(); assert(panel.CancelAuctionButton:IsEnabled())
    panel.CancelAuctionButton:Click(); tick(); assert(StaticPopup_FindVisible('CANCEL_AUCTION')):GetButton1():Click(); tick()
    assert(C_AuctionHouse.GetNumOwnedAuctions()==before-1 and not panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(find))
    assert(C_Item.GetItemCount(item)==1, 'escrow item not returned')
end
