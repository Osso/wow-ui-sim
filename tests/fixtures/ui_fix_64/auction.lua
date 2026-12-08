A_Admin.ClearOwnedAuctions()
A_Admin.AddOwnedAuction(901,1728,29,1,0,2500,0,2,1800)
A_Admin.AddOwnedAuction(902,2852,5,1,0,5000,0,2,2400)
ShowAuctionHouseFrame(); tick(); AuctionHouseFrame.AuctionsTab:Click(); tick()
local panel=AuctionHouseFrame.AuctionsFrame
local function find(_, index)
    local row=C_AuctionHouse.GetOwnedAuctionInfo(index); return row and row.auctionID==id
end
local row=assert(panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(find)); assert(row:IsVisible())
row:Click('LeftButton'); tick(); assert(panel.CancelAuctionButton:IsEnabled())
panel.CancelAuctionButton:Click(); tick(); assert(StaticPopup_FindVisible('CANCEL_AUCTION')):GetButton1():Click(); tick()
assert(C_AuctionHouse.GetNumOwnedAuctions()==1,'canceled auction still present: '..id)
local remaining=C_AuctionHouse.GetOwnedAuctionInfo(1)
assert(remaining.auctionID~=id and remaining.status==Enum.AuctionStatus.Active)
assert(not panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(find))
