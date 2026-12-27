A_Admin.ClearBags()
A_Admin.SetMoney(100000)
A_Admin.SetMerchantItems({2840, 159})
A_Admin.SetMerchantOfferCost(1, 75)
A_Admin.SetMerchantOfferCost(2, 110)
A_Admin.OpenMerchant(false)
tick()
if not ((ContainerFrame1 and ContainerFrame1:IsVisible()) or (ContainerFrameCombinedBags and ContainerFrameCombinedBags:IsVisible())) then
    OpenBackpack()
    tick()
end

local dest = EnumerateFrames()
while dest do
    if dest:IsVisible() and dest.GetBagID and dest:GetBagID() == 0 and dest:GetID() == 4 then break end
    dest = EnumerateFrames(dest)
end
assert(dest and dest:IsEnabled() and not C_Container.GetContainerItemID(0, 4))
local offer = _G['MerchantItem'..index..'ItemButton']
assert(offer:IsVisible() and offer:IsEnabled())
assert(not C_MerchantFrame.IsMerchantItemRefundable(index))

local wallet = GetMoney()
offer:Click('RightButton')
tick()
assert(GetMoney() == wallet - price and C_Container.GetContainerItemID(0, 1) == item, 'ordinary right-click settlement failed')
wallet = GetMoney()
offer:Click('LeftButton')
tick()
assert(MerchantFrame.extendedCost == offer and GetCursorInfo() == 'merchant')
assert(GetMoney() == wallet, 'arming the offer paid for it')
dest:Click('LeftButton')
tick()
assert(GetMoney() == wallet - price and C_Container.GetContainerItemInfo(0, 1).stackCount == 2, 'ordinary checkout did not settle once')
assert(not C_Container.GetContainerItemID(0, 4), 'generic checkout must retain the simulator storage policy')
assert(not GetCursorInfo(), 'generic checkout left the offer armed')
dest:Click('LeftButton')
tick()
assert(GetMoney() == wallet - price, 'second bag click purchased without a new pickup')
assert(C_Container.GetContainerItemInfo(0, 1).stackCount == 2 and not C_Container.GetContainerItemID(0, 2), 'second bag click added an extra item')
