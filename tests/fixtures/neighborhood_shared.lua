local function supply(id, price, cooldown, mode, reason, owned)
    A_Admin.SetHousingNeighborhoodState(string.format([[{"canReturnAfterVisit":%s,"isOwner":%s,"cornerstone":{"house":{"plotID":%d,"plotCost":40000},"neighborhood":{"neighborhoodType":2,"neighborhoodOwnerType":0,"neighborhoodName":"Neighborhood %d","neighborhoodGUID":"Neighborhood-%d","ownerGUID":"Player-%d"},"purchaseMode":%d,"discountedMovePrice":%d,"moveCooldownTime":%d,"previousHouseIdentifier":"Old %d","cantPurchaseReason":%d,"plotAvailable":%s,"plotOwned":%s},"plots":[{"plotID":%d,"plotDataID":%d,"name":"Plot %d","x":0.25,"y":0.5,"ownerType":0}]}]], tostring(owned), tostring(owned), id,id,id,id,mode,price,cooldown,id,reason,tostring(not owned),tostring(owned),id,id+100,id))
end
local n = C_HousingNeighborhood
for _, input in ipairs({{17, 12000, 0, Enum.CornerstonePurchaseMode.Basic, Enum.PurchaseHouseDisabledReason.WrongGuild, false}, {29, -6000, 7200, Enum.CornerstonePurchaseMode.Move, Enum.PurchaseHouseDisabledReason.None, true}}) do
    local id, price, cooldown, mode, reason, owned = unpack(input)
    supply(unpack(input))
    assert(n.CanReturnAfterVisitingHouse() == owned and n.IsNeighborhoodOwner() == owned)
    assert(n.IsPlotOwnedByPlayer() == owned and n.IsPlotAvailableForPurchase() == (not owned))
    local house = n.GetCornerstoneHouseInfo(); assert(house.plotID == id and house.plotCost == 40000)
    house.plotID = -1; assert(n.GetCornerstoneHouseInfo().plotID == id)
    assert(n.GetCornerstoneNeighborhoodInfo().neighborhoodName == 'Neighborhood '..id)
    assert(n.GetCornerstonePurchaseMode() == mode and n.GetDiscountedMovePrice() == price)
    assert(n.GetMoveCooldownTime() == cooldown and n.HasPermissionToPurchase() == reason)
    assert(n.GetPreviousHouseIdentifier() == 'Old '..id and n.GetNeighborhoodPlotName(id) == 'Plot '..id)
    local plot = n.GetNeighborhoodMapData()[1]
    assert(plot.plotID == id and plot.plotDataID == id+100 and plot.mapPosition.x == .25)
    n.OnCornerstoneClosed()
    assert(n.GetCornerstoneHouseInfo() == nil and n.GetCornerstoneNeighborhoodInfo() == nil)
    assert(n.GetNeighborhoodPlotName(id) == 'Plot '..id)
end
